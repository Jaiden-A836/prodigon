//! Headless Prodigon simulation: pure data and a fixed-step schedule.
//!
//! Nothing here renders, plays audio or reads devices. A front end writes
//! [`input::PlayerInput`], runs [`SimTick`] sixty times a second and reads
//! the resulting components and [`events::SimEvent`] messages.

pub mod arena;
pub mod director;
pub mod enemy;
pub mod events;
pub mod hazards;
pub mod input;
pub mod nav;
pub mod physics;
pub mod player;
#[cfg(test)]
mod playtest;
pub mod tuning;
pub mod vitals;
pub mod weapons;

use bevy::{ecs::schedule::ScheduleLabel, prelude::*};

use crate::{
    arena::Arena,
    director::{Director, DirectorSignal},
    enemy::{Enemy, Role},
    events::SimEvent,
    hazards::{Barrel, Blasts, Bolt, Grenade, Hazard, Wave},
    input::PlayerInput,
    nav::NavField,
    player::Player,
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
    pub fn score_kill(&mut self, role: Role, events: &mut MessageWriter<SimEvent>) {
        self.kills += 1;
        self.chain += 1;
        self.chain_timer = tuning::chain::WINDOW;
        self.best_chain = self.best_chain.max(self.chain);
        let value = match role {
            Role::Fodder => 10,
            Role::Duelist => 50,
            Role::Anchor => 100,
        };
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
                    director::run,
                    player::movement,
                    weapons::arsenal,
                    hazards::shove,
                    hazards::grenades,
                    hazards::barrels,
                    hazards::blasts,
                    enemy::think,
                    enemy::separate,
                    hazards::bolts,
                    hazards::areas,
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

/// A fresh run: sector 1, full health and plating, all cooldowns clear.
pub fn start_run(world: &mut World, seed: u64) {
    let stale: Vec<Entity> = world
        .query_filtered::<Entity, Or<(
            With<Enemy>,
            With<Bolt>,
            With<Grenade>,
            With<Hazard>,
            With<Wave>,
            With<Barrel>,
        )>>()
        .iter(world)
        .collect();
    for entity in stale {
        world.despawn(entity);
    }

    let mut rng = SimRng(fastrand::Rng::with_seed(seed));
    let arena = Arena::for_sector(1);
    world.insert_resource(Director::new(1, &mut rng));
    world.insert_resource(NavField::new(&arena));
    for &pos in &arena.barrels {
        world.spawn(Barrel::new(pos));
    }
    world.insert_resource(Blasts::default());
    world.insert_resource(Player::new(arena.player_start));
    world.insert_resource(arena);
    world.insert_resource(rng);
    world.insert_resource(PlayerInput::default());
    world.insert_resource(SimTime::default());
    world.insert_resource(Stats::default());
}

#[cfg(test)]
mod tests;
