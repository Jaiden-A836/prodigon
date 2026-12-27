//! Headless Prodigon simulation: pure data and a fixed-step schedule.
//!
//! Nothing here renders, plays audio or reads devices. A front end writes
//! [`input::PlayerInput`], runs [`SimTick`] sixty times a second and reads
//! the resulting components and [`events::SimEvent`] messages.

pub mod arena;
pub mod base;
pub mod campaign;
pub mod contract;
pub mod director;
pub mod enemy;
pub mod events;
pub mod hazards;
pub mod input;
pub mod loot;
pub mod mission;
pub mod nav;
pub mod physics;
pub mod player;
#[cfg(test)]
mod playtest;
pub mod props;
pub mod region;
pub mod seed;
pub mod tuning;
pub mod vitals;
pub mod weapons;

use bevy::{ecs::schedule::ScheduleLabel, prelude::*};

use crate::director::Mutator;
use crate::props::Prop;
use crate::{
    arena::Arena,
    base::{Base, Dummy},
    director::{Director, DirectorSignal},
    enemy::{Corpses, Enemy},
    events::SimEvent,
    hazards::{Blasts, Bolt, Grenade, Hazard, Wave},
    input::PlayerInput,
    loot::Pickup,
    mission::Mission,
    nav::NavField,
    player::Player,
    weapons::{Patch, Shot},
};

/// One deterministic simulation step.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct SimTick;

/// The only randomness in the simulation, seeded per run.
#[derive(Resource)]
pub struct SimRng(pub fastrand::Rng);

/// The simulation clock, counted in ticks.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct SimTime {
    pub tick: u64,
}

impl SimTime {
    /// Whether distance polling happens on this tick.
    pub fn is_poll(&self) -> bool {
        self.tick.is_multiple_of(tuning::POLL_EVERY)
    }
}

/// Totals for the current run.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Stats {
    pub kills: u32,
    pub score: u32,
    /// Kills in quick succession.
    pub chain: u32,
    /// Seconds left before the chain breaks.
    pub chain_timer: f32,
    pub best_chain: u32,
}

impl Stats {
    /// Counts a kill, extending the chain it multiplies the score by.
    pub fn score_kill(&mut self, value: u32, events: &mut MessageWriter<SimEvent>) {
        self.kills += 1;
        self.chain += 1;
        self.chain_timer = tuning::chain::WINDOW;
        self.best_chain = self.best_chain.max(self.chain);
        self.score += value * self.chain.min(10);
        if self.chain >= 2 {
            events.write(SimEvent::Chain { length: self.chain });
        }
        if self.chain == tuning::chain::OVERDRIVE {
            events.write(SimEvent::OverdriveStarted);
        }
    }

    /// Whether the chain is long enough to speed the weapons up.
    pub fn overdrive(&self) -> bool {
        self.chain >= tuning::chain::OVERDRIVE
    }
}

/// Adds the headless game simulation to an app.
pub struct SimPlugin;

impl Plugin for SimPlugin {
    /// Registers the simulation's messages, state and systems.
    fn build(&self, app: &mut App) {
        app.add_message::<SimEvent>()
            .add_message::<DirectorSignal>()
            .init_schedule(SimTick)
            .add_systems(
                SimTick,
                (
                    advance_time,
                    director::signals,
                    (mission::run, base::run, loot::take, contract::run).chain(),
                    director::run,
                    arena::open_doors,
                    player::movement,
                    (
                        weapons::arsenal,
                        weapons::shots::fly,
                        weapons::resolve::linger,
                        weapons::resolve::resolve,
                    )
                        .chain(),
                    hazards::shove,
                    hazards::grenades,
                    props::run,
                    hazards::blasts,
                    enemy::think,
                    enemy::separate,
                    hazards::bolts,
                    hazards::areas,
                    enemy::gib_corpses,
                    director::interact,
                    player::regenerate,
                    cool_chain,
                    latch_input,
                )
                    .chain()
                    .run_if(player_alive),
            );
        start_run(app.world_mut(), 0);
    }
}

fn advance_time(mut time: ResMut<SimTime>) {
    time.tick += 1;
}

fn cool_chain(mut stats: ResMut<Stats>) {
    if stats.chain_timer > 0.0 {
        stats.chain_timer -= tuning::DT;
        if stats.chain_timer <= 0.0 {
            stats.chain = 0;
        }
    }
}

fn latch_input(mut input: ResMut<PlayerInput>) {
    input.previous = input.held;
}

fn player_alive(player: Res<Player>) -> bool {
    player.alive()
}

/// A fresh run of the arenas: sector 1, full health and plating, all cooldowns
/// clear.
pub fn start_run(world: &mut World, seed: u64) {
    let mut rng = SimRng(fastrand::Rng::with_seed(seed));
    let arena = Arena::for_sector(1);
    let director = Director::new(1, &mut rng);
    world.remove_resource::<Mission>();
    begin(world, arena, director, rng);
}

/// Drops the player into a freshly drawn mission.
pub fn start_mission(world: &mut World, config: mission::Config) {
    let rng = SimRng(seed::stream(config.seed, "combat"));
    let (mission, arena) = Mission::new(config);
    let director = Director::mission(mission.config.mutator, mission.encounters.len() + 1);
    let loot = mission.loot.clone();
    let props = mission.props.clone();
    world.insert_resource(mission);
    begin(world, arena, director, rng);
    match world.resource::<Director>().mutator {
        Some(Mutator::LowGravity) => world.resource_mut::<Player>().gravity = 0.45,
        Some(Mutator::Brittle) => world.resource_mut::<Player>().threat = 1.5,
        _ => {}
    }
    for pickup in loot {
        world.spawn(pickup);
    }
    for (pos, kind) in props {
        world.spawn(Prop::new(kind, pos));
    }
}

/// Walks the player into the base, with dummies waiting on the range.
pub fn start_base(world: &mut World, completed: u32, base: Base) {
    let rng = SimRng(fastrand::Rng::with_seed(u64::from(completed)));
    let arena = base::arena(completed);
    // Its one gate stays shut, so the dummies never wake.
    // Gate 1 is open for whatever is called up on the range.
    let mut director = Director::mission(None, 2);
    director.release(1, []);
    world.remove_resource::<Mission>();
    begin(world, arena, director, rng);
    world.insert_resource(base);
    for (spot, species) in base::dummy_spots().into_iter().zip([
        enemy::Species::Gnasher,
        enemy::Species::Warden,
        enemy::Species::Hulk,
    ]) {
        let mut dummy = Enemy::new(species, 0, spot, 0.0);
        dummy.health = 600.0;
        dummy.max_health = 600.0;
        let mut body = enemy::Body::new(species, spot);
        body.yaw = std::f32::consts::PI;
        world.spawn((dummy, body, Dummy { pos: spot }));
    }
}

/// Clears the last fight out and sets up a new one.
fn begin(world: &mut World, mut arena: Arena, director: Director, rng: SimRng) {
    // Every load gets its own number, so that whatever draws it can tell.
    arena.id = world.get_resource::<Arena>().map_or(0, |a| a.id + 1);
    let stale: Vec<Entity> = world
        .query_filtered::<Entity, Or<(
            With<Enemy>,
            With<Bolt>,
            With<Grenade>,
            With<Hazard>,
            With<Wave>,
            With<Prop>,
            With<Shot>,
            With<Patch>,
            With<Pickup>,
        )>>()
        .iter(world)
        .collect();
    for entity in stale {
        world.despawn(entity);
    }

    world.remove_resource::<Base>();
    world.insert_resource(director);
    world.insert_resource(NavField::new(&arena));
    for &pos in &arena.barrels {
        world.spawn(Prop::barrel(pos));
    }
    world.insert_resource(Blasts::default());
    world.insert_resource(Corpses::default());
    world.insert_resource(weapons::Blows::default());
    let mut player = Player::new(arena.player_start);
    // Start looking at the way out rather than at a wall.
    let ways = arena
        .doors
        .iter()
        .map(|d| (d.block.min + d.block.max) / 2.0);
    if let Some(way) = ways.min_by(|a, b| {
        a.distance_squared(player.pos)
            .total_cmp(&b.distance_squared(player.pos))
    }) {
        let to = way - player.pos;
        player.yaw = (-to.x).atan2(-to.z);
    }
    world.insert_resource(player);
    world.insert_resource(arena);
    world.insert_resource(rng);
    world.insert_resource(PlayerInput::default());
    world.insert_resource(SimTime::default());
    world.insert_resource(Stats::default());
}

#[cfg(test)]
mod tests;
