//! What happens to the war between areas: events, the people posted in it, the
//! monster that took the player's gun, and curses taken on for better spoils.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    SimEvent, Stats,
    base::Station,
    enemy::{self, Body, Enemy, Hit, Species, Spoils, Trait},
    mission::{Config, Mission, Objective, roster},
    player::Player,
    seed::stream,
    side::SideKind,
    tuning::DT,
    weapons::{Gun, Rarity},
    world::{Condition, REGIONS},
};

/// Most events running at once.
const RUNNING: usize = 2;
/// Most scars a region keeps.
const SCARRED: u8 = 3;
/// Survivors who can be trained and posted.
pub const RECRUITS: usize = 6;
pub const TRAINING: u32 = 120;
/// Curses that can be taken into one area.
pub const WAGERS: usize = 3;
/// Areas finished elsewhere before a nemesis digs up the old body.
const PATIENCE: u8 = 3;

/// Something happening to a region for a few steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventKind {
    Siege,
    Walker,
    Storm,
    Refugees,
    Plague,
    CivilWar,
    Blackout,
    Convoy,
    FallingStar,
    Hunt,
}

impl EventKind {
    pub const ALL: [Self; 10] = [
        Self::Siege,
        Self::Walker,
        Self::Storm,
        Self::Refugees,
        Self::Plague,
        Self::CivilWar,
        Self::Blackout,
        Self::Convoy,
        Self::FallingStar,
        Self::Hunt,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Siege => "SIEGE OF THE BASTION",
            Self::Walker => "THE WALKER",
            Self::Storm => "PIT STORM",
            Self::Refugees => "REFUGEE COLUMN",
            Self::Plague => "PLAGUE",
            Self::CivilWar => "CIVIL WAR",
            Self::Blackout => "BLACKOUT",
            Self::Convoy => "IRON CONVOY",
            Self::FallingStar => "FALLING STAR",
            Self::Hunt => "THE HUNT",
        }
    }

    /// What answering it is worth.
    pub fn prize(self) -> &'static str {
        match self {
            Self::Siege => "HOLD THE HALL",
            Self::Walker => "A RULER'S SPOILS",
            Self::Storm => "STRANGE WEAPONS",
            Self::Refugees => "PEOPLE BROUGHT HOME",
            Self::Plague => "PARTS FROM THE NESTS",
            Self::CivilWar => "THEY THIN EACH OTHER",
            Self::Blackout => "MORE IRON IN THE DARK",
            Self::Convoy => "A HEAP OF IRON",
            Self::FallingStar => "PARTS FROM THE CRASH",
            Self::Hunt => "A BOUNTY ON THE HUNTERS",
        }
    }

    /// Changes the mission of the area the event has settled on.
    pub fn apply(self, config: &mut Config) {
        let rules = &mut config.rules;
        match self {
            Self::Siege => rules.iron += 60,
            Self::Walker => {
                config.objective = Objective::Boss;
                config.situation = None;
                rules.picks += 1;
                rules.iron += 50;
            }
            Self::Storm => {
                rules.strains += 30;
                rules.picks += 2;
            }
            Self::Refugees => {
                if !config.sides.contains(&SideKind::Rescue) {
                    config.sides.push(SideKind::Rescue);
                }
                rules.iron += 25;
            }
            Self::Plague => {
                rules.plague += 1;
                rules.parts += 2;
            }
            Self::CivilWar => {
                rules.horde += 25;
                rules.strife += 1;
                rules.iron += 25;
            }
            Self::Blackout => {
                config.condition = Condition::Blackout;
                Condition::Blackout.apply(rules);
                rules.iron += 40;
            }
            Self::Convoy => rules.iron += 100,
            Self::FallingStar => rules.parts += 3,
            Self::Hunt => {
                rules.elites += 25;
                rules.iron += 50;
                rules.picks += 1;
            }
        }
    }
}

/// An event running in one region of the front.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub kind: EventKind,
    /// The region of the front it is in.
    pub region: u8,
    /// Steps before it is too late.
    pub left: u8,
}

/// What the player has been doing, which decides what happens next.
#[derive(Clone, Copy, Debug, Default)]
pub struct Signs {
    pub survivors: u32,
    pub streak: u32,
    pub completed: u32,
    pub deaths: u32,
}

impl Signs {
    /// How likely an event is, given what the player has been doing.
    fn weight(self, kind: EventKind) -> u32 {
        match kind {
            EventKind::Siege => u32::from(self.streak >= 3) * 3 + self.survivors.min(4),
            EventKind::Walker => u32::from(self.completed >= 4) * 3,
            EventKind::Refugees => 2 + self.streak.min(3),
            EventKind::Hunt => 1 + self.streak.min(4),
            EventKind::Plague => 2 + self.deaths.min(3),
            _ => 3,
        }
    }
}

/// Moves the world one step on. What was left to run out scars its region,
/// unless someone guards it.
pub fn advance(
    events: &mut Vec<Event>,
    scars: &mut [u8; REGIONS],
    guarded: &[bool; REGIONS],
    seed: u64,
    signs: Signs,
) {
    events.retain_mut(|event| {
        event.left = event.left.saturating_sub(1);
        let region = event.region as usize % REGIONS;
        if event.left == 0 && !guarded[region] {
            scars[region] = (scars[region] + 1).min(SCARRED);
        }
        event.left > 0
    });
    // Nothing happens before the player has found their feet.
    if signs.completed < 2 {
        return;
    }
    let mut rng = stream(
        seed ^ u64::from(signs.completed + signs.deaths * 977),
        "events",
    );
    let wanted = if rng.u32(..100) < 35 { RUNNING } else { 1 };
    while events.len() < wanted {
        let taken: Vec<EventKind> = events.iter().map(|e| e.kind).collect();
        let free: Vec<u8> = (0..REGIONS as u8)
            .filter(|r| events.iter().all(|e| e.region != *r))
            .collect();
        let total: u32 = EventKind::ALL
            .iter()
            .filter(|k| !taken.contains(k))
            .map(|&k| signs.weight(k))
            .sum();
        let mut roll = rng.u32(..total.max(1));
        let Some(&kind) = EventKind::ALL
            .iter()
            .filter(|k| !taken.contains(k))
            .find(|&&k| {
                let weight = signs.weight(k);
                let here = roll < weight;
                roll = roll.saturating_sub(weight);
                here
            })
        else {
            break;
        };
        let region = free[rng.usize(..free.len())];
        let left = rng.u8(2..=4) + u8::from(guarded[region as usize]);
        events.push(Event { kind, region, left });
    }
}

/// Where a recruit is posted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Post {
    /// Watches over one region of the front, and the hall in a siege.
    Guard(u8),
    /// Goes ahead, so that more of the enemy is caught asleep.
    Scout,
    /// Works the forge, so that parts cost less.
    Forge,
}

impl Post {
    pub fn name(self) -> &'static str {
        match self {
            Self::Guard(_) => "GUARD",
            Self::Scout => "SCOUT",
            Self::Forge => "FORGE",
        }
    }
}

/// A curse taken into an area for better spoils.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Wager {
    Crowded,
    Frail,
    Hunted,
    NoRecall,
}

impl Wager {
    pub const ALL: [Self; 4] = [Self::Crowded, Self::Frail, Self::Hunted, Self::NoRecall];

    pub fn name(self) -> &'static str {
        match self {
            Self::Crowded => "MORE OF THEM",
            Self::Frail => "YOU ARE FRAIL",
            Self::Hunted => "MORE ELITES",
            Self::NoRecall => "NO RECALL",
        }
    }

    /// Lays the curse on a mission.
    pub fn apply(self, config: &mut Config) {
        let rules = &mut config.rules;
        match self {
            Self::Crowded => rules.horde += 35,
            Self::Frail => rules.harm += 30,
            Self::Hunted => rules.elites += 25,
            Self::NoRecall => rules.doomed = true,
        }
        rules.luck += 1;
    }
}

/// The monster that killed the player and kept their gun.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nemesis {
    pub species: Species,
    pub boon: Trait,
    pub gun: Gun,
    /// Areas finished while it was left alone.
    pub age: u8,
    name: u8,
}

const NAMES: [&str; 10] = [
    "GNAW",
    "THE COLLECTOR",
    "OLD SEVEN",
    "SCARJAW",
    "THE WIDOWER",
    "RUSTMOUTH",
    "HOLLOW KING",
    "THE TALLYMAN",
    "MOTHER'S PICK",
    "THE GRINNING ONE",
];

impl Nemesis {
    pub fn new(seed: u64, species: Species, gun: Gun) -> Self {
        let mut rng = stream(seed, "nemesis");
        let boons = [Trait::Plated, Trait::Swift, Trait::Leech, Trait::Volatile];
        // Rulers, nests and stones carry nothing off.
        let species = if species.is_boss() || species.spec().speed <= 0.0 {
            Species::Carver
        } else {
            species
        };
        Self {
            species,
            boon: boons[rng.usize(..boons.len())],
            gun,
            age: 0,
            name: rng.u8(..NAMES.len() as u8),
        }
    }

    /// Whether the Pit has remade the player's old body for it to wear.
    pub fn wears_you(&self) -> bool {
        self.age >= PATIENCE
    }

    /// What the hunter is called.
    pub fn name(&self) -> &'static str {
        if self.wears_you() {
            "YOUR OLD BODY"
        } else {
            NAMES[self.name as usize % NAMES.len()]
        }
    }

    /// The kind of monster it fights as.
    pub fn body(&self) -> Species {
        if self.wears_you() {
            Species::Carver
        } else {
            self.species
        }
    }

    /// The gun as it comes back: a grade better.
    pub fn spoils(&self) -> Gun {
        let mut gun = self.gun;
        if gun.named.is_none() && gun.rarity < Rarity::Legendary {
            gun.rarity = match gun.rarity {
                Rarity::Trash => Rarity::Common,
                Rarity::Common => Rarity::Uncommon,
                Rarity::Uncommon => Rarity::Rare,
                Rarity::Rare => Rarity::Epic,
                other => other,
            };
        }
        gun
    }
}

/// How long a feud is left to simmer before another breaks out.
const FEUD_EVERY: f32 = 6.0;

/// Marks the nemesis as dealt with, and stirs monsters against each other where
/// two packs are at war.
pub fn watch(
    mission: Option<ResMut<Mission>>,
    mut enemies: Query<(Entity, &mut Enemy)>,
    mut events: MessageWriter<SimEvent>,
) {
    let Some(mut mission) = mission else {
        return;
    };
    if mission.hunter && !mission.avenged && !enemies.iter().any(|(_, e)| e.nemesis && !e.dead) {
        mission.avenged = true;
        events.write(SimEvent::Reaction {
            pos: Vec3::ZERO,
            name: "AVENGED",
        });
    }
    mission.feud_clock += DT;
    if mission.config.rules.strife <= 0 || mission.feud_clock < FEUD_EVERY {
        return;
    }
    mission.feud_clock = 0.0;
    let awake: Vec<(Entity, usize, Species)> = enemies
        .iter()
        .filter(|(_, e)| e.roused && !e.dead && !e.species.is_boss())
        .map(|(entity, e)| (entity, e.gate, e.species))
        .collect();
    let Some(&(first, gate, kind)) = awake.first() else {
        return;
    };
    let rival = awake.iter().find(|&&(_, g, s)| g == gate && s != kind);
    if let Some(&(rival, ..)) = rival
        && let Ok((_, mut enemy)) = enemies.get_mut(first)
    {
        enemy.grudge = Some((rival, 8.0));
    }
}

/// Waves that have to be broken to hold the hall.
const WAVES: u32 = 4;

/// The fight for the Bastion.
#[derive(Resource, Debug)]
pub struct Siege {
    pub wave: u32,
    pub done: bool,
    danger: u32,
    horde: i32,
    guards: u32,
    pause: f32,
    volley: f32,
}

impl Siege {
    pub fn new(config: &Config, guards: u32) -> Self {
        Self {
            wave: 0,
            done: false,
            danger: config.danger,
            horde: config.rules.horde,
            guards,
            pause: 4.0,
            volley: 0.0,
        }
    }
}

/// Sends the waves through the gate, has the guards shoot and ends the siege.
pub fn siege(
    mut commands: Commands,
    state: Option<ResMut<Siege>>,
    player: Res<Player>,
    mut enemies: Query<(Entity, &mut Enemy, &Body)>,
    mut stats: ResMut<Stats>,
    mut events: MessageWriter<SimEvent>,
) {
    let Some(mut siege) = state else {
        return;
    };
    if siege.done {
        return;
    }
    let alive = enemies
        .iter()
        .filter(|(_, e, _)| e.gate == 1 && !e.dead)
        .count();
    siege.volley += DT;
    if siege.guards > 0 && siege.volley >= 1.4 / siege.guards as f32 {
        siege.volley = 0.0;
        let gate = Station::Gate.pos();
        let near = enemies
            .iter_mut()
            .filter(|(_, e, _)| e.gate == 1 && !e.dead)
            .min_by(|a, b| a.2.pos.distance(gate).total_cmp(&b.2.pos.distance(gate)));
        if let Some((entity, mut enemy, body)) = near {
            let hit = Hit {
                amount: 14.0,
                at: body.center(),
                dir: (body.pos - gate).normalize_or_zero(),
                force: 2.0,
                explosive: false,
            };
            enemy::damage(
                &mut commands,
                entity,
                &mut enemy,
                body,
                hit,
                Spoils {
                    player: &mut player.clone(),
                    stats: &mut stats,
                    events: &mut events,
                },
            );
        }
    }
    if alive > 0 {
        return;
    }
    siege.pause -= DT;
    if siege.pause > 0.0 {
        return;
    }
    siege.pause = 3.0;
    if siege.wave == WAVES {
        siege.done = true;
        events.write(SimEvent::Extracted);
        return;
    }
    siege.wave += 1;
    events.write(SimEvent::Reaction {
        pos: player.pos,
        name: "HOLD THE HALL",
    });
    let kinds = roster(siege.danger);
    let count = (4 + siege.danger + siege.wave * 2) as f32;
    let count = (count * crate::world::Rules::factor(siege.horde)) as u32;
    let gate = Station::Gate.pos();
    for i in 0..count {
        let species = kinds[(i + siege.wave * 3) as usize % kinds.len()];
        if species.spec().speed <= 0.0 {
            continue;
        }
        // Out of the gate in ranks.
        let at = gate + Vec3::new((i % 5) as f32 - 2.0, 0.0, 1.5 + (i / 5) as f32);
        commands.queue(move |world: &mut World| {
            let entity = enemy::summon(world, species, 1, at);
            if let Some(mut enemy) = world.get_mut::<Enemy>(entity) {
                enemy.roused = true;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Events keep to their number, run out, and scar only what is unguarded.
    #[test]
    fn events_come_and_go() {
        let (mut events, mut scars) = (Vec::new(), [0; REGIONS]);
        let mut seen = Vec::new();
        for step in 0..300 {
            let signs = Signs {
                completed: step,
                streak: step % 6,
                survivors: 3,
                deaths: step / 20,
            };
            advance(&mut events, &mut scars, &[true, false, false], 4, signs);
            assert!(events.len() <= RUNNING);
            seen.extend(events.iter().map(|e| e.kind));
        }
        assert!(EventKind::ALL.iter().all(|k| seen.contains(k)));
        assert_eq!(scars[0], 0);
        assert!(scars[1] > 0 && scars[1] <= SCARRED);
    }

    /// Every event and curse changes the mission it touches.
    #[test]
    fn events_and_wagers_change_the_mission() {
        let plain = Config::new(3, Objective::Purge, 2);
        for kind in EventKind::ALL {
            let mut config = plain.clone();
            kind.apply(&mut config);
            assert!(
                config.rules != plain.rules || config.objective != plain.objective,
                "{kind:?}"
            );
        }
        for wager in Wager::ALL {
            let mut config = plain.clone();
            wager.apply(&mut config);
            assert_eq!(config.rules.luck, 1, "{wager:?}");
        }
    }
}
