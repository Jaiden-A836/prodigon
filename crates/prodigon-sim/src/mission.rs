//! One trip into a generated level: its fights, its objective and the way out.

use bevy::prelude::*;
use fastrand::Rng;
use serde::{Deserialize, Serialize};

use crate::{
    arena::{Arena, Placed, RoomKind, layout},
    contract::{Contract, Tally},
    director::{Director, Mutator, Spawn},
    enemy::{Body, Enemy, Movement, Species, Trait, Traits},
    events::SimEvent,
    input::PlayerInput,
    nav::NavField,
    player::Player,
    props::PropKind,
    region::Region,
    seed::stream,
    weapons::Frame,
};

/// What a mission asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Objective {
    /// Start every generator, each of which raises a fight.
    Relight,
    /// Destroy every nest.
    Purge,
    /// Carry a core out to the lift.
    Retrieve,
    /// Run down a named monster that moves when hurt.
    Hunt,
    /// Plant charges and get out before they go.
    Sabotage,
    /// Keep a drill running until it is through.
    Hold,
    /// Kill what rules the region.
    Boss,
}

impl Objective {
    pub const ALL: [Self; 7] = [
        Self::Relight,
        Self::Purge,
        Self::Retrieve,
        Self::Hunt,
        Self::Sabotage,
        Self::Hold,
        Self::Boss,
    ];
    /// What ordinary missions ask for.
    pub const ROUTINE: [Self; 6] = [
        Self::Relight,
        Self::Purge,
        Self::Retrieve,
        Self::Hunt,
        Self::Sabotage,
        Self::Hold,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Relight => "RELIGHT",
            Self::Purge => "PURGE",
            Self::Retrieve => "RETRIEVE",
            Self::Hunt => "HUNT",
            Self::Sabotage => "SABOTAGE",
            Self::Hold => "HOLD",
            Self::Boss => "OVERLORD",
        }
    }

    /// What the player is told to do.
    pub fn brief(self) -> &'static str {
        match self {
            Self::Relight => "START THE GENERATORS",
            Self::Purge => "BURN OUT THE NESTS",
            Self::Retrieve => "CARRY THE CORE OUT",
            Self::Hunt => "RUN DOWN THE QUARRY",
            Self::Sabotage => "PLANT THE CHARGES",
            Self::Hold => "KEEP THE DRILL RUNNING",
            Self::Boss => "KILL WHAT RULES HERE",
        }
    }

    /// How many generators or nests.
    pub fn count(self) -> usize {
        match self {
            Self::Relight => 3,
            Self::Purge => 4,
            Self::Sabotage => 3,
            Self::Retrieve | Self::Hunt | Self::Hold | Self::Boss => 1,
        }
    }
}

/// Everything that decides a mission.
#[derive(Clone, Debug)]
pub struct Config {
    pub seed: u64,
    pub region: Region,
    pub objective: Objective,
    /// 1 to 5.
    pub danger: u32,
    /// The monsters that can turn up.
    pub roster: Vec<Species>,
    pub mutator: Option<Mutator>,
    pub contract: Option<Contract>,
    /// Rooms seen lately, which come up less often.
    pub stale: Vec<String>,
    pub size: layout::Size,
    /// The weapon types that can be found, and their mark.
    pub frames: Vec<Frame>,
    pub mark: u8,
}

impl Config {
    pub fn new(seed: u64, objective: Objective, danger: u32) -> Self {
        Self {
            seed,
            region: Region::default(),
            objective,
            danger,
            roster: roster(danger),
            mutator: None,
            contract: None,
            stale: Vec::new(),
            size: layout::Size::default(),
            frames: vec![Frame::Riveter, Frame::Boiler, Frame::Lance],
            mark: 1,
        }
    }
}

/// The monsters met at a danger level: each level adds new ones.
pub fn roster(danger: u32) -> Vec<Species> {
    use Species::*;
    let tiers: [&[Species]; 4] = [
        &[Gnasher, Retcher, Warden],
        &[Skitter, Bloater, Hulk],
        &[Creeper, Shrike, Tether, Stitcher],
        &[Sightline, Bulwark],
    ];
    tiers
        .iter()
        .take(danger.clamp(1, 4) as usize)
        .flat_map(|t| t.iter().copied())
        .collect()
}

/// How a room's fight starts and ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fight {
    /// Starts when the player steps in.
    Ambush,
    /// Shuts the doors until every wave is dead.
    Lockdown,
    /// Waits for its generator to be started.
    Generator,
    /// Comes hunting once the objective is done.
    Hunt,
    /// Waits for the drill to be started.
    Drill,
}

/// The machine of a holding mission.
#[derive(Clone, Copy, Debug)]
pub struct Drill {
    pub pos: Vec3,
    pub encounter: usize,
    pub running: bool,
    /// From nothing to through.
    pub progress: f32,
}

/// The monster a hunting mission is after.
#[derive(Clone, Copy, Debug)]
pub struct Quarry {
    pub species: Species,
    pub traits: Traits,
    /// The encounter it is in now.
    pub encounter: usize,
    /// Times it has broken away.
    pub fled: u32,
    /// Whether it has appeared yet.
    seen: bool,
}

/// Seconds of undisturbed drilling.
const DRILL_SECONDS: f32 = 45.0;
/// How near the drill an enemy stops it.
const DRILL_GUARD: f32 = 3.5;
/// Seconds to get out once every charge is set.
const FUSE_SECONDS: f32 = 150.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FightState {
    Dormant,
    Active,
    Done,
}

/// The fight in one room. Its index is the gate its enemies belong to.
#[derive(Clone, Debug)]
pub struct Encounter {
    pub room: usize,
    pub fight: Fight,
    /// Waves still to come, the next one last.
    pub waves: Vec<Vec<Spawn>>,
    pub state: FightState,
    /// A fight met again on the way out, which may be run past.
    pub returned: bool,
}

/// Something in a room that the objective is about.
#[derive(Clone, Copy, Debug)]
pub struct Generator {
    pub pos: Vec3,
    pub encounter: usize,
    pub lit: bool,
}

/// The running mission.
#[derive(Resource, Clone, Debug)]
pub struct Mission {
    pub config: Config,
    pub encounters: Vec<Encounter>,
    pub generators: Vec<Generator>,
    /// Where the key to the locked way lies, until it is taken.
    pub key: Option<Vec3>,
    /// Whether the way back has been filled again.
    alarmed: bool,
    /// Where the core lies, when nobody is holding it.
    pub core: Option<Vec3>,
    pub carrying: bool,
    pub drill: Option<Drill>,
    pub quarry: Option<Quarry>,
    /// Seconds until the charges go.
    pub countdown: Option<f32>,
    /// Encounters holding a nest.
    nests: Vec<usize>,
    /// Objective parts finished.
    pub done: usize,
    pub complete: bool,
    pub extracted: bool,
    pub exit_room: usize,
    pub rooms_entered: Vec<bool>,
    /// What stands about the rooms.
    pub props: Vec<(Vec3, PropKind)>,
    pub seconds: f32,
    pub tally: Tally,
}

/// Distance from a generator or the lift at which it can be used.
pub const REACH: f32 = 3.0;

impl Mission {
    /// Draws the level and fills it.
    pub fn new(config: Config) -> (Self, Arena) {
        let arena = layout::generate(config.seed, config.size, config.region, &config.stale);
        let mut rng = stream(config.seed, "spawns");
        let exit_room = arena
            .rooms
            .iter()
            .position(|r| r.center() == arena.terminal)
            .unwrap_or(0);
        let targets = objective_rooms(&arena.rooms, exit_room, config.objective.count());
        let mut mission = Self {
            encounters: Vec::new(),
            generators: Vec::new(),
            key: None,
            alarmed: false,
            core: None,
            carrying: false,
            drill: None,
            quarry: None,
            countdown: None,
            nests: Vec::new(),
            done: 0,
            complete: false,
            extracted: false,
            exit_room,
            rooms_entered: vec![false; arena.rooms.len()],
            props: Vec::new(),
            seconds: 0.0,
            tally: Tally::default(),
            config,
        };
        for (i, room) in arena.rooms.iter().enumerate().skip(1) {
            let gate = mission.encounters.len();
            let target = targets.contains(&i);
            let mutator = mission.config.mutator;
            let mut budget = 6 + 3 * mission.config.danger + 2 * room.depth.min(6);
            if mutator == Some(Mutator::Swarm) {
                budget = budget * 7 / 5;
            }
            let danger = mission.config.danger;
            let fight = if i == exit_room {
                Fight::Hunt
            } else if target && mission.config.objective == Objective::Relight {
                Fight::Generator
            } else if target && mission.config.objective == Objective::Hold {
                Fight::Drill
            } else if room.kind == RoomKind::Large
                || target
                    && matches!(
                        mission.config.objective,
                        Objective::Boss | Objective::Retrieve
                    )
            {
                Fight::Lockdown
            } else {
                Fight::Ambush
            };
            let waves = match fight {
                Fight::Drill => 6,
                Fight::Lockdown | Fight::Generator => 2,
                Fight::Ambush | Fight::Hunt => 1,
            };
            let mut waves: Vec<Vec<Spawn>> = (0..waves)
                .map(|_| {
                    let share = budget * 3 / (2 + waves);
                    let roster = &mission.config.roster;
                    let mut wave = squad(&mut rng, roster, share, danger, gate, room);
                    if mutator == Some(Mutator::EliteGuard)
                        && let Some(first) = wave.first_mut()
                    {
                        first.traits = Traits::roll(&mut rng, 2).without(Trait::Warded);
                    }
                    wave
                })
                .collect();
            if target {
                match mission.config.objective {
                    Objective::Relight => mission.generators.push(Generator {
                        pos: room.objective,
                        encounter: gate,
                        lit: false,
                    }),
                    Objective::Retrieve => mission.core = Some(room.objective),
                    Objective::Sabotage => mission.generators.push(Generator {
                        pos: room.objective,
                        encounter: gate,
                        lit: false,
                    }),
                    Objective::Hold => {
                        mission.drill = Some(Drill {
                            pos: room.objective,
                            encounter: gate,
                            running: false,
                            progress: 0.0,
                        });
                    }
                    Objective::Hunt => {
                        let species = if danger >= 2 {
                            Species::Hulk
                        } else {
                            Species::Warden
                        };
                        let first = rng.usize(..Trait::ALL.len());
                        let traits = Traits::default()
                            .with(Trait::ALL[first])
                            .with(Trait::ALL[(first + 1) % Trait::ALL.len()]);
                        // Its escort is ordinary, so there is no mistaking it.
                        if let Some(wave) = waves.first_mut() {
                            for spawn in wave.iter_mut() {
                                spawn.traits = Traits::default();
                            }
                            wave.insert(
                                0,
                                Spawn {
                                    species,
                                    gate,
                                    pos: Some(room.objective),
                                    traits,
                                },
                            );
                        }
                        mission.quarry = Some(Quarry {
                            species,
                            traits,
                            encounter: gate,
                            fled: 0,
                            seen: false,
                        });
                    }
                    Objective::Boss => {
                        mission.nests.push(gate);
                        if let Some(first) = waves.first_mut() {
                            first.push(Spawn {
                                species: boss(mission.config.region),
                                gate,
                                pos: Some(room.objective),
                                traits: Traits::default(),
                            });
                        }
                    }
                    Objective::Purge => {
                        mission.nests.push(gate);
                        if let Some(first) = waves.last_mut() {
                            first.insert(
                                0,
                                Spawn {
                                    species: Species::Nest,
                                    gate,
                                    pos: Some(room.objective),
                                    traits: Traits::default(),
                                },
                            );
                        }
                    }
                }
            }
            mission.encounters.push(Encounter {
                room: i,
                fight,
                waves,
                state: FightState::Dormant,
                returned: false,
            });
        }
        mission.rooms_entered[0] = true;
        mission.key = arena.key_room.map(|i| {
            let room = &arena.rooms[i];
            room.spawns.first().copied().unwrap_or(room.objective)
        });
        mission.props = furnish(&mission.config, &arena, &mission);
        (mission, arena)
    }

    /// Fights started or still waiting.
    pub fn unfinished(&self) -> usize {
        self.encounters
            .iter()
            .filter(|e| e.state != FightState::Done && !e.waves.is_empty() && !e.returned)
            .count()
    }

    /// The fight in a room, if it has one.
    pub fn fight_in(&self, room: usize) -> Option<usize> {
        self.encounters.iter().position(|e| e.room == room)
    }

    /// Where to head next: an unfinished part of the objective, then the lift.
    pub fn targets(&self, arena: &Arena) -> Vec<Vec3> {
        if self.complete {
            return vec![arena.terminal];
        }
        if let Some(key) = self.key {
            return vec![key];
        }
        match self.config.objective {
            Objective::Retrieve => self.core.into_iter().collect(),
            Objective::Hunt => self
                .quarry
                .iter()
                .map(|q| arena.rooms[self.encounters[q.encounter].room].objective)
                .collect(),
            Objective::Hold => self.drill.iter().map(|d| d.pos).collect(),
            Objective::Relight | Objective::Sabotage => self
                .generators
                .iter()
                .filter(|g| !g.lit)
                .map(|g| g.pos)
                .collect(),
            Objective::Purge | Objective::Boss => self
                .nests
                .iter()
                .filter(|&&e| self.encounters[e].state != FightState::Done)
                .map(|&e| arena.rooms[self.encounters[e].room].objective)
                .collect(),
        }
    }

    /// The generator the player can use right now.
    pub fn generator_in_reach(&self, player: Vec3) -> Option<usize> {
        self.generators.iter().position(|g| {
            !g.lit
                // A charge can be set mid fight; a generator starts its own.
                && (self.config.objective == Objective::Sabotage
                    || self.encounters[g.encounter].state == FightState::Dormant)
                && (g.pos - player).xz().length() < REACH
        })
    }

    pub fn use_label(&self, arena: &Arena, player: Vec3) -> Option<&'static str> {
        let near = |at: Vec3| (at - player).xz().length() < REACH;
        if self.lift_in_reach(arena, player) {
            Some("RIDE OUT")
        } else if self.generator_in_reach(player).is_some() {
            Some(if self.config.objective == Objective::Sabotage {
                "PLANT THE CHARGE"
            } else {
                "START THE GENERATOR"
            })
        } else if self.core.is_some_and(near) {
            Some("TAKE THE CORE")
        } else if self.drill.is_some_and(|d| !d.running && near(d.pos)) {
            Some("START THE DRILL")
        } else {
            None
        }
    }

    /// Whether the player is close enough to leave.
    pub fn lift_in_reach(&self, arena: &Arena, player: Vec3) -> bool {
        self.complete && (arena.terminal - player).xz().length() < REACH
    }
}

/// The rooms the objective goes in: spread from the deepest outwards, never
/// the two ends.
fn objective_rooms(rooms: &[Placed], exit: usize, count: usize) -> Vec<usize> {
    let mut picks: Vec<usize> = (1..rooms.len()).filter(|&i| i != exit).collect();
    picks.sort_by_key(|&i| (std::cmp::Reverse(rooms[i].depth), i));
    // Take every other one first so that they are not all in one corner.
    let spread: Vec<usize> = picks
        .iter()
        .step_by(2)
        .chain(picks.iter().skip(1).step_by(2))
        .copied()
        .take(count)
        .collect();
    spread
}

/// What rules each region.
pub fn boss(region: Region) -> Species {
    match region {
        Region::Foundry => Species::FurnaceTitan,
        Region::Pumpworks => Species::DrownedEngine,
        Region::ColdStore => Species::MotherStitch,
        Region::Undercroft => Species::Bellkeeper,
    }
}

/// A wave bought from a room's budget: mixed roles, at most two heavies.
fn squad(
    rng: &mut Rng,
    roster: &[Species],
    budget: u32,
    danger: u32,
    gate: usize,
    room: &Placed,
) -> Vec<Spawn> {
    let mut left = budget;
    let mut heavies = 0;
    let mut picks = Vec::new();
    while picks.len() < 14 {
        let affordable: Vec<Species> = roster
            .iter()
            .copied()
            .filter(|s| {
                let spec = s.spec();
                spec.cost <= left && (spec.role != crate::enemy::Role::Anchor || heavies < 2)
            })
            .collect();
        if affordable.is_empty() {
            break;
        }
        // Half of every wave is the cheap stuff.
        let cheap: Vec<Species> = affordable
            .iter()
            .copied()
            .filter(|s| s.spec().cost <= 2)
            .collect();
        let pool = if rng.bool() && !cheap.is_empty() {
            cheap
        } else {
            affordable
        };
        let species = pool[rng.usize(..pool.len())];
        left -= species.spec().cost;
        heavies += u32::from(species.role() == crate::enemy::Role::Anchor);
        picks.push(species);
    }
    let spot = |rng: &mut Rng, heavy: bool| {
        let spots = if heavy && !room.posts.is_empty() {
            &room.posts
        } else {
            &room.spawns
        };
        if spots.is_empty() {
            room.center()
        } else {
            spots[rng.usize(..spots.len())]
        }
    };
    picks
        .into_iter()
        .map(|species| {
            let elite =
                danger >= 2 && species.spec().cost >= 2 && rng.u32(..100) < (danger - 1) * 6;
            let traits = if elite {
                let traits = Traits::roll(rng, if danger >= 4 { 2 } else { 1 });
                // Nothing in the air can be bashed.
                if species.spec().movement == Movement::Hover {
                    traits.without(Trait::Warded)
                } else {
                    traits
                }
            } else {
                Traits::default()
            };
            Spawn {
                species,
                gate,
                pos: Some(spot(rng, species.role() == crate::enemy::Role::Anchor)),
                traits,
            }
        })
        .collect()
}

/// The things of an objective that the player handles directly.
fn errand(
    mission: &mut Mission,
    input: &PlayerInput,
    player: &mut Player,
    events: &mut MessageWriter<SimEvent>,
) {
    let interact = input.pressed(|b| b.interact);
    let at = player.pos;
    let near = |spot: Vec3| (spot - at).xz().length() < REACH;
    match mission.config.objective {
        Objective::Retrieve => {
            if interact && mission.core.is_some_and(near) {
                mission.core = None;
                mission.carrying = true;
                mission.done = 1;
                events.write(SimEvent::ObjectiveStep);
            } else if mission.carrying && input.pressed(|b| b.secondary) {
                // Both hands are needed to fight properly: put it down.
                mission.core = Some(at);
                mission.carrying = false;
                mission.done = 0;
                mission.complete = false;
            }
            player.arsenal.laden = mission.carrying;
        }
        Objective::Sabotage => {
            if interact && let Some(index) = mission.generator_in_reach(at) {
                mission.generators[index].lit = true;
                mission.done += 1;
                events.write(SimEvent::ObjectiveStep);
                if mission.done == mission.config.objective.count() {
                    mission.countdown = Some(FUSE_SECONDS);
                }
            }
            if let Some(left) = &mut mission.countdown
                && player.alive()
            {
                *left -= crate::tuning::DT;
                if *left <= 0.0 {
                    player.vitals.health = 0.0;
                    player.death = Some("THE CHARGES");
                    events.write(SimEvent::PlayerDied);
                }
            }
        }
        Objective::Hold => {
            if let Some(drill) = &mut mission.drill
                && interact
                && near(drill.pos)
            {
                drill.running = true;
            }
        }
        _ => {}
    }
}

/// Moves the quarry on when it is hurt, turns the drill and counts both.
fn hunt(
    mission: &mut Mission,
    arena: &Arena,
    director: &mut Director,
    enemies: &mut Query<(&mut Enemy, &mut Body)>,
    events: &mut MessageWriter<SimEvent>,
) {
    if let Some(drill) = &mut mission.drill
        && drill.running
        && drill.progress < 1.0
    {
        let jammed = enemies
            .iter()
            .any(|(e, b)| !e.dead && (b.pos - drill.pos).xz().length() < DRILL_GUARD);
        if !jammed {
            drill.progress += crate::tuning::DT / DRILL_SECONDS;
        }
        if drill.progress >= 1.0 {
            mission.done = 1;
            mission.encounters[drill.encounter].waves.clear();
            events.write(SimEvent::ObjectiveStep);
        }
    }
    let Some(mut quarry) = mission.quarry else {
        return;
    };
    if mission.done > 0 {
        return;
    }
    let found = enemies.iter_mut().find(|(e, _)| {
        e.species == quarry.species && e.traits == quarry.traits && e.gate == quarry.encounter
    });
    match found {
        Some((mut enemy, mut body)) if !enemy.dead => {
            quarry.seen = true;
            let share = enemy.health / enemy.max_health.max(1.0);
            if quarry.fled < 2 && share < 0.66 - 0.33 * quarry.fled as f32 {
                quarry.fled += 1;
                // On to another room, never the start or where it stands.
                let step = 1 + quarry.fled as usize * 2;
                let fights = mission.encounters.len();
                let next = (quarry.encounter + step) % fights;
                if next != quarry.encounter {
                    let spot = arena.rooms[mission.encounters[next].room].objective;
                    enemy.gate = next;
                    enemy.post = spot;
                    body.pos = spot;
                    quarry.encounter = next;
                    director.release(next, []);
                }
            }
        }
        Some(_) => mission.done = 1,
        None if quarry.seen && !director.queued(quarry.encounter) => mission.done = 1,
        None => {}
    }
    if mission.done > 0 {
        events.write(SimEvent::ObjectiveStep);
    }
    mission.quarry = Some(quarry);
}

/// Starts fights, seals and opens rooms and tracks the objective.
#[allow(clippy::too_many_arguments)]
pub fn run(
    input: Res<PlayerInput>,
    mut player: ResMut<Player>,
    mission: Option<ResMut<Mission>>,
    mut arena: ResMut<Arena>,
    mut director: ResMut<Director>,
    mut nav: ResMut<NavField>,
    mut enemies: Query<(&mut Enemy, &mut Body)>,
    mut events: MessageWriter<SimEvent>,
) {
    let Some(mut mission) = mission else {
        return;
    };
    let mission = &mut *mission;
    if mission.extracted {
        return;
    }
    mission.seconds += crate::tuning::DT;

    if let Some(room) = arena.rooms.iter().position(|r| r.contains(player.pos, 0.0)) {
        mission.rooms_entered[room] = true;
    }

    errand(mission, &input, &mut player, &mut events);
    if take_key(mission, &mut arena, &mut director, player.pos) {
        events.write(SimEvent::KeyTaken);
        nav.refresh(&arena);
    }
    hunt(mission, &arena, &mut director, &mut enemies, &mut events);

    // Starting a generator is what wakes its room.
    let started = input
        .pressed(|b| b.interact)
        .then(|| mission.generator_in_reach(player.pos))
        .flatten()
        .filter(|_| mission.config.objective == Objective::Relight)
        .map(|g| mission.generators[g].encounter);

    let mut doors_moved = false;
    for index in 0..mission.encounters.len() {
        let encounter = &mission.encounters[index];
        let room = &arena.rooms[encounter.room];
        match encounter.state {
            FightState::Dormant => {
                let begins = match encounter.fight {
                    Fight::Ambush => room.contains(player.pos, 1.0),
                    Fight::Lockdown => room.contains(player.pos, 3.0),
                    Fight::Generator => started == Some(index),
                    Fight::Hunt => mission.complete,
                    Fight::Drill => mission.drill.is_some_and(|d| d.running),
                };
                if !begins {
                    continue;
                }
                let seals = matches!(
                    encounter.fight,
                    Fight::Lockdown | Fight::Generator | Fight::Drill
                );
                let room = encounter.room;
                let encounter = &mut mission.encounters[index];
                encounter.state = FightState::Active;
                if let Some(wave) = encounter.waves.pop() {
                    director.release(index, wave);
                }
                if seals && room_holds(&arena.rooms[room], player.pos) {
                    seal(&mut arena, room, true);
                    doors_moved = true;
                    events.write(SimEvent::RoomSealed);
                }
            }
            FightState::Active => {
                let alive = enemies.iter().any(|(e, _)| !e.dead && e.gate == index);
                if alive || director.queued(index) {
                    continue;
                }
                let encounter = &mut mission.encounters[index];
                if let Some(wave) = encounter.waves.pop() {
                    director.release(index, wave);
                    events.write(SimEvent::GateOpened { wave: index });
                    continue;
                }
                encounter.state = FightState::Done;
                let room = encounter.room;
                if arena.doors.iter().any(|d| d.room == room && d.locked) {
                    seal(&mut arena, room, false);
                    doors_moved = true;
                }
                events.write(SimEvent::RoomCleared);
                if mission.config.objective == Objective::Relight
                    && let Some(generator) =
                        mission.generators.iter_mut().find(|g| g.encounter == index)
                {
                    generator.lit = true;
                    mission.done += 1;
                    events.write(SimEvent::ObjectiveStep);
                }
                if mission.nests.contains(&index) && !mission.encounters[index].returned {
                    mission.done += 1;
                    events.write(SimEvent::ObjectiveStep);
                }
            }
            FightState::Done => {}
        }
    }

    if !mission.complete && mission.done >= mission.config.objective.count() {
        mission.complete = true;
        events.write(SimEvent::ObjectiveComplete);
        raise_alarm(mission, &arena);
    }
    if input.pressed(|b| b.interact) && mission.lift_in_reach(&arena, player.pos) {
        mission.extracted = true;
        events.write(SimEvent::Extracted);
    }
    if doors_moved {
        nav.refresh(&arena);
    }
}

fn room_holds(room: &Placed, at: Vec3) -> bool {
    room.contains(at, 0.5)
}

/// Picks up the key underfoot, which opens the locked way and springs what
/// was waiting by it.
fn take_key(
    mission: &mut Mission,
    arena: &mut Arena,
    director: &mut Director,
    player: Vec3,
) -> bool {
    let Some(key) = mission.key else {
        return false;
    };
    if (key - player).xz().length() > 1.6 || (key.y - player.y).abs() > 2.0 {
        return false;
    }
    mission.key = None;
    for door in arena.doors.iter_mut().filter(|d| d.keyed) {
        door.keyed = false;
        door.locked = false;
    }
    let Some(room) = arena.key_room else {
        return true;
    };
    if let Some(gate) = mission.fight_in(room) {
        let mut rng = stream(mission.config.seed, "key");
        let budget = 8 + 3 * mission.config.danger;
        let config = &mission.config;
        let wave = squad(
            &mut rng,
            &config.roster,
            budget,
            config.danger,
            gate,
            &arena.rooms[room],
        );
        let encounter = &mut mission.encounters[gate];
        if encounter.state == FightState::Active {
            encounter.waves.push(wave);
        } else {
            encounter.state = FightState::Active;
            director.release(gate, wave);
        }
    }
    true
}

/// Once the work is done, something waits in every other room on the way back.
fn raise_alarm(mission: &mut Mission, arena: &Arena) {
    if mission.alarmed {
        return;
    }
    mission.alarmed = true;
    let mut rng = stream(mission.config.seed, "alarm");
    let done: Vec<usize> = (0..mission.encounters.len())
        .filter(|&i| {
            let e = &mission.encounters[i];
            e.state == FightState::Done && mission.rooms_entered[e.room]
        })
        .collect();
    for &gate in done.iter().step_by(2) {
        let budget = 5 + 2 * mission.config.danger;
        let room = mission.encounters[gate].room;
        let wave = squad(
            &mut rng,
            &mission.config.roster,
            budget,
            mission.config.danger,
            gate,
            &arena.rooms[room],
        );
        let encounter = &mut mission.encounters[gate];
        encounter.fight = Fight::Ambush;
        encounter.state = FightState::Dormant;
        encounter.returned = true;
        encounter.waves = vec![wave];
    }
}

/// Shuts and locks a room's doors, or lets them go.
fn seal(arena: &mut Arena, room: usize, shut: bool) {
    for door in &mut arena.doors {
        if door.room == room {
            door.locked = shut || door.keyed;
            if shut {
                door.open = false;
            }
        }
    }
}

/// Fills the prop spots from what the region keeps, with one locker and one
/// false panel somewhere off the start.
fn furnish(config: &Config, arena: &Arena, mission: &Mission) -> Vec<(Vec3, PropKind)> {
    let mut rng = stream(config.seed, "props");
    let kinds = PropKind::of(config.region);
    let mut spots: Vec<(Vec3, usize)> = arena
        .rooms
        .iter()
        .enumerate()
        .skip(1)
        .flat_map(|(i, room)| room.props.iter().map(move |&p| (p, i)))
        // The lift room stays clear, and nothing stands where the work is.
        .filter(|&(at, i)| i != mission.exit_room && at.distance(arena.rooms[i].objective) > 2.0)
        .collect();
    let mut props = Vec::new();
    for special in [PropKind::Locker, PropKind::Cache] {
        if !spots.is_empty() {
            let (at, _) = spots.swap_remove(rng.usize(..spots.len()));
            props.push((at, special));
        }
    }
    props.extend(
        spots
            .into_iter()
            .map(|(at, _)| (at, kinds[rng.usize(..kinds.len())])),
    );
    props
}

/// An elite's traits, spelled out.
pub fn elite_name(species: Species, traits: Traits) -> String {
    let mut name: Vec<&str> = traits.iter().map(Trait::name).collect();
    name.push(species.spec().name);
    name.join(" ")
}
