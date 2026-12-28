//! Rulers assembled from parts: a body, four attacks, a trick that guards it,
//! ground that fights alongside it and a turn at half health.

use bevy::prelude::*;
use fastrand::Rng;
use serde::{Deserialize, Serialize};

use crate::{
    SimEvent,
    arena::Arena,
    enemy::{self, Attack, Body, Enemy, Species, Trait, Traits},
    hazards::{Bolt, Hazard, HazardKind, Wave},
    mission::Mission,
    player::Player,
    seed::stream,
    tuning::{DT, player as pt},
};

/// Fights remembered, so that the next one differs from each.
pub const REMEMBERED: usize = 4;

pub const BODIES: [Species; 8] = [
    Species::FurnaceTitan,
    Species::DrownedEngine,
    Species::MotherStitch,
    Species::Bellkeeper,
    Species::Stormkite,
    Species::Hivemind,
    Species::SlagSerpent,
    Species::Twins,
];

pub const DECK: [Attack; 20] = [
    Attack::Bite,
    Attack::Spit,
    Attack::Bolt,
    Attack::Lunge,
    Attack::Shockwave,
    Attack::Barrage,
    Attack::Glob,
    Attack::Hook,
    Attack::Snipe,
    Attack::Slam,
    Attack::Raise,
    Attack::Hatch,
    Attack::Volley,
    Attack::Charge,
    Attack::Spiral,
    Attack::Rain,
    Attack::Flood,
    Attack::Leap,
    Attack::Sweep,
    Attack::Summon,
];

/// What brings a ruler to a player who keeps away.
const CLOSERS: [Attack; 3] = [Attack::Charge, Attack::Leap, Attack::Hook];

macro_rules! parts {
    ($(#[$doc:meta])* $kind:ident: $($id:ident = $text:literal),*) => {
        $(#[$doc])*
        /// One of the parts a ruler is made from, with the line that warns of it.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $kind {
            $($id,)*
        }

        impl $kind {
            pub const ALL: &'static [Self] = &[$(Self::$id,)*];

            /// The line the war table shows.
            pub fn hint(self) -> &'static str {
                match self { $(Self::$id => $text,)* }
            }
        }
    };
}

parts! {
    /// What keeps a ruler from being hurt, and how to get past it.
    Trick:
    Hearts = "BREAK ITS THREE HEARTS",
    Echo = "STRIKE ITS SHOTS BACK",
    Roof = "DROP THE ROOF ON IT",
    Rear = "GET AT ITS BACK",
    Fires = "SMOTHER ITS FIRES",
    Keepers = "KILL ITS KEEPERS",
    Walls = "MAKE IT CHARGE A WALL",
    Shield = "OUTLAST ITS SHIELD"
}

parts! {
    /// What the ground it stands on does.
    Ground:
    Slag = "THE FLOOR SPITS SLAG",
    Rubble = "THE ROOF IS COMING DOWN",
    Presses = "THE PRESSES ARE RUNNING",
    Dark = "IT WAITS IN THE DARK",
    Gas = "THE AIR IS FOUL",
    Frost = "COLD RINGS OFF THE WALLS",
    Live = "THE FLOOR IS LIVE",
    Brood = "ITS BROOD NESTS HERE"
}

parts! {
    /// What changes at half health.
    Turn:
    Split = "IT COMES APART",
    Flight = "IT TAKES TO THE AIR",
    Shed = "IT SHEDS ITS PLATE",
    Wake = "THE GROUND WAKES",
    Call = "IT CALLS FOR HELP",
    Mend = "IT KNITS ITSELF",
    Frenzy = "IT LOSES ITS MIND",
    Quake = "IT CHANGES ITS TUNE"
}

/// The parts that make up one boss fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ruler {
    pub body: Species,
    pub attacks: [Attack; 4],
    pub trick: Trick,
    pub ground: Ground,
    pub turn: Turn,
}

impl Ruler {
    /// Whether the parts can work together.
    pub fn fits(&self) -> bool {
        let flies = self.body == Species::Stormkite;
        let walks_to_wall = self.attacks.contains(&Attack::Charge) && !flies;
        (self.trick != Trick::Walls || walks_to_wall)
            && (self.trick != Trick::Echo || self.attacks.iter().any(|a| a.fires_bolts()))
            && (self.trick != Trick::Rear || !flies)
            && !(self.turn == Turn::Flight && flies)
            && !(self.turn == Turn::Split && self.body == Species::Twins)
    }

    /// The attacks after it changes its tune, keeping the one its trick needs.
    fn second_deck(&self) -> [Attack; 4] {
        let keep = match self.trick {
            Trick::Walls => Some(Attack::Charge),
            Trick::Echo => self.attacks.into_iter().find(|a| a.fires_bolts()),
            _ => None,
        };
        self.attacks.map(|attack| {
            if Some(attack) == keep {
                return attack;
            }
            // The next card along in the whole set, stepping over the kept one.
            let at = DECK.iter().position(|&a| a == attack).unwrap_or(0);
            let next = DECK[(at + 7) % DECK.len()];
            if Some(next) == keep {
                DECK[(at + 14) % DECK.len()]
            } else {
                next
            }
        })
    }

    /// How many of the five parts another shares. Attacks count as one part,
    /// shared when three of the four are.
    pub fn shared(&self, other: &Self) -> u32 {
        let attacks = self
            .attacks
            .iter()
            .filter(|a| other.attacks.contains(a))
            .count();
        u32::from(self.body == other.body)
            + u32::from(attacks >= 3)
            + u32::from(self.trick == other.trick)
            + u32::from(self.ground == other.ground)
            + u32::from(self.turn == other.turn)
    }

    /// Whether it may follow these fights.
    pub fn fresh(&self, history: &[Self]) -> bool {
        history
            .iter()
            .rev()
            .take(REMEMBERED)
            .all(|old| self.shared(old) <= 2 && self.trick != old.trick)
    }
}

fn pick<T: Copy>(rng: &mut Rng, from: &[T]) -> T {
    from[rng.usize(..from.len())]
}

/// The ruler of one area. With `closing` it brings a way to reach a player who
/// kept their distance last time.
pub fn roll(seed: u64, history: &[Ruler], closing: bool) -> Ruler {
    let mut rng = stream(seed, "ruler");
    loop {
        let mut deck = DECK.to_vec();
        rng.shuffle(&mut deck);
        if closing {
            let closer = pick(&mut rng, &CLOSERS);
            deck.retain(|&a| a != closer);
            deck.insert(rng.usize(..4), closer);
        }
        let ruler = Ruler {
            body: pick(&mut rng, &BODIES),
            attacks: [deck[0], deck[1], deck[2], deck[3]],
            trick: pick(&mut rng, Trick::ALL),
            ground: pick(&mut rng, Ground::ALL),
            turn: pick(&mut rng, Turn::ALL),
        };
        if ruler.fits() && ruler.fresh(history) {
            return ruler;
        }
    }
}

/// The running fight of one ruler body.
#[derive(Component, Default)]
pub struct Ruling {
    engaged: bool,
    turned: bool,
    /// Seconds the trick has been beaten for.
    open: f32,
    cycle: f32,
    ground: f32,
    /// Where it stood last tick, to tell when a charge is stopped.
    was: Vec3,
    bash: f32,
    /// Keystones standing last tick.
    stones: u32,
}

/// Keeps count of how far from the ruler the player fought.
#[derive(Resource, Default)]
pub struct Distance {
    far: u32,
    near: u32,
}

impl Distance {
    /// Whether most of the fight was fought from far off.
    pub fn kept_away(&self) -> bool {
        self.far > self.near
    }
}

/// How much of a hit gets through while the trick holds.
fn guard(trick: Trick, ruling: &Ruling, helpers: u32) -> f32 {
    if ruling.open > 0.0 {
        return 1.0;
    }
    match trick {
        Trick::Hearts if helpers > 0 => 0.15,
        Trick::Keepers if helpers > 0 => 0.15,
        Trick::Fires if helpers > 0 => 0.5,
        Trick::Echo => 0.3,
        Trick::Roof => 0.5,
        Trick::Walls => 0.25,
        Trick::Shield if ruling.cycle % 14.0 < 8.0 => 0.2,
        _ => 1.0,
    }
}

/// Something set round the ruler's post at a height.
fn around(arena: &Arena, post: Vec3, index: u32, reach: f32, height: f32) -> Vec3 {
    let angle = index as f32 * std::f32::consts::TAU / 3.0 + 0.5;
    let out = Vec3::new(angle.cos(), 0.0, angle.sin());
    // Closer in where the room is smaller than asked.
    let at = [1.0, 0.7, 0.45]
        .into_iter()
        .map(|share| post + out * reach * share)
        .find(|&at| arena.line_of_sight(post + Vec3::Y * 2.0, at + Vec3::Y * 2.0))
        .unwrap_or(post + out * 2.0);
    at.with_y(arena.floor_at(at + Vec3::Y * 4.0) + height)
}

/// Calls helpers into the fight at the given spots.
fn minions(commands: &mut Commands, species: Species, gate: usize, at: &[Vec3], traits: Traits) {
    for &pos in at {
        commands.queue(move |world: &mut World| {
            let entity = enemy::summon(world, species, gate, pos);
            if let Some(mut enemy) = world.get_mut::<Enemy>(entity) {
                enemy.traits = traits;
                enemy.roused = true;
            }
        });
    }
}

fn patch(commands: &mut Commands, arena: &Arena, at: Vec3, radius: f32, kind: HazardKind) {
    let cause = match kind {
        HazardKind::Sulfur => "SPAT SLAG",
        HazardKind::Vent => "FOUL AIR",
        HazardKind::Steam => "THE PRESSES",
        HazardKind::Rain => "THE FALLING ROOF",
    };
    commands.spawn(Hazard {
        pos: at.with_y(arena.floor_at(at)),
        radius,
        arming: 0.9,
        life: 3.0,
        dps: 14.0,
        kind,
        cause,
    });
}

/// Sends a shockwave out from a point.
fn ring(commands: &mut Commands, at: Vec3, range: f32) {
    commands.spawn(Wave {
        center: at,
        radius: 1.0,
        max_radius: range,
        speed: 9.0,
        damage: 14.0,
        hit: false,
    });
}

/// What the ruler's own ground does, once every few seconds.
fn quake(
    commands: &mut Commands,
    arena: &Arena,
    ground: Ground,
    post: Vec3,
    player: Vec3,
    beat: u32,
    gate: usize,
    young: usize,
) {
    let side = Vec3::new((beat as f32 * 1.7).cos(), 0.0, (beat as f32 * 1.7).sin());
    match ground {
        Ground::Slag => {
            for i in 0..3 {
                let at = around(arena, player, i + beat, 4.0, 0.0);
                patch(commands, arena, at, 1.6, HazardKind::Sulfur);
            }
        }
        Ground::Rubble => {
            for at in [player, player + side * 4.0, player - side * 5.5] {
                patch(commands, arena, at, 1.3, HazardKind::Rain);
            }
        }
        Ground::Presses => {
            for step in -2..=2 {
                let at = player + side * step as f32 * 2.6;
                patch(commands, arena, at, 1.2, HazardKind::Steam);
            }
        }
        Ground::Gas => patch(commands, arena, player, 3.4, HazardKind::Vent),
        Ground::Frost => {
            // A ring born inside a wall would reach nobody.
            let off = post + side * 7.0;
            let inside = arena.line_of_sight(post + Vec3::Y, off + Vec3::Y);
            ring(commands, if inside { off } else { post }, 14.0);
        }
        Ground::Live => ring(commands, post, 18.0),
        Ground::Brood if young < 4 => {
            let at = [around(arena, post, beat, 5.0, 0.0)];
            minions(commands, Species::Leechling, gate, &at, Traits::default());
        }
        Ground::Brood | Ground::Dark => {}
    }
}

/// Runs every ruler's trick, ground and turn.
#[allow(clippy::too_many_arguments)]
pub fn rulers(
    mut commands: Commands,
    mission: Option<Res<Mission>>,
    arena: Res<Arena>,
    player: Res<Player>,
    mut distance: ResMut<Distance>,
    mut bosses: Query<(Entity, &mut Enemy, &Body, Option<&mut Ruling>)>,
    bolts: Query<(Entity, &Bolt)>,
    mut events: MessageWriter<SimEvent>,
) {
    let Some(ruler) = mission.and_then(|m| m.config.ruler) else {
        return;
    };
    // With the last ruler down, what propped it up crumbles.
    if !bosses
        .iter()
        .any(|(_, e, ..)| !e.dead && e.species.is_boss())
    {
        for (entity, enemy, ..) in &bosses {
            if enemy.species == Species::Keystone {
                commands.entity(entity).despawn();
            }
        }
        return;
    }
    let (mut stones, mut keepers, mut young) = (Vec::new(), 0, 0);
    for (_, enemy, body, _) in &bosses {
        if enemy.dead {
            continue;
        }
        match enemy.species {
            Species::Keystone => stones.push(body.pos),
            Species::Leechling => young += 1,
            _ if enemy.keeper => keepers += 1,
            _ => {}
        }
    }
    for (entity, mut enemy, body, ruling) in &mut bosses {
        if enemy.dead || !enemy.species.is_boss() {
            continue;
        }
        let Some(mut ruling) = ruling else {
            enemy.deck = Some(ruler.attacks);
            enemy.rear = ruler.trick == Trick::Rear;
            commands.entity(entity).insert(Ruling::default());
            continue;
        };
        let gate = enemy.gate;
        let post = enemy.post;
        if !ruling.engaged {
            if !enemy.roused && enemy.health >= enemy.max_health {
                continue;
            }
            ruling.engaged = true;
            ruling.was = body.pos;
            // Twins share one set of keystones and keepers.
            let already = !stones.is_empty() || keepers > 0;
            match ruler.trick {
                Trick::Hearts | Trick::Fires if !already => {
                    let at = [0, 1, 2].map(|i| around(&arena, post, i, 9.0, 0.0));
                    minions(
                        &mut commands,
                        Species::Keystone,
                        gate,
                        &at,
                        Traits::default(),
                    );
                    ruling.stones = 3;
                    stones.extend(at);
                }
                Trick::Roof if !already => {
                    let at = [0, 1, 2].map(|i| around(&arena, post, i, 7.0, 4.5));
                    minions(
                        &mut commands,
                        Species::Keystone,
                        gate,
                        &at,
                        Traits::default(),
                    );
                    ruling.stones = 3;
                    stones.extend(at);
                }
                Trick::Keepers if !already => {
                    let at = [0, 1].map(|i| around(&arena, post, i, 5.0, 0.0));
                    let tough = Traits::default().with(Trait::Plated);
                    for pos in at {
                        commands.queue(move |world: &mut World| {
                            let entity = enemy::summon(world, Species::Warden, gate, pos);
                            if let Some(mut enemy) = world.get_mut::<Enemy>(entity) {
                                enemy.traits = tough;
                                enemy.keeper = true;
                                enemy.roused = true;
                            }
                        });
                    }
                    keepers += 2;
                }
                _ => {}
            }
        }

        ruling.open = (ruling.open - DT).max(0.0);
        ruling.cycle += DT;
        let away = body.pos.distance(player.pos);
        if away > 11.0 {
            distance.far += 1;
        } else {
            distance.near += 1;
        }
        let helpers = match ruler.trick {
            Trick::Keepers => keepers,
            _ => stones.len() as u32,
        };
        let mut open = 0.0;
        match ruler.trick {
            Trick::Fires if helpers > 0 => {
                enemy.health = (enemy.health + enemy.max_health * 0.008 * DT).min(enemy.max_health);
            }
            // A stone brought down on it leaves it reeling.
            Trick::Roof => {
                if (stones.len() as u32) < ruling.stones {
                    open = 6.0;
                    enemy.health -= enemy.max_health * 0.07;
                    events.write(SimEvent::Reaction {
                        pos: body.center(),
                        name: "CRUSHED",
                    });
                }
                if stones.is_empty() && ruling.cycle % 12.0 < DT {
                    let at = [0, 1, 2].map(|i| around(&arena, post, i, 7.0, 4.5));
                    minions(
                        &mut commands,
                        Species::Keystone,
                        gate,
                        &at,
                        Traits::default(),
                    );
                    // So that a twin does not call for a second set.
                    stones.extend(at);
                }
            }
            Trick::Echo => {
                // A bash that has only just been swung.
                if player.arsenal.melee > ruling.bash {
                    let mut struck = false;
                    for (shot, bolt) in &bolts {
                        if bolt.owner == Some(entity) && bolt.pos.distance(player.center()) < 4.5 {
                            commands.entity(shot).despawn();
                            struck = true;
                        }
                    }
                    if struck {
                        open = 5.0;
                        enemy.health -= enemy.max_health * 0.03;
                        events.write(SimEvent::Reaction {
                            pos: body.center(),
                            name: "RETURNED",
                        });
                    }
                }
            }
            Trick::Walls => {
                let charging = enemy.attack == Attack::Charge
                    && enemy.state == enemy::AiState::Execution
                    && enemy.timer > 0.15;
                // Coming up against the player is not coming up against a wall.
                let clear = (body.pos - player.pos).xz().length() > body.radius + pt::RADIUS + 0.5;
                if charging
                    && clear
                    && body.pos.distance(ruling.was) < 2.0 * DT
                    && ruling.open <= 0.0
                {
                    open = 5.0;
                    // Flinch only holds what has not committed, so drop the charge.
                    enemy.enter(enemy::AiState::Idle);
                    enemy.flinch = 2.0;
                    events.write(SimEvent::Reaction {
                        pos: body.center(),
                        name: "STUNNED",
                    });
                }
            }
            _ => {}
        }
        if open > 0.0 {
            ruling.open = open;
        }
        ruling.stones = stones.len() as u32;
        ruling.bash = player.arsenal.melee;
        ruling.was = body.pos;
        enemy.guard = guard(ruler.trick, &ruling, helpers);

        let pace = if ruling.turned && ruler.turn == Turn::Wake {
            2.5
        } else {
            5.0
        };
        ruling.ground += DT;
        if ruling.ground >= pace {
            ruling.ground = 0.0;
            let beat = (ruling.cycle / pace) as u32;
            quake(
                &mut commands,
                &arena,
                ruler.ground,
                post,
                player.pos,
                beat,
                gate,
                young,
            );
        }

        if !ruling.turned && enemy.health < enemy.max_health * 0.5 && enemy.health > 0.0 {
            ruling.turned = true;
            events.write(SimEvent::Reaction {
                pos: body.center(),
                name: ruler.turn.hint(),
            });
            let beside = [0, 1].map(|i| around(&arena, body.pos, i, 4.0, 0.0));
            match ruler.turn {
                Turn::Split => {
                    let elite = Traits::default().with(Trait::Swift);
                    minions(&mut commands, Species::Hulk, gate, &beside, elite);
                }
                Turn::Flight => enemy.aloft = true,
                Turn::Shed => {
                    enemy.traits = enemy.traits.without(Trait::Plated);
                    enemy.drive *= 1.6;
                    enemy.shed = true;
                }
                Turn::Wake => {}
                Turn::Call => {
                    let at = [0, 1, 2].map(|i| around(&arena, post, i, 8.0, 0.0));
                    minions(&mut commands, Species::Carver, gate, &at, Traits::default());
                }
                Turn::Mend => enemy.health += enemy.max_health * 0.15,
                Turn::Frenzy => {
                    enemy.drive *= 1.25;
                    enemy.hurry = true;
                }
                Turn::Quake => {
                    let at = body.pos.with_y(arena.floor_at(body.pos));
                    ring(&mut commands, at, 20.0);
                    enemy.deck = Some(ruler.second_deck());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A long run of rulers always fits together and differs from the last few.
    #[test]
    fn two_hundred_rulers_in_a_row_never_repeat() {
        let mut history: Vec<Ruler> = Vec::new();
        for seed in 0..200 {
            let closing = seed % 3 == 0;
            let ruler = roll(seed, &history, closing);
            assert!(ruler.fits() && ruler.fresh(&history), "{ruler:?}");
            for deck in [ruler.attacks, ruler.second_deck()] {
                if ruler.trick == Trick::Echo {
                    assert!(deck.iter().any(|a| a.fires_bolts()), "{ruler:?}");
                }
                if ruler.trick == Trick::Walls {
                    assert!(deck.contains(&Attack::Charge), "{ruler:?}");
                }
                assert!(
                    (0..4).all(|i| !deck[i + 1..].contains(&deck[i])),
                    "{ruler:?}"
                );
            }
            assert_eq!(ruler, roll(seed, &history, closing));
            if closing {
                assert!(ruler.attacks.iter().any(|a| CLOSERS.contains(a)));
            }
            history.push(ruler);
        }
    }
}
