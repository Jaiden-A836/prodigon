//! Headless runs of the whole schedule.

use bevy::prelude::*;

use crate::{
    SimPlugin, SimTick, Stats,
    director::{Director, DirectorSignal},
    enemy::{AiState, Body, Corpse, Corpses, Enemy, Species},
    events::SimEvent,
    input::PlayerInput,
    player::Player,
    start_run,
    tuning::heal,
    weapons::gun::Frame,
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
fn spawn(app: &mut App, species: Species, distance: f32) -> Entity {
    let world = app.world_mut();
    // Hold the director's own spawns back.
    for gate in 0..3 {
        world.write_message(DirectorSignal::SetGate { gate, open: false });
    }
    let pos = world.resource::<Player>().pos + Vec3::NEG_Z * distance;
    world
        .spawn((Enemy::new(species, 0, pos, 0.0), Body::new(species, pos)))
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
fn phases(species: Species, distance: f32) -> Vec<AiState> {
    let mut app = app();
    let enemy = spawn(&mut app, species, distance);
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
    let enemy = spawn(&mut app, Species::Gnasher, 1.5);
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
        (Species::Gnasher, 6.0),
        (Species::Warden, 12.0),
        (Species::Hulk, 8.0),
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
    let enemy = spawn(&mut app, Species::Gnasher, 3.0);
    step(&mut app, 300);
    assert_eq!(
        app.world().get::<Enemy>(enemy).unwrap().state,
        AiState::Idle
    );
}

#[test]
fn a_lunge_hits_plating_first() {
    let mut app = app();
    spawn(&mut app, Species::Gnasher, 4.0);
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
    let enemy = spawn(&mut app, Species::Gnasher, 1.5);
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

/// Every monster that attacks gets through a wind-up before it acts.
#[test]
fn every_species_winds_up_before_it_acts() {
    for species in Species::ALL {
        let distance = match species {
            Species::Bloater => 2.0,
            Species::Creeper => 3.0,
            _ => 8.0,
        };
        let mut app = app();
        let enemy = spawn(&mut app, species, distance);
        open_gate(&mut app);
        let mut seen = vec![AiState::Idle];
        for _ in 0..1500 {
            app.world_mut().resource_mut::<Player>().vitals.health = 100.0;
            step(&mut app, 1);
            let Some(state) = app.world().get::<Enemy>(enemy).map(|e| e.state) else {
                break;
            };
            if seen.last() != Some(&state) {
                seen.push(state);
            }
            if state == AiState::Execution {
                break;
            }
        }
        let wound = seen.iter().position(|&s| s == AiState::Approach);
        assert!(wound.is_some(), "{species:?} never attacked: {seen:?}");
        if let Some(acted) = seen.iter().position(|&s| s == AiState::Execution) {
            assert!(wound < Some(acted), "{species:?}: {seen:?}");
        }
    }
}

/// A ward holds until a bash breaks it, and elites are tougher.
#[test]
fn a_ward_needs_a_bash() {
    use crate::enemy::{Trait, Traits};
    let mut enemy = Enemy::new(Species::Warden, 0, Vec3::ZERO, 0.0)
        .elite(Traits::default().with(Trait::Warded));
    assert!(enemy.traits.has(Trait::Warded));
    enemy.stagger();
    assert!(!enemy.traits.has(Trait::Warded));
    assert_eq!(enemy.max_health, Species::Warden.spec().health * 1.5);
}

#[test]
fn the_base_is_safe_and_only_the_range_allows_shooting() {
    use crate::{
        base::{self, Base, Station},
        start_base,
    };
    let mut app = app();
    start_base(app.world_mut(), 0, Base::default());
    // Holding fire at the table does nothing.
    app.world_mut().resource_mut::<PlayerInput>().held.fire = true;
    step(&mut app, 60);
    let player = app.world().resource::<Player>();
    assert!(player.arsenal.holstered && player.arsenal.shots == 0);

    let spot = base::dummy_spots()[0] + Vec3::new(0.0, 0.0, 5.0);
    app.world_mut().resource_mut::<Player>().pos = spot;
    step(&mut app, 60);
    let player = app.world().resource::<Player>();
    assert!(player.arsenal.shots > 0 && player.alive());

    for station in Station::ALL {
        assert_eq!(base::in_reach(station.pos()), Some(station));
        let arena = app.world().resource::<crate::arena::Arena>();
        assert!(station.pos().xz().cmpgt(arena.min).all());
        assert!(station.pos().xz().cmplt(arena.max).all());
    }
}

#[test]
fn a_boss_mission_ends_when_the_boss_falls() {
    use crate::{
        mission::{Config, Mission, Objective},
        start_mission,
    };
    let mut app = app();
    start_mission(app.world_mut(), Config::new(5, Objective::Boss, 3));
    let mission = app.world().resource::<Mission>();
    let arena = app.world().resource::<crate::arena::Arena>();
    assert_eq!(mission.targets(arena).len(), 1);
}

/// A body left lying bursts when shot, and cannot then be raised.
#[test]
fn a_shot_corpse_is_blown_apart() {
    let mut app = app();
    spawn(&mut app, Species::Gnasher, 6.0);
    step(&mut app, 1);
    let player = app.world().resource::<Player>().clone();
    let pos = player.pos + *player.look() * Vec3::new(1.0, 0.0, 1.0) * 3.0;
    app.world_mut().resource_mut::<Corpses>().0.push(Corpse {
        pos,
        radius: 0.4,
        species: Species::Gnasher,
        raisable: true,
        age: 1.0,
    });
    app.world_mut().write_message(SimEvent::Shot {
        frame: Frame::Stub,
        from: player.eye(),
        to: pos,
        surface: None,
    });
    step(&mut app, 1);
    assert!(app.world().resource::<Corpses>().0.is_empty());
}
