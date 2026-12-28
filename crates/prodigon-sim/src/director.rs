//! The global director: the spawn queue, engagement gates, mutators and the
//! waves and sectors of the arenas.

use std::collections::VecDeque;

use bevy::prelude::*;

use crate::props::Prop;
use crate::{
    SimRng,
    arena::Arena,
    enemy::{AiState, Body, Corpses, Enemy, Role, Species, Traits},
    events::SimEvent,
    hazards::{Blasts, Bolt, Grenade, Hazard, HazardKind, Wave},
    input::PlayerInput,
    nav::NavField,
    player::Player,
    tuning::{DT, director::*},
    weapons::{self, Patch, Shot},
    world::Rules,
};

/// Commands the director can impose on every entity. The state machine always yields.
#[derive(Message, Clone, Copy, Debug)]
pub enum DirectorSignal {
    ForceRecover,
    SetGate { gate: usize, open: bool },
}

/// A sector-wide condition that changes how a fight plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Mutator {
    /// Floor vents periodically flood with hot gas.
    AtmosphericVenting,
    /// The hall loses most of its light.
    Blackout,
    /// Everything you throw and every jump hangs.
    LowGravity,
    /// The floor boils up where you stand.
    SlagTide,
    /// Something is sent after you again and again.
    Hunted,
    /// Every blast is half as wide again.
    Overpressure,
    /// The roof is coming down in pieces.
    IronRain,
    /// Twice the small ones, each half as tough.
    Swarm,
    /// Picked troops in every room.
    EliteGuard,
    /// No bells. They are already moving.
    Silence,
    /// Everything breaks easier, you included.
    Brittle,
    /// Their bolts bend toward you.
    Magnetized,
}

impl Mutator {
    pub const ALL: [Self; 12] = [
        Self::AtmosphericVenting,
        Self::Blackout,
        Self::LowGravity,
        Self::SlagTide,
        Self::Hunted,
        Self::Overpressure,
        Self::IronRain,
        Self::Swarm,
        Self::EliteGuard,
        Self::Silence,
        Self::Brittle,
        Self::Magnetized,
    ];

    /// The mutator's tag on screen.
    pub fn name(self) -> &'static str {
        match self {
            Self::AtmosphericVenting => "ATMOSPHERIC VENTING",
            Self::Blackout => "BLACKOUT",
            Self::LowGravity => "LOW GRAVITY",
            Self::SlagTide => "SLAG TIDE",
            Self::Hunted => "HUNTED",
            Self::Overpressure => "OVERPRESSURE",
            Self::IronRain => "IRON RAIN",
            Self::Swarm => "SWARM",
            Self::EliteGuard => "ELITE GUARD",
            Self::Silence => "SILENCE",
            Self::Brittle => "BRITTLE",
            Self::Magnetized => "MAGNETIZED",
        }
    }
}

/// One enemy waiting to enter the fight.
#[derive(Clone, Copy, Debug)]
pub struct Spawn {
    pub species: Species,
    pub gate: usize,
    /// Where it appears; arenas choose a spot as it enters.
    pub pos: Option<Vec3>,
    pub traits: Traits,
}

/// The current sector's waves, engagement gates and mutator.
#[derive(Resource, Clone, Debug)]
pub struct Director {
    pub sector: u32,
    pub mutator: Option<Mutator>,
    /// The terminal is live and the sector holds no enemies.
    pub cleared: bool,
    /// Runs the three waves of an arena. A mission feeds the queue itself.
    pub waves: bool,
    /// What the war asks of every monster that comes through.
    pub rules: Rules,
    gates: Vec<bool>,
    queue: VecDeque<Spawn>,
    spawn_timer: f32,
    vent_timer: f32,
    spawned: u32,
}

impl Director {
    /// How much wider every blast reaches.
    pub fn blast_scale(&self) -> f32 {
        match self.mutator {
            Some(Mutator::Overpressure) => 1.5,
            _ => 1.0,
        }
    }

    pub fn new(sector: u32, rng: &mut SimRng) -> Self {
        let mutator = (sector >= 2).then(|| {
            if rng.0.bool() {
                Mutator::AtmosphericVenting
            } else {
                Mutator::Blackout
            }
        });
        Self {
            sector,
            mutator,
            cleared: false,
            waves: true,
            rules: Rules::default(),
            gates: vec![true, false, false],
            queue: composition(sector).into(),
            spawn_timer: 0.5,
            vent_timer: 0.0,
            spawned: 0,
        }
    }

    /// A director that only spawns what it is given, with `gates` engagements
    /// all shut.
    pub fn mission(mutator: Option<Mutator>, gates: usize) -> Self {
        Self {
            sector: 1,
            mutator,
            cleared: false,
            waves: false,
            rules: Rules::default(),
            gates: vec![false; gates],
            queue: VecDeque::new(),
            spawn_timer: 0.0,
            vent_timer: 0.0,
            spawned: 0,
        }
    }

    /// Opens a gate and queues enemies behind it.
    pub fn release(&mut self, gate: usize, spawns: impl IntoIterator<Item = Spawn>) {
        if let Some(open) = self.gates.get_mut(gate) {
            *open = true;
        }
        self.queue.extend(spawns);
    }

    /// Whether any enemy for this gate has still to appear.
    pub fn queued(&self, gate: usize) -> bool {
        self.queue.iter().any(|s| s.gate == gate)
    }

    /// Whether enemies behind this gate may spawn and engage.
    pub fn gate_open(&self, gate: usize) -> bool {
        self.gates.get(gate).copied().unwrap_or(false)
    }

    /// Enemies still waiting to spawn.
    pub fn pending(&self) -> usize {
        self.queue.len()
    }
}

/// Damage multiplier of a sector, so that later sectors stay dangerous.
pub fn threat(sector: u32) -> f32 {
    (1.0 + 0.12 * sector.saturating_sub(1) as f32).min(2.4)
}

/// Waves per sector.
pub const WAVES: usize = 3;

/// Three waves; the last arrives from behind.
pub fn composition(sector: u32) -> Vec<Spawn> {
    let s = sector.max(1);
    let fodder = (5 + s).min(12);
    let spitters = (1 + s / 2).min(5);
    let duelists = (1 + s / 2).min(5);
    let anchors = (s / 2).min(3);
    let waves: [[u32; 4]; WAVES] = [
        [fodder + 1, if s >= 2 { spitters } else { 0 }, 0, 0],
        [
            fodder,
            spitters.max(2),
            if s >= 2 { duelists / 2 + 1 } else { 0 },
            anchors / 2,
        ],
        [fodder, spitters - 1, duelists, anchors - anchors / 2],
    ];
    let mut out = Vec::new();
    for (gate, [bite, spit, duel, anchor]) in waves.into_iter().enumerate() {
        let mut add = |count: u32, species| {
            out.extend((0..count).map(|_| Spawn {
                species,
                gate,
                pos: None,
                traits: Traits::default(),
            }));
        };
        add(anchor, Species::Hulk);
        add(duel, Species::Warden);
        add(bite, Species::Gnasher);
        add(spit, Species::Retcher);
    }
    out
}

/// Bends a newly made monster to the world's rule.
pub fn prepare(enemy: &mut Enemy, mutator: Option<Mutator>) {
    // Weaker bodies for a swarm, and for a brittle world.
    let tough = match mutator {
        Some(Mutator::Swarm) if enemy.role == Role::Fodder => 0.5,
        Some(Mutator::Brittle) => 0.67,
        _ => 1.0,
    };
    enemy.health *= tough;
    enemy.max_health *= tough;
    if mutator == Some(Mutator::Silence) {
        enemy.delay = 0.1;
    }
}

/// Spawns waves, opens gates, vents gas and declares the sector cleared.
pub fn run(
    mut commands: Commands,
    mut director: ResMut<Director>,
    arena: Res<Arena>,
    player: Res<Player>,
    mut rng: ResMut<SimRng>,
    enemies: Query<&Enemy>,
    mut events: MessageWriter<SimEvent>,
) {
    let director = &mut *director;
    let mut living = enemies
        .iter()
        .filter(|e| !e.dead && e.nap.is_none())
        .count();
    director.spawn_timer -= DT;
    let next_open = director
        .queue
        .front()
        .is_some_and(|s| director.gate_open(s.gate));
    if next_open
        && living < MAX_ALIVE
        && director.spawn_timer <= 0.0
        && let Some(spawn) = director.queue.pop_front()
    {
        director.spawn_timer = SPAWN_INTERVAL;
        director.spawned += 1;
        // It counts at once, or the last one in would find the sector cleared.
        living += 1;
        let role = spawn.species.role();
        let pos = if let Some(pos) = spawn.pos {
            pos
        } else if role == Role::Anchor {
            // Take the posts in turn, skipping any the player is standing near.
            let posts = &arena.anchor_posts;
            let first = director.spawned as usize % posts.len();
            (0..posts.len())
                .map(|i| posts[(first + i) % posts.len()])
                .find(|post| post.distance(player.pos) > 6.0)
                .unwrap_or(posts[first])
        } else {
            let points = &arena.gates[spawn.gate.min(arena.gates.len() - 1)];
            // Stay clear of the player: use the farthest of two candidates.
            let a = points[rng.0.usize(..points.len())];
            let b = points[rng.0.usize(..points.len())];
            if a.distance(player.pos) > b.distance(player.pos) {
                a
            } else {
                b
            }
        };
        // Staggered starts keep a pack from moving in lockstep.
        let delay = 0.6 + rng.0.f32() * 0.5;
        let mut enemy = Enemy::new(spawn.species, spawn.gate, pos, delay).elite(spawn.traits);
        prepare(&mut enemy, director.mutator);
        let tough = director.rules.health_factor();
        enemy.health *= tough;
        enemy.max_health *= tough;
        enemy.drive = Rules::factor(director.rules.pace);
        let entity = commands.spawn((enemy, Body::new(spawn.species, pos))).id();
        events.write(SimEvent::EnemySpawned {
            entity,
            species: spawn.species,
            pos,
        });
    }

    // The next wave arrives once the current one is nearly spent.
    let waiting = director.queue.front().map(|s| s.gate);
    if let Some(wave) = waiting
        && director.waves
        && director.spawned > 0
        && !director.gate_open(wave)
        && director.gate_open(wave.saturating_sub(1))
        && living <= WAVE_OVERLAP
    {
        director.gates[wave] = true;
        director.spawn_timer = 1.2;
        events.write(SimEvent::GateOpened { wave });
    }
    if director.waves
        && living == 0
        && director.queue.is_empty()
        && director.spawned > 0
        && !director.cleared
    {
        director.cleared = true;
        events.write(SimEvent::SectorCleared);
    }

    trouble(&mut commands, director, &arena, &player, &mut rng);

    if director.mutator == Some(Mutator::AtmosphericVenting) && !director.cleared {
        director.vent_timer += DT;
        if director.vent_timer >= VENT_OFF + VENT_ON {
            director.vent_timer -= VENT_OFF + VENT_ON;
        }
        if (director.vent_timer - VENT_OFF).abs() < DT / 2.0 {
            for &pos in &arena.vents {
                commands.spawn(Hazard {
                    pos,
                    radius: 3.0,
                    arming: 0.8,
                    life: VENT_ON,
                    dps: VENT_DPS,
                    kind: HazardKind::Vent,
                    cause: "ATMOSPHERIC VENTING",
                });
            }
        }
    }
}

/// Seconds between the blows of a mutator that strikes on its own.
fn cadence(mutator: Mutator) -> Option<f32> {
    match mutator {
        Mutator::SlagTide => Some(7.0),
        Mutator::IronRain => Some(2.5),
        Mutator::Hunted => Some(35.0),
        _ => None,
    }
}

/// The floor, the roof or a hunter, against the player in a mission.
fn trouble(
    commands: &mut Commands,
    director: &mut Director,
    arena: &Arena,
    player: &Player,
    rng: &mut SimRng,
) {
    let Some(mutator) = director.mutator else {
        return;
    };
    let Some(every) = cadence(mutator) else {
        return;
    };
    // The landing by the lift is left in peace.
    let Some((index, room)) = arena
        .rooms
        .iter()
        .enumerate()
        .find(|(_, r)| r.contains(player.pos, 0.0))
    else {
        return;
    };
    director.vent_timer += DT;
    if director.vent_timer < every || index == 0 {
        return;
    }
    director.vent_timer = 0.0;
    let mut patch = |pos: Vec3, radius, arming, life| {
        commands.spawn(Hazard {
            pos,
            radius,
            arming,
            life,
            dps: VENT_DPS,
            kind: HazardKind::Rain,
            cause: "THE ROOM ITSELF",
        });
    };
    match mutator {
        Mutator::SlagTide => {
            for _ in 0..3 {
                let x = room.min.x + rng.0.f32() * (room.max.x - room.min.x);
                let z = room.min.y + rng.0.f32() * (room.max.y - room.min.y);
                let at = Vec3::new(x, 0.0, z);
                // Looked for from above the highest gallery of this room.
                let above = at.with_y(room.floor + 5.0);
                patch(at.with_y(arena.floor_at(above)), 2.2, 1.2, 4.0);
            }
        }
        Mutator::IronRain => patch(player.pos.with_y(arena.floor_at(player.pos)), 1.8, 1.1, 0.4),
        Mutator::Hunted => {
            let far = room
                .spawns
                .iter()
                .copied()
                .max_by(|a, b| a.distance(player.pos).total_cmp(&b.distance(player.pos)));
            // It takes the last gate, which is kept for hunters.
            let gate = director.gates.len() - 1;
            director.release(
                gate,
                [Spawn {
                    species: Species::Warden,
                    gate,
                    pos: far,
                    traits: Traits::default(),
                }],
            );
        }
        _ => {}
    }
}

/// Forces enemies and gates to obey director commands.
pub fn signals(
    mut signals: MessageReader<DirectorSignal>,
    mut director: ResMut<Director>,
    mut enemies: Query<&mut Enemy>,
) {
    for signal in signals.read() {
        match *signal {
            DirectorSignal::ForceRecover => {
                for mut enemy in &mut enemies {
                    enemy.enter(AiState::Recovery);
                }
            }
            DirectorSignal::SetGate { gate, open } => {
                if let Some(slot) = director.gates.get_mut(gate) {
                    *slot = open;
                }
            }
        }
    }
}

/// Override the terminal to move on to the next sector.
pub fn interact(
    mut commands: Commands,
    input: Res<PlayerInput>,
    mut director: ResMut<Director>,
    mut arena: ResMut<Arena>,
    mut nav: ResMut<NavField>,
    mut player: ResMut<Player>,
    mut rng: ResMut<SimRng>,
    leftovers: Query<
        Entity,
        Or<(
            With<Bolt>,
            With<Grenade>,
            With<Hazard>,
            With<Wave>,
            With<Prop>,
            With<Shot>,
            With<Patch>,
        )>,
    >,
    mut events: MessageWriter<SimEvent>,
) {
    if !(director.waves
        && director.cleared
        && input.pressed(|b| b.interact)
        && terminal_in_reach(&arena, &player))
    {
        return;
    }
    let sector = director.sector + 1;
    *director = Director::new(sector, &mut rng);
    let id = arena.id + 1;
    *arena = Arena::for_sector(sector);
    arena.id = id;
    *nav = NavField::new(&arena);
    player.pos = arena.player_start;
    player.previous_pos = player.pos;
    player.velocity = Vec3::ZERO;
    player.hook = None;
    player.slide = 0.0;
    player.burst = 0.0;
    player.arsenal.tethered = None;
    player.arsenal.marked = None;
    // Nor do the old sector's dead and their marks come along.
    commands.insert_resource(Blasts::default());
    commands.insert_resource(Corpses::default());
    commands.insert_resource(weapons::Blows::default());
    player.threat = threat(sector);
    for entity in &leftovers {
        commands.entity(entity).despawn();
    }
    for &pos in &arena.barrels {
        commands.spawn(Prop::barrel(pos));
    }
    events.write(SimEvent::SectorStarted { sector });
}

/// Whether the player is close enough to use the terminal.
pub fn terminal_in_reach(arena: &Arena, player: &Player) -> bool {
    (player.pos - arena.terminal).xz().length() < INTERACT_RANGE
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SimPlugin, SimTick};

    /// The last enemy in still counts on the tick it arrives.
    #[test]
    fn a_sector_is_not_cleared_as_its_last_enemy_spawns() {
        let mut app = App::new();
        app.add_plugins(SimPlugin);
        let world = app.world_mut();
        let mut director = world.resource_mut::<Director>();
        director.queue.truncate(1);
        director.spawn_timer = 0.0;
        director.spawned = 1;
        world.run_schedule(SimTick);
        let director = world.resource::<Director>();
        assert!(director.queue.is_empty());
        assert!(!director.cleared);
    }
}
