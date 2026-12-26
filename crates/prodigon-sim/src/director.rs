//! The global director: waves, engagement gates, mutators and sectors.

use std::collections::VecDeque;

use bevy::prelude::*;

use crate::{
    SimRng,
    arena::Arena,
    enemy::{AiState, Body, Enemy, Role},
    events::SimEvent,
    hazards::{Barrel, Bolt, Grenade, Hazard, HazardKind, Wave},
    input::PlayerInput,
    nav::NavField,
    player::Player,
    tuning::{DT, director::*},
};

/// Commands the director can impose on every entity. The state machine always yields.
#[derive(Message, Clone, Copy, Debug)]
pub enum DirectorSignal {
    ForceRecover,
    SetGate { gate: usize, open: bool },
}

/// A sector-wide condition that changes how a fight plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mutator {
    /// Floor vents periodically flood with hot gas.
    AtmosphericVenting,
    /// The hall loses most of its light.
    Blackout,
}

impl Mutator {
    /// The mutator's tag on screen.
    pub fn name(self) -> &'static str {
        match self {
            Self::AtmosphericVenting => "ATMOSPHERIC VENTING",
            Self::Blackout => "BLACKOUT",
        }
    }
}

/// One enemy waiting to enter the sector.
#[derive(Clone, Copy, Debug)]
pub struct Spawn {
    pub role: Role,
    pub ranged: bool,
    pub gate: usize,
}

/// The current sector's waves, engagement gates and mutator.
#[derive(Resource, Clone, Debug)]
pub struct Director {
    pub sector: u32,
    pub mutator: Option<Mutator>,
    /// The terminal is live and the sector holds no enemies.
    pub cleared: bool,
    gates: [bool; WAVES],
    queue: VecDeque<Spawn>,
    spawn_timer: f32,
    vent_timer: f32,
    spawned: u32,
}

impl Director {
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
            gates: [true, false, false],
            queue: composition(sector).into(),
            spawn_timer: 0.5,
            vent_timer: 0.0,
            spawned: 0,
        }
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
        let mut add = |count: u32, role, ranged| {
            out.extend((0..count).map(|_| Spawn { role, ranged, gate }));
        };
        add(anchor, Role::Anchor, false);
        add(duel, Role::Duelist, false);
        add(bite, Role::Fodder, false);
        add(spit, Role::Fodder, true);
    }
    out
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
    let living = enemies.iter().filter(|e| !e.dead).count();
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
        let pos = if spawn.role == Role::Anchor {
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
        let entity = commands
            .spawn((
                Enemy::new(spawn.role, spawn.ranged, spawn.gate, pos, delay),
                Body::new(spawn.role, pos),
            ))
            .id();
        events.write(SimEvent::EnemySpawned {
            entity,
            role: spawn.role,
            pos,
        });
    }

    // The next wave arrives once the current one is nearly spent.
    let waiting = director.queue.front().map(|s| s.gate);
    if let Some(wave) = waiting
        && director.spawned > 0
        && !director.gate_open(wave)
        && director.gate_open(wave.saturating_sub(1))
        && living <= WAVE_OVERLAP
    {
        director.gates[wave] = true;
        director.spawn_timer = 1.2;
        events.write(SimEvent::GateOpened { wave });
    }
    if living == 0 && director.queue.is_empty() && director.spawned > 0 && !director.cleared {
        director.cleared = true;
        events.write(SimEvent::SectorCleared);
    }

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
                });
            }
        }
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
            With<Barrel>,
        )>,
    >,
    mut events: MessageWriter<SimEvent>,
) {
    if !(director.cleared && input.pressed(|b| b.interact) && terminal_in_reach(&arena, &player)) {
        return;
    }
    let sector = director.sector + 1;
    *director = Director::new(sector, &mut rng);
    *arena = Arena::for_sector(sector);
    *nav = NavField::new(&arena);
    player.pos = arena.player_start;
    player.previous_pos = player.pos;
    player.velocity = Vec3::ZERO;
    player.threat = threat(sector);
    for entity in &leftovers {
        commands.entity(entity).despawn();
    }
    for &pos in &arena.barrels {
        commands.spawn(Barrel::new(pos));
    }
    events.write(SimEvent::SectorStarted { sector });
}

/// Whether the player is close enough to use the terminal.
pub fn terminal_in_reach(arena: &Arena, player: &Player) -> bool {
    (player.pos - arena.terminal).xz().length() < INTERACT_RANGE
}
