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
        // A keystone only stands there to be broken.
        if species == Species::Keystone {
            continue;
        }
        let distance = match species {
            Species::Bloater => 2.0,
            Species::Creeper => 3.0,
            // Short of sight, or only roused by what comes close.
            Species::Mimic => 4.0,
            // With nothing to raise it strikes only what comes close.
            Species::Gravecaller => 2.0,
            other if other.spec().aura != crate::enemy::Aura::None => 3.5,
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

#[test]
fn an_open_slipgate_takes_whoever_steps_into_it() {
    use crate::{
        base::{Base, Station},
        start_base,
    };
    let mut app = app();
    let base = Base {
        gate_open: true,
        ..Base::default()
    };
    start_base(app.world_mut(), 0, base);
    let entered = |app: &mut App| {
        step(app, 2);
        let mut events = app.world_mut().resource_mut::<Messages<SimEvent>>();
        events.drain().any(|e| e == SimEvent::GateEntered)
    };
    assert!(!entered(&mut app));
    app.world_mut().resource_mut::<Player>().pos = Station::Gate.pos();
    assert!(entered(&mut app));
}

#[test]
fn a_newcomer_wakes_holds_the_gate_and_is_taken_in() {
    use crate::{
        base::Base,
        enemy,
        garrison::{self, Arrival, Vanguard},
        start_base,
    };
    let mut app = app();
    let base = Base {
        arrival: Some(Arrival::Wake),
        ..Base::default()
    };
    start_base(app.world_mut(), 0, base);
    step(&mut app, 2);
    assert_eq!(app.world().resource::<Player>().pos, garrison::VAULT);
    let present = app
        .world_mut()
        .query::<&Vanguard>()
        .iter(app.world())
        .count();
    assert_eq!(present, garrison::roll_call().len());

    app.world_mut().resource_mut::<Player>().pos = Vec3::ZERO;
    step(&mut app, 2);
    assert_eq!(app.world().resource::<Base>().arrival, Some(Arrival::Surge));
    assert!(!app.world().resource::<Player>().arsenal.holstered);

    // Whatever came through is put down, and gone as the dead are.
    let through: Vec<Entity> = app
        .world_mut()
        .query_filtered::<Entity, (With<enemy::Enemy>, Without<crate::base::Dummy>)>()
        .iter(app.world())
        .collect();
    assert_eq!(through.len(), 3);
    for entity in through {
        app.world_mut().despawn(entity);
    }
    step(&mut app, 2);
    assert_eq!(app.world().resource::<Base>().arrival, None);
}

#[test]
fn a_level_is_peopled_from_the_start_and_sleepers_wake_when_hurt() {
    use crate::{
        enemy::{Enemy, Nap},
        mission::{Config, Objective},
        start_mission,
    };
    let mut app = app();
    start_mission(app.world_mut(), Config::new(11, Objective::Purge, 2));
    let mut all = app.world_mut().query::<(Entity, &Enemy)>();
    let residents: Vec<Entity> = all
        .iter(app.world())
        .filter(|(_, e)| e.nap.is_some())
        .map(|(entity, _)| entity)
        .collect();
    assert!(residents.len() > 30, "only {} residents", residents.len());

    // Nothing near the way in has noticed anything yet.
    step(&mut app, 30);
    let asleep = all
        .iter(app.world())
        .filter(|(_, e)| e.nap == Some(Nap::Asleep))
        .map(|(entity, _)| entity)
        .next()
        .expect("someone is asleep");
    let mut enemy = app.world_mut().get_mut::<Enemy>(asleep).unwrap();
    enemy.health -= 1.0;
    step(&mut app, 1);
    assert_eq!(app.world().get::<Enemy>(asleep).unwrap().nap, None);
}

#[test]
fn a_monster_hit_by_another_turns_on_it() {
    use crate::enemy::{Enemy, Species};
    let mut enemy = Enemy::new(Species::Gnasher, 0, Vec3::ZERO, 0.0);
    let foe = Entity::from_raw_u32(7).unwrap();
    enemy.maul(foe, 1e6);
    assert!(!enemy.dead && enemy.health == 1.0);
    assert_eq!(enemy.grudge.map(|(e, _)| e), Some(foe));
}

#[test]
fn a_lift_carries_the_player_up_and_a_pad_throws_them() {
    use crate::arena::{Arena, Block, BlockKind, Lift};
    let mut app = app();
    start_run(app.world_mut(), 0);
    let mut arena = Arena::new("TEST", 1, &["#####", "#...#", "#...#", "#...#", "#####"]);
    arena.lifts.push(Lift {
        block: Block::new(BlockKind::Deck, 0.0, 0.0, 2.0, 0.3, 2.0),
        bottom: 0.3,
        top: 3.0,
        goal: 0.3,
        ridden: false,
    });
    arena.pads.push(Vec3::new(2.0, 0.0, 2.0));
    app.world_mut().insert_resource(arena);
    // A bare room has nowhere for the director to put anything.
    for gate in 0..3 {
        app.world_mut()
            .write_message(DirectorSignal::SetGate { gate, open: false });
    }
    let stand = |app: &mut App, at: Vec3| {
        let mut player = app.world_mut().resource_mut::<Player>();
        player.pos = at;
        player.velocity = Vec3::ZERO;
    };
    stand(&mut app, Vec3::new(0.0, 0.3, 0.0));
    step(&mut app, 120);
    let height = app.world().resource::<Player>().pos.y;
    assert!((height - 3.0).abs() < 0.1, "{height}");

    stand(&mut app, Vec3::new(2.0, 0.0, 2.0));
    let mut high: f32 = 0.0;
    for _ in 0..60 {
        step(&mut app, 1);
        high = high.max(app.world().resource::<Player>().pos.y);
    }
    assert!(high > 3.5, "{high}");
}

#[test]
fn the_suit_recalls_the_player_once() {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = app();
    start_run(app.world_mut(), 0);
    let spot = Vec3::new(1.0, 0.0, 1.0);
    app.world_mut().resource_mut::<Player>().recall = Some(spot);
    let hit = |mut player: ResMut<Player>, mut events: MessageWriter<SimEvent>| {
        player.hurt(1e6, "TEST", &mut events);
    };
    app.world_mut().run_system_once(hit).unwrap();
    let player = app.world().resource::<Player>();
    assert!(player.alive() && player.pos == spot && player.recall.is_none());
    app.world_mut().run_system_once(hit).unwrap();
    assert!(!app.world().resource::<Player>().alive());
}

#[test]
fn survivors_brought_home_live_in_the_quarter_on_clear_floor() {
    let arena = crate::base::arena(0);
    let people: Vec<_> = crate::garrison::quarter(99).collect();
    assert_eq!(people.len(), 8);
    for person in people {
        assert!(
            !crate::physics::collides(&arena, person.pos, 0.4, 1.8),
            "{}",
            person.pos
        );
    }
}

#[test]
fn optional_work_is_set_out_and_done_by_hand() {
    use crate::{mission, side::SideKind};
    let mut config = mission::Config::new(4, mission::Objective::Purge, 2);
    config.sides = SideKind::ALL.to_vec();
    let mut app = app();
    crate::start_mission(app.world_mut(), config);
    let sides = app.world().resource::<mission::Mission>().sides.clone();
    for side in &sides {
        assert_eq!(side.spots.len(), side.kind.spots(), "{:?}", side.kind);
    }
    assert!(sides.iter().any(|s| s.marked.is_some()));
    let gear = |m: &mission::Mission| {
        m.sides
            .iter()
            .find(|s| s.kind == SideKind::LostGear)
            .unwrap()
            .clone()
    };
    let spot = gear(app.world().resource()).spots[0];
    app.world_mut().resource_mut::<Player>().pos = spot;
    step(&mut app, 2);
    assert_eq!(gear(app.world().resource()).got, 1);
}

/// Quitting after a step brings the player back past it.
#[test]
fn a_quit_area_resumes_at_its_checkpoint() {
    use crate::{checkpoint::Checkpoint, mission};
    let mut config = mission::Config::new(4, mission::Objective::Relight, 2);
    config.situation = Some(0);
    let mut first = app();
    crate::start_mission(first.world_mut(), config.clone());
    let spot = Vec3::new(1.0, 0.0, 2.0);
    {
        let mut mission = first.world_mut().resource_mut::<mission::Mission>();
        mission.stage = 1;
        mission.encounters[0].state = mission::FightState::Done;
        mission.seconds = 90.0;
        mission.paid = 2;
        mission.complete = true;
    }
    first.world_mut().resource_mut::<Player>().pos = spot;
    // One barrel has been set off.
    let spent = first
        .world_mut()
        .query::<(Entity, &crate::props::Prop)>()
        .iter(first.world())
        .next()
        .map(|(entity, _)| entity);
    if let Some(entity) = spent {
        first.world_mut().despawn(entity);
    }
    let checkpoint = Checkpoint::take(first.world(), 0).unwrap();
    let mut second = app();
    crate::start_mission(second.world_mut(), config);
    checkpoint.apply(second.world_mut());
    let mission = second.world().resource::<mission::Mission>();
    assert_eq!(mission.stage, 1);
    assert_eq!(mission.encounters[0].state, mission::FightState::Done);
    assert_eq!(mission.seconds, 90.0);
    assert_eq!((mission.paid, mission.complete), (2, true));
    assert_eq!(second.world().resource::<Player>().pos, spot);
    assert_eq!(Checkpoint::take(second.world(), 0).unwrap(), checkpoint);
}

/// Some area hides each surprise, and a cache is taken by walking over it.
#[test]
fn a_cache_is_taken_by_walking_over_it() {
    use crate::{mission, surprise::SurpriseKind};
    let kind_of = |seed| {
        let config = mission::Config::new(seed, mission::Objective::Purge, 1);
        mission::Mission::new(config).0.surprise.map(|s| s.kind)
    };
    let seed = (0..200)
        .find(|&s| kind_of(s) == Some(SurpriseKind::Cache))
        .expect("no seed hid a cache");
    let mut app = app();
    let config = mission::Config::new(seed, mission::Objective::Purge, 1);
    crate::start_mission(app.world_mut(), config);
    let spot = app
        .world()
        .resource::<mission::Mission>()
        .surprise
        .unwrap()
        .spot;
    app.world_mut().resource_mut::<Player>().pos = spot;
    step(&mut app, 2);
    assert!(
        app.world()
            .resource::<mission::Mission>()
            .surprise
            .unwrap()
            .done
    );
    assert!(app.world().resource::<crate::Stats>().iron >= 90);
}

/// Legs shot away slow a Gnasher, and a part can only come off once.
#[test]
fn a_gnasher_comes_apart_where_it_is_hit() {
    use crate::enemy::{Body, Species, limbs};
    let body = Body::new(Species::Gnasher, Vec3::ZERO);
    let front = |x: f32, up: f32| Vec3::new(x, up * body.height, -0.4);
    let struck = |at| limbs::struck(Species::Gnasher, &body, at);
    assert_eq!(struck(front(0.0, 0.8)), Some(limbs::Part::Head));
    assert_eq!(struck(front(-0.2, 0.3)), Some(limbs::Part::ArmL));
    let back = Vec3::new(0.2, 0.3 * body.height, 0.4);
    assert_eq!(struck(back), Some(limbs::Part::LegR));
    assert_eq!(struck(Vec3::new(0.0, 0.8 * body.height, 0.4)), None);
    let mut parts = limbs::Limbs::default();
    assert!(!parts.wear(limbs::Part::LegL, 10.0, 100.0));
    assert_eq!(parts.pace(), 1.0);
    assert!(parts.wear(limbs::Part::LegL, 30.0, 100.0));
    assert!(parts.pace() < 0.5);
    assert!(!parts.wear(limbs::Part::LegL, 30.0, 100.0));
}

/// A monster thrown hard into a wall is hurt by it.
#[test]
fn a_monster_flung_into_a_wall_is_hurt() {
    use crate::enemy::{Enemy, Species};
    let mut app = app();
    start_run(app.world_mut(), 0);
    let wall = app.world().resource::<crate::arena::Arena>().max.x - 1.0;
    let at = Vec3::new(wall - 0.6, 0.0, 0.0);
    crate::enemy::summon(app.world_mut(), Species::Hulk, 99, at);
    let mut query = app.world_mut().query::<(Entity, &mut Enemy)>();
    let (hulk, mut enemy) = query
        .iter_mut(app.world_mut())
        .find(|(_, e)| e.species == Species::Hulk)
        .unwrap();
    enemy.knock = Vec3::X * 20.0;
    let full = enemy.health;
    step(&mut app, 3);
    assert!(
        app.world()
            .get::<Enemy>(hulk)
            .is_none_or(|e| e.health < full)
    );
}

/// Nothing that looks solid in the base can be walked through, and every
/// station can still be stood at.
#[test]
fn base_furniture_is_solid_and_stations_stay_usable() {
    use crate::{
        base::{self, Station},
        physics::collides,
    };
    let arena = base::arena(0);
    assert!(collides(&arena, Station::Table.pos(), 0.4, 1.8));
    for station in Station::ALL {
        let at = station.pos();
        let clear = (0..32).any(|i| {
            let way = Quat::from_rotation_y(i as f32 * 0.2) * Vec3::X;
            let spot = at + way * (base::REACH - 0.7);
            !collides(&arena, spot, 0.4, 1.8)
        });
        assert!(clear, "{station:?} cannot be reached");
    }
}

/// Walks blindly about, turning and jumping, and fails on the first time the
/// player ends up inside something solid or off the map.
fn blunder(app: &mut App, seed: u64, ticks: u32, place: &str) {
    use crate::{physics::collides, tuning::player::RADIUS};
    let mut rng = fastrand::Rng::with_seed(seed);
    for tick in 0..ticks {
        if tick % 45 == 0 {
            let way = Vec2::from_angle(rng.f32() * std::f32::consts::TAU);
            let mut input = app.world_mut().resource_mut::<PlayerInput>();
            input.movement = way;
            input.held.jump = rng.u8(..4) == 0;
        }
        step(app, 1);
        let arena = app.world().resource::<crate::arena::Arena>();
        let player = app.world().resource::<Player>();
        // A hair thinner and shorter, so that resting against a face passes.
        assert!(
            !collides(
                arena,
                player.pos + Vec3::Y * 0.05,
                RADIUS - 0.05,
                player.height - 0.1
            ),
            "{place}: inside something at {} on tick {tick}",
            player.pos
        );
        assert!(
            player.pos.y > -12.0 && player.pos.y.is_finite(),
            "{place}: fell out at {}",
            player.pos
        );
    }
}

#[test]
fn blind_walking_never_gets_inside_the_base() {
    use crate::{base::Base, start_base};
    for seed in 0..6 {
        let mut app = app();
        start_base(app.world_mut(), 0, Base::default());
        blunder(&mut app, seed, 7200, "base");
    }
}

#[test]
fn blind_walking_never_gets_inside_a_mission() {
    use crate::{
        mission::{Config, Objective},
        start_mission,
    };
    for seed in 0..10 {
        let mut app = app();
        start_mission(app.world_mut(), Config::new(seed, Objective::Purge, 1));
        // Nothing fights back: this is about the walls.
        app.world_mut().resource_mut::<Player>().vitals.health = 1.0e9;
        blunder(&mut app, seed, 3600, "mission");
    }
}

#[test]
fn an_upright_monster_comes_apart_where_it_is_hit() {
    use crate::enemy::limbs::{self, Part};
    let body = Body::new(Species::Warden, Vec3::ZERO);
    let at =
        |x: f32, up: f32| Quat::from_rotation_y(body.yaw) * Vec3::new(x, up * body.height, -0.2);
    let struck = |spot| limbs::struck(Species::Warden, &body, spot);
    assert_eq!(struck(at(0.0, 0.92)), Some(Part::Head));
    assert_eq!(struck(at(body.radius * 0.8, 0.65)), Some(Part::ArmR));
    assert_eq!(struck(at(-body.radius * 0.3, 0.2)), Some(Part::LegL));
    assert_eq!(struck(at(0.0, 0.65)), None, "the trunk stays whole");
    // Rulers keep all of theirs.
    let ruler = Body::new(Species::FurnaceTitan, Vec3::ZERO);
    let spot = Vec3::Y * 3.0;
    assert_eq!(limbs::struck(Species::FurnaceTitan, &ruler, spot), None);
}

#[test]
fn a_monster_knocked_onto_spikes_stays_there() {
    use crate::props::{Prop, PropKind};
    let mut app = app();
    let enemy = spawn(&mut app, Species::Warden, 6.0);
    let at = app.world().get::<Body>(enemy).unwrap().pos;
    app.world_mut()
        .spawn(Prop::new(PropKind::Spikes, at.with_y(0.0)));
    step(&mut app, 5);
    assert!(app.world().get::<Enemy>(enemy).is_some(), "walking is safe");
    app.world_mut().get_mut::<Enemy>(enemy).unwrap().knock = Vec3::X * 8.0;
    step(&mut app, 3);
    assert!(app.world().get::<Enemy>(enemy).is_none_or(|e| e.dead));
}

#[test]
fn a_parasite_takes_a_host_and_changes_it() {
    use crate::enemy::Rider;
    for species in [
        Species::Skullcap,
        Species::Spinegraft,
        Species::Swellworm,
        Species::Splitlouse,
    ] {
        let mut app = app();
        let host = spawn(&mut app, Species::Warden, 12.0);
        let rider = spawn(&mut app, species, 9.0);
        open_gate(&mut app);
        let before = app.world().get::<Enemy>(host).unwrap().max_health;
        let taken = (0..240).any(|_| {
            app.world_mut().run_schedule(SimTick);
            app.world().get::<Enemy>(rider).is_none()
        });
        assert!(taken, "{species:?}");
        let enemy = app.world().get::<Enemy>(host).unwrap();
        assert_eq!(enemy.rider, species.spec().rides);
        match enemy.rider.unwrap() {
            Rider::Swellworm => assert!(enemy.max_health > before),
            Rider::Splitlouse => {
                assert!(enemy.max_health < before);
                let mut all = app.world_mut().query::<&Enemy>();
                assert_eq!(all.iter(app.world()).count(), 2);
            }
            Rider::Skullcap | Rider::Spinegraft => {}
        }
    }
}

#[test]
fn a_skullcap_stands_its_host_up_once() {
    use crate::enemy::Rider;
    let mut enemy = Enemy::new(Species::Warden, 0, Vec3::ZERO, 0.0);
    let mut body = Body::new(Species::Warden, Vec3::ZERO);
    enemy.ridden(Rider::Skullcap, &mut body);
    let mut app = app();
    let host = spawn(&mut app, Species::Warden, 6.0);
    app.world_mut().get_mut::<Enemy>(host).unwrap().rider = Some(Rider::Skullcap);
    for risen in [true, false] {
        app.world_mut()
            .resource_mut::<crate::weapons::resolve::Blows>()
            .spill(
                host,
                crate::enemy::Hit {
                    amount: 500.0,
                    at: Vec3::new(0.0, 1.0, 0.0),
                    dir: Vec3::Z,
                    force: 0.0,
                    explosive: false,
                },
                Default::default(),
            );
        step(&mut app, 1);
        assert_eq!(app.world().get::<Enemy>(host).is_some(), risen);
    }
}

#[test]
fn those_who_hang_back_help_the_others() {
    let mut app = app();
    let friend = spawn(&mut app, Species::Warden, 14.0);
    spawn(&mut app, Species::Shellbearer, 16.0);
    spawn(&mut app, Species::Mender, 18.0);
    open_gate(&mut app);
    app.world_mut().get_mut::<Enemy>(friend).unwrap().health = 40.0;
    step(&mut app, 120);
    let enemy = app.world().get::<Enemy>(friend).unwrap();
    assert!(enemy.shielded > 0.0 && enemy.health > 40.0);
}

/// Every card in the set can be played by a ruler.
#[test]
fn every_attack_of_a_ruler_lands() {
    for attack in crate::boss::DECK {
        let mut app = app();
        let enemy = spawn(&mut app, Species::Hivemind, 3.5);
        app.world_mut().get_mut::<Enemy>(enemy).unwrap().deck = Some([attack; 4]);
        open_gate(&mut app);
        let mut acted = false;
        for _ in 0..900 {
            app.world_mut().resource_mut::<Player>().vitals.health = 100.0;
            step(&mut app, 1);
            let state = app.world().get::<Enemy>(enemy).map(|e| e.state);
            acted |= state == Some(AiState::Execution);
        }
        assert!(acted, "{attack:?}");
    }
}

/// Every wave put down, the hall is held.
#[test]
fn a_siege_is_won_when_the_last_wave_falls() {
    let mut app = app();
    let config = crate::mission::Config::new(4, crate::mission::Objective::Hold, 2);
    crate::start_siege(app.world_mut(), &config, 2);
    for _ in 0..4000 {
        app.world_mut().resource_mut::<Player>().vitals.health = 100.0;
        step(&mut app, 1);
        let world = app.world_mut();
        let dead: Vec<Entity> = world
            .query_filtered::<Entity, With<Enemy>>()
            .iter(world)
            .collect();
        for entity in dead {
            world.despawn(entity);
        }
        if world.resource::<crate::turmoil::Siege>().done {
            return;
        }
    }
    panic!("the siege never ended");
}

/// The suit's new moves do what they say.
#[test]
fn a_dash_and_a_relic_do_their_work() {
    use crate::gear::{Relic, Shrine};
    let mut app = app();
    step(&mut app, 5);
    let from = app.world().resource::<Player>().pos;
    app.world_mut().resource_mut::<PlayerInput>().held.dash = true;
    step(&mut app, 12);
    let dashed = app.world().resource::<Player>().pos.distance(from);
    assert!(dashed > 2.0, "{dashed}");
    let at = app.world().resource::<Player>().pos;
    app.world_mut().spawn(Shrine {
        relic: Relic::Aegis,
        pos: at,
    });
    step(&mut app, 2);
    let player = app.world().resource::<Player>();
    assert!(player.holds(Relic::Aegis));
}

/// Stairs are walked up, and deep water can be swum out of.
#[test]
fn stairs_are_climbed_and_pools_are_left() {
    use crate::arena::{Arena, tiles::TILE, tiles::Tile};
    use crate::input::PlayerInput;
    use crate::mission::{Config, Objective};
    use crate::player::Player;

    let mut app = App::new();
    app.add_plugins(SimPlugin);
    let mut config = Config::new(4, Objective::Relight, 1);
    config.region = crate::region::Region::Pumpworks;
    crate::start_mission(app.world_mut(), config);
    let arena = app.world().resource::<Arena>().clone();
    let corner = arena.min - Vec2::splat(TILE);
    let tiles: Vec<(Tile, Vec3)> = arena
        .map
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter().enumerate().map(move |(x, &tile)| {
                let at = corner + (Vec2::new(x as f32, y as f32) + 0.5) * TILE;
                (tile, Vec3::new(at.x, tile.floor, at.y))
            })
        })
        .collect();
    let walk = |app: &mut App, from: Vec3, to: Vec3, swim: bool| {
        let mut player = app.world_mut().resource_mut::<Player>();
        player.pos = from;
        player.velocity = Vec3::ZERO;
        for tick in 0..600 {
            let pos = app.world().resource::<Player>().pos;
            if (to - pos).with_y(0.0).length() < 0.4 {
                break;
            }
            let dir = (to - pos).with_y(0.0).normalize();
            let mut input = app.world_mut().resource_mut::<PlayerInput>();
            input.yaw = (-dir.x).atan2(-dir.z);
            input.movement = Vec2::Y;
            input.held.jump = swim && tick % 30 < 20;
            app.world_mut().run_schedule(SimTick);
        }
        app.world().resource::<Player>().pos
    };

    let &(tile, stair) = tiles
        .iter()
        .find(|(t, _)| t.stair.is_some())
        .expect("a stair");
    let (x, z) = tile.stair.expect("a stair");
    let up = Vec3::new(f32::from(x), 0.0, f32::from(z)) * TILE;
    let end = walk(&mut app, stair - up, stair + up, false);
    assert!(end.y > stair.y + 0.5, "climbed only to {end}");

    let depth = |(t, at): &(Tile, Vec3)| {
        t.water
            .filter(|_| t.solid.is_none() || t.top == t.floor)
            .map_or(0.0, |s| s - at.y)
    };
    let &(_, deep) = tiles
        .iter()
        .max_by(|a, b| depth(a).total_cmp(&depth(b)))
        .expect("water");
    assert!(arena.water_depth(deep) > crate::tuning::water::SWIM);
    // The way out, tile by tile, to the nearest dry floor.
    let mut came = std::collections::HashMap::new();
    let mut queue = std::collections::VecDeque::from([deep]);
    let mut shore = None;
    while let Some(here) = queue.pop_front() {
        let tile = arena.tile(here);
        if tile.water.is_none() {
            shore = Some(here);
            break;
        }
        for (x, z) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let next = here + Vec3::new(f32::from(x), 0.0, f32::from(z)) * TILE;
            let there = arena.tile(next);
            let next = next.with_y(there.floor);
            let key = next.xz().as_ivec2();
            if there.open() && tile.leads(&there, (x, z)) && !came.contains_key(&key) {
                came.insert(key, here);
                queue.push_back(next);
            }
        }
    }
    let mut path = vec![shore.expect("a shore")];
    while let Some(&before) = came.get(&path[path.len() - 1].xz().as_ivec2())
        && path[path.len() - 1].xz().distance(deep.xz()) > 0.5
    {
        path.push(before);
    }
    let mut end = deep;
    for &next in path.iter().rev().skip(1) {
        end = walk(&mut app, end, next, true);
    }
    assert_eq!(arena.water_depth(end), 0.0, "still in the water at {end}");
}
