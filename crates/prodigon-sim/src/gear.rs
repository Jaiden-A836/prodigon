//! Gear beyond the gun itself: the powers of unique weapons, curses, the two
//! suit module slots and the relics found in hidden places.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{SimEvent, player::Player, tuning::DT, world::Rules};

/// Suit module slots.
pub const MODULE_SLOTS: usize = 2;

macro_rules! table {
    ($(#[$doc:meta])* $kind:ident: $($id:ident = $name:literal, $note:literal;)*) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        /// One kind of gear, as named in the menus.
        pub enum $kind {
            $($id,)*
        }

        impl $kind {
            pub const ALL: &'static [Self] = &[$(Self::$id,)*];

            /// What the menus call it.
            pub fn name(self) -> &'static str {
                match self { $(Self::$id => $name,)* }
            }

            /// What it changes.
            pub fn note(self) -> &'static str {
                match self { $(Self::$id => $note,)* }
            }
        }
    };
}

table! {
    /// The one rule a unique weapon breaks.
    Power:
    Leeching = "LEECHING", "HITS MEND YOU";
    Kindling = "KINDLING", "HITS SET ALIGHT";
    Frostbite = "FROSTBITE", "HITS SLOW AND CHILL";
    Concussive = "CONCUSSIVE", "HITS STAGGER";
    Shoving = "SHOVING", "HITS THROW THEM BACK";
    Branding = "BRANDING", "HITS LEAVE THEM WEAK";
    Arcing = "ARCING", "HITS JUMP TO ANOTHER";
    Executioner = "HEADSMAN", "TWICE AS HARD ON THE DYING";
    Giantslayer = "GIANTSLAYER", "BITES DEEP INTO THE BIG";
    FirstBlood = "FIRST BLOOD", "SAVAGE ON THE UNHURT";
    Desperate = "DESPERATE", "STRONGER AS YOU BLEED";
    Skyborne = "SKYBORNE", "STRONGER OFF THE GROUND";
    Running = "OUTRIDER", "STRONGER AT A SPRINT";
    Bursting = "BURSTING", "KILLS GO OFF";
    Plating = "SCAVENGING", "KILLS MEND PLATING";
    Quickening = "QUICKENING", "KILLS SPEED THE TRIGGER";
    Thrifty = "THRIFTY", "KILLS READY A GRENADE";
    Echoing = "ECHOING", "EVERY SIXTH HIT LANDS TWICE";
    Bounty = "BOUNTY", "KILLS SHED IRON";
    Intimate = "INTIMATE", "MURDEROUS UP CLOSE";
}

/// What a power has to go on when a shot lands.
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    /// The share of its health the target has left.
    pub target: f32,
    pub big: bool,
    /// The share of their own health the player has left.
    pub own: f32,
    pub airborne: bool,
    pub speed: f32,
    pub range: f32,
    /// Hits landed so far.
    pub hits: u32,
}

impl Power {
    /// How much harder this power makes a hit.
    pub fn edge(self, strike: Strike) -> f32 {
        let when = |yes: bool, much: f32| if yes { much } else { 1.0 };
        match self {
            Self::Executioner => when(strike.target < 0.3, 2.0),
            Self::Giantslayer => when(strike.big, 1.5),
            Self::FirstBlood => when(strike.target >= 0.99, 1.8),
            Self::Desperate => 1.0 + (1.0 - strike.own).max(0.0) * 0.8,
            Self::Skyborne => when(strike.airborne, 1.6),
            Self::Running => when(strike.speed > 6.5, 1.35),
            Self::Echoing => when(strike.hits % 6 == 5, 2.0),
            Self::Intimate => when(strike.range < 4.0, 1.6),
            _ => 1.0,
        }
    }
}

table! {
    /// A drawback that buys a great deal of damage.
    Curse:
    Glutton = "GLUTTONOUS", "KILLS NO LONGER MEND YOU";
    Brittle = "BRITTLE", "YOU TAKE MORE HARM";
    Thirsty = "THIRSTY", "EVERY HIT EATS YOUR PLATING";
}

impl Curse {
    /// The damage it buys.
    pub fn might(self) -> f32 {
        match self {
            Self::Glutton => 1.7,
            Self::Brittle => 1.5,
            Self::Thirsty => 1.6,
        }
    }
}

table! {
    /// A passive worn on the suit.
    Module:
    Grapple = "GRAPPLE", "G HAULS YOU TO WHAT YOU AIM AT";
    Rebound = "REBOUND JETS", "JUMP AGAIN IN THE AIR";
    Thrusters = "THRUSTERS", "DASH TWICE AS OFTEN";
    Padding = "BLAST PADDING", "TAKE LESS HARM";
    QuietSteps = "QUIET STEPS", "MORE OF THEM SLEEP";
    Salvager = "SALVAGER", "MORE IRON";
    FieldMedic = "FIELD MEDIC", "KILLS MEND MORE";
    Bandolier = "BANDOLIER", "GRENADES COME SOONER";
    Brawler = "BRAWLER FRAME", "MELEE HITS HARDER";
    Gunsmith = "GUNSMITH", "GUNS BITE HARDER";
    Feather = "FEATHER FRAME", "YOU FALL SLOWER";
    Magpie = "MAGPIE", "AN EXTRA PART EVERY AREA";
    Gambler = "GAMBLER", "ONE MORE WEAPON OFFERED";
    Momentum = "MOMENTUM", "THE RUSH OF A KILL LASTS";
    Reliquary = "RELIQUARY", "RELICS LAST LONGER";
    Ironhide = "IRONHIDE", "MUCH LESS HARM, LESS MEND";
    Berserker = "BERSERKER", "BITE HARDER, TAKE MORE";
    Scout = "SIGNAL LAMP", "FAR MORE OF THEM SLEEP";
    Quartermaster = "DEEP POCKETS", "MORE IRON AND PARTS";
    Trophy = "TROPHY HOOK", "BETTER WEAPONS OFFERED";
}

impl Module {
    /// The Black Iron it costs.
    pub fn price(self) -> u32 {
        match self {
            Self::Grapple | Self::Rebound | Self::Gambler | Self::Trophy => 420,
            Self::Thrusters | Self::Magpie | Self::Ironhide | Self::Berserker => 340,
            _ => 260,
        }
    }

    /// What it bends about a mission.
    pub fn apply(self, rules: &mut Rules) {
        match self {
            Self::Padding => rules.harm -= 12,
            Self::QuietSteps => rules.asleep += 15,
            Self::Salvager => rules.iron += 20,
            Self::FieldMedic => rules.mend += 30,
            Self::Bandolier => rules.nade -= 25,
            Self::Brawler => rules.brawn += 50,
            Self::Gunsmith => rules.might += 8,
            Self::Feather => rules.gravity -= 20,
            Self::Magpie => rules.parts += 1,
            Self::Gambler => rules.picks += 1,
            Self::Momentum => rules.rush += 60,
            Self::Ironhide => {
                rules.harm -= 20;
                rules.mend -= 25;
            }
            Self::Berserker => {
                rules.might += 18;
                rules.harm += 15;
            }
            Self::Scout => rules.asleep += 30,
            Self::Quartermaster => {
                rules.iron += 10;
                rules.parts += 1;
            }
            Self::Trophy => rules.luck += 1,
            Self::Grapple | Self::Rebound | Self::Thrusters | Self::Reliquary => {}
        }
    }
}

table! {
    /// A short, strong blessing hidden in an area.
    Relic:
    Wrath = "WRATH", "TRIPLE DAMAGE";
    Haste = "HASTE", "FASTER FEET AND TRIGGER";
    Veil = "VEIL", "THEY CANNOT PICK YOU OUT";
    Aegis = "AEGIS", "NOTHING HURTS";
    Vigor = "VIGOR", "HITS MEND YOU";
    Twin = "TWIN", "EVERY HIT LANDS TWICE";
}

impl Relic {
    /// How long it lasts once taken up.
    pub fn seconds(self) -> f32 {
        match self {
            Self::Aegis => 20.0,
            Self::Veil => 25.0,
            _ => 30.0,
        }
    }
}

/// A relic lying where it was hidden.
#[derive(Component, Clone, Copy, Debug)]
pub struct Shrine {
    pub relic: Relic,
    pub pos: Vec3,
}

/// Takes up relics that are walked over and lets them wear off.
pub fn relics(
    mut commands: Commands,
    mut player: ResMut<Player>,
    shrines: Query<(Entity, &Shrine)>,
    mut events: MessageWriter<SimEvent>,
) {
    if let Some((_, left)) = &mut player.relic {
        *left -= DT;
        if *left <= 0.0 {
            player.relic = None;
        }
    }
    for (entity, shrine) in &shrines {
        if player.alive() && player.pos.distance(shrine.pos) < 1.4 {
            let longer = if player.wears(Module::Reliquary) {
                1.5
            } else {
                1.0
            };
            player.relic = Some((shrine.relic, shrine.relic.seconds() * longer));
            commands.entity(entity).despawn();
            events.write(SimEvent::Reaction {
                pos: shrine.pos,
                name: shrine.relic.name(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every module changes a rule or unlocks a move.
    #[test]
    fn modules_all_do_something() {
        let moves = [
            Module::Grapple,
            Module::Rebound,
            Module::Thrusters,
            Module::Reliquary,
        ];
        for &module in Module::ALL {
            let mut rules = Rules::default();
            module.apply(&mut rules);
            assert!(
                moves.contains(&module) || rules != Rules::default(),
                "{module:?}"
            );
        }
        assert_eq!(Module::ALL.len(), 20);
    }
}
