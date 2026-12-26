//! Headless runs of the whole schedule.

use bevy::prelude::*;

use crate::{
    SimPlugin, SimTick, Stats,
    director::{Director, DirectorSignal},
    enemy::{AiState, Body, Enemy, Role},
    events::SimEvent,
    input::PlayerInput,
    player::Player,
    start_run,
    tuning::heal,
};

fn app() -> App {
    let mut app = App::new();
    app.add_plugins(SimPlugin);
    app
}

fn step(app: &mut App, ticks: u32) {
    for _ in 0..ticks {
        app.world_mut().run_schedule(SimTick);
    }
}

/// Places one enemy in front of the player with the director held back.
fn spawn(app: &mut App, role: Role, distance: f32) -> Entity {
    let world = app.world_mut();
    // Hold the director's own spawns back.
    for gate in 0..3 {
        world.write_message(DirectorSignal::SetGate { gate, open: false });
    }
    let pos = world.resource::<Player>().pos + Vec3::NEG_Z * distance;
    world
        .spawn((Enemy::new(role, false, 0, pos, 0.0), Body::new(role, pos)))
        .id()
}

fn open_gate(app: &mut App) {
    step(app, 1);
    app.world_mut().write_message(DirectorSignal::SetGate {
        gate: 0,
        open: true,
    });
}

/// Every state a lone enemy passes through, in order.
fn phases(role: Role, distance: f32) -> Vec<AiState> {
    let mut app = app();
    let enemy = spawn(&mut app, role, distance);
    open_gate(&mut app);
    let mut seen = vec![AiState::Idle];
    for _ in 0..900 {
        step(&mut app, 1);
        let state = app.world().get::<Enemy>(enemy).unwrap().state;
        if seen.last() != Some(&state) {
            seen.push(state);
        }
        if seen.len() == 6 {
            break;
        }
    }
    seen
}

/// A slide breaks a Fodder attack before it lands.
#[test]
fn sliding_into_fodder_interrupts_its_lunge() {
    let mut app = app();
    let enemy = spawn(&mut app, Role::Fodder, 1.5);
    open_gate(&mut app);
    for _ in 0..120 {
        step(&mut app, 1);
        if app.world().get::<Enemy>(enemy).unwrap().state == AiState::Approach {
            break;
        }
    }
    // A slide lasts only while crouch is held.
    app.world_mut().resource_mut::<PlayerInput>().held.crouch = true;
    app.world_mut().resource_mut::<Player>().slide = 0.5;
    step(&mut app, 1);
    let state = app.world().get::<Enemy>(enemy).unwrap().state;
    assert_eq!(state, AiState::Recovery);
}

/// No role skips or reorders a phase of its attack.
#[test]
fn every_role_keeps_the_three_phase_cycle() {
    use AiState::{Approach, Cooldown, Execution, Idle, Recovery};
    for (role, distance) in [
        (Role::Fodder, 6.0),
        (Role::Duelist, 12.0),
        (Role::Anchor, 8.0),
    ] {
        assert_eq!(
            phases(role, distance),
            [Idle, Approach, Execution, Recovery, Cooldown, Idle],
            "{role:?}"
        );
    }
}

#[test]
fn closed_gates_keep_enemies_idle() {
    let mut app = app();
    let enemy = spawn(&mut app, Role::Fodder, 3.0);
    step(&mut app, 300);
    assert_eq!(
        app.world().get::<Enemy>(enemy).unwrap().state,
        AiState::Idle
    );
}

#[test]
fn a_lunge_hits_plating_first() {
    let mut app = app();
    spawn(&mut app, Role::Fodder, 4.0);
    open_gate(&mut app);
    step(&mut app, 90);
    let vitals = app.world().resource::<Player>().vitals;
    assert!(vitals.plating < crate::tuning::player::PLATING);
    assert_eq!(vitals.health, crate::tuning::player::HEALTH);
}

/// Killing with the gun-bash restores health.
#[test]
fn a_bash_kill_heals_health() {
    let mut app = app();
    let enemy = spawn(&mut app, Role::Fodder, 1.5);
    app.world_mut().get_mut::<Enemy>(enemy).unwrap().health = 1.0;
    app.world_mut().resource_mut::<Player>().vitals.health = 50.0;
    app.world_mut()
        .resource_mut::<crate::input::PlayerInput>()
        .held
        .melee = true;
    step(&mut app, 1);
    assert_eq!(app.world().resource::<Stats>().kills, 1);
    assert_eq!(
        app.world().resource::<Player>().vitals.health,
        50.0 + heal::FODDER
    );
}

/// A restart after death carries nothing over.
#[test]
fn an_idle_player_dies_and_the_run_restarts_clean() {
    let mut app = app();
    step(&mut app, 60 * 60);
    assert!(!app.world().resource::<Player>().alive());
    start_run(app.world_mut(), 0);
    let player = app.world().resource::<Player>();
    assert!(player.alive());
    assert_eq!(player.vitals, default());
    assert_eq!(app.world().resource::<Director>().sector, 1);
}

/// The simulation is deterministic.
#[test]
fn the_same_seed_replays_the_same_run() {
    let run = || {
        let mut app = app();
        start_run(app.world_mut(), 7);
        step(&mut app, 600);
        let player = app.world().resource::<Player>().vitals;
        let mut positions: Vec<String> = app
            .world_mut()
            .query::<&Body>()
            .iter(app.world())
            .map(|b| b.pos.to_string())
            .collect();
        positions.sort();
        (player.health, player.plating, positions)
    };
    assert_eq!(run(), run());
}

#[test]
fn events_report_damage() {
    let mut app = app();
    step(&mut app, 600);
    let messages = app.world().resource::<Messages<SimEvent>>();
    let mut cursor = messages.get_cursor();
    assert!(cursor.read(messages).any(|e| *e == SimEvent::PlatingHit));
}
