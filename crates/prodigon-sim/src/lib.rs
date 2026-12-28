//! Headless Prodigon simulation: pure data and a fixed-step schedule.
//!
//! Nothing here renders, plays audio or reads devices. A front end writes
//! [`input::PlayerInput`], runs [`SimTick`] sixty times a second and reads
//! the resulting components and [`events::SimEvent`] messages.

pub mod arena;
pub mod base;
pub mod boss;
pub mod burst;
pub mod campaign;
pub mod checkpoint;
pub mod director;
pub mod enemy;
pub mod events;
pub mod garrison;
pub mod gear;
pub mod hazards;
pub mod input;
pub mod mission;
pub mod nav;
pub mod physics;
pub mod player;
#[cfg(test)]
mod playtest;
pub mod props;
pub mod region;
pub mod seed;
pub mod shove;
pub mod side;
pub mod situation;
pub mod story;
pub mod surprise;
pub mod tuning;
pub mod turmoil;
pub mod vitals;
pub mod weapons;
pub mod world;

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
    /// Black Iron gathered in the level, safe once banked.
    pub iron: u32,
}

/// Adds the headless game simulation to an app.
pub struct SimPlugin;

impl Plugin for SimPlugin {
    /// Registers the simulation's messages, state and systems.
    fn build(&self, app: &mut App) {
        app.init_resource::<boss::Distance>();
        app.add_message::<SimEvent>()
            .add_message::<burst::Burst>()
            .add_message::<DirectorSignal>()
            .init_schedule(SimTick)
            .add_systems(
                SimTick,
                (
                    advance_time,
                    director::signals,
                    (
                        mission::run,
                        base::run,
                        garrison::run,
                        side::run,
                        surprise::run,
                    )
                        .chain(),
                    director::run,
                    (arena::open_doors, arena::work_lifts).chain(),
                    player::movement,
                    (
                        weapons::arsenal,
                        weapons::shots::fly,
                        weapons::resolve::linger,
                        weapons::resolve::resolve,
                    )
                        .chain(),
                    hazards::shove,
                    (hazards::grenades, burst::burst).chain(),
                    props::run,
                    hazards::blasts,
                    enemy::stir,
                    (
                        (
                            enemy::support::parasites,
                            enemy::support::auras,
                            enemy::support::trails,
                            (boss::rulers, turmoil::watch, turmoil::siege, gear::relics).chain(),
                            enemy::think,
                        )
                            .chain(),
                        shove::run,
                    )
                        .chain(),
                    enemy::separate,
                    (burst::wards, hazards::bolts).chain(),
                    hazards::areas,
                    enemy::gib_corpses,
                    director::interact,
                    player::regenerate,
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
    world.remove_resource::<turmoil::Siege>();
    begin(world, arena, director, rng);
}

/// Drops the player into a freshly drawn mission.
pub fn start_mission(world: &mut World, config: mission::Config) {
    let rng = SimRng(seed::stream(config.seed, "combat"));
    let (mission, arena) = Mission::new(config);
    let mut director = Director::mission(mission.config.mutator, mission.encounters.len() + 1);
    director.rules = mission.config.rules;
    let props = mission.props.clone();
    let mut mission = mission;
    let residents = mission.residents(&arena);
    let start = arena.player_start;
    let rules = mission.config.rules;
    let modules = mission.config.modules;
    let seed = mission.config.seed;
    world.remove_resource::<turmoil::Siege>();
    world.insert_resource(boss::Distance::default());
    world.insert_resource(mission);
    begin(world, arena, director, rng);
    world.resource_mut::<Player>().rules = rules;
    world.resource_mut::<Player>().modules = modules;
    // Relics lie in the hidden rooms, or failing those far from the way in.
    let arena = world.resource::<Arena>();
    let mut hidden: Vec<Vec3> = arena
        .rooms
        .iter()
        .skip(1)
        .filter(|r| r.kind == arena::RoomKind::Treasure || !r.main)
        .map(|r| r.objective)
        .collect();
    let mut rng = seed::stream(seed, "relics");
    rng.shuffle(&mut hidden);
    for pos in hidden.into_iter().take(2) {
        let relic = gear::Relic::ALL[rng.usize(..gear::Relic::ALL.len())];
        world.spawn(gear::Shrine { relic, pos });
    }
    world.resource_mut::<Player>().recall = (!rules.doomed).then_some(start);
    let mutator = world.resource::<Director>().mutator;
    for mut resident in residents {
        director::prepare(&mut resident.0, mutator);
        world.spawn(resident);
    }
    // Whoever is waiting out there stands where they were found.
    let surprise = world.resource::<mission::Mission>().surprise;
    if let Some(found) = surprise
        && let Some(person) = garrison::stranger(found.kind, found.spot)
    {
        world.spawn(person);
    }
    match world.resource::<Director>().mutator {
        Some(Mutator::LowGravity) => world.resource_mut::<Player>().gravity = 0.45,
        Some(Mutator::Brittle) => world.resource_mut::<Player>().threat = 1.5,
        _ => {}
    }
    for (pos, kind) in props {
        world.spawn(Prop::new(kind, pos));
    }
}

/// The Bastion under attack: its gate spills monsters into the great hall, and
/// those posted as guards fight back.
pub fn start_siege(world: &mut World, config: &mission::Config, guards: u32) {
    start_base(world, config.danger, Base::default());
    world.remove_resource::<Base>();
    let dummies: Vec<Entity> = world
        .query_filtered::<Entity, With<Dummy>>()
        .iter(world)
        .collect();
    for dummy in dummies {
        world.despawn(dummy);
    }
    let mut player = world.resource_mut::<Player>();
    player.rules = config.rules;
    player.modules = config.modules;
    world.resource_mut::<Player>().modules = config.modules;
    world.insert_resource(turmoil::Siege::new(config, guards));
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
    world.remove_resource::<turmoil::Siege>();
    begin(world, arena, director, rng);
    let arrival = base.arrival;
    let survivors = base.war.survivors;
    world.insert_resource(base);
    for vanguard in garrison::roll_call()
        .into_iter()
        .chain(garrison::quarter(survivors))
    {
        world.spawn(vanguard);
    }
    // A newcomer wakes in the vault instead.
    if arrival.is_some() {
        world.resource_mut::<Player>().pos = garrison::VAULT;
    }
    // Backs to the gate, whatever else the hall holds.
    world.resource_mut::<Player>().yaw = std::f32::consts::PI;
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
            With<garrison::Vanguard>,
            With<Enemy>,
            With<Bolt>,
            With<Grenade>,
            With<Hazard>,
            With<Wave>,
            With<Prop>,
            With<Shot>,
            With<Patch>,
            With<gear::Shrine>,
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
