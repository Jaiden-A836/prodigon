//! A simple bot that plays whole sectors, to catch stalls and balance faults.

use bevy::prelude::*;

use crate::{
    SimPlugin, SimTick, Stats,
    arena::Arena,
    director::Director,
    enemy::{Body, Enemy},
    events::SimEvent,
    input::{Buttons, PlayerInput},
    nav::NavField,
    player::Player,
    start_run,
    tuning::TICK_HZ,
};

/// What one run of the bot got through.
#[derive(Debug, Default)]
pub struct Report {
    /// Highest sector reached.
    pub sector: u32,
    pub seconds: f32,
    pub kills: u32,
    pub died: bool,
    /// Longest stretch without a kill while enemies were about, in seconds.
    pub longest_lull: f32,
    pub hurt: u32,
}

/// Whether a straight line between two points is free of level geometry.
fn visible(arena: &Arena, from: Vec3, to: Vec3) -> bool {
    let steps = (from.distance(to) / 0.25).ceil() as u32;
    (1..steps).all(|i| {
        let at = from.lerp(to, i as f32 / steps as f32);
        !arena
            .blocks
            .iter()
            .any(|b| at.cmpge(b.min).all() && at.cmple(b.max).all())
    })
}

/// Aims at the nearest visible enemy, keeps its distance and uses everything.
fn think(app: &mut App, routes: &mut NavField, tick: u32) {
    let world = app.world_mut();
    let targets: Vec<(Vec3, f32)> = world
        .query::<(&Enemy, &Body)>()
        .iter(world)
        .filter(|(e, _)| !e.dead)
        .map(|(e, b)| (b.center(), e.health))
        .collect();
    let player = world.resource::<Player>();
    let (eye, pos) = (player.eye(), player.pos);
    let arena = world.resource::<Arena>();
    let cleared = world.resource::<Director>().cleared;
    let nearest = targets
        .iter()
        .map(|&(at, _)| (at, at.distance(eye), visible(arena, eye, at)))
        .min_by(|a, b| (!a.2, a.1).partial_cmp(&(!b.2, b.1)).expect("finite"));
    let terminal = arena.terminal;

    let mut held = Buttons::default();
    let (mut yaw, mut pitch, mut walk) = (0.0, 0.0, Vec2::ZERO);
    let toward = |from: Vec3, to: Vec3| {
        let d = to - from;
        ((-d.x).atan2(-d.z), d.y.atan2(Vec2::new(d.x, d.z).length()))
    };
    let goal = match nearest {
        Some((at, distance, true)) => {
            (yaw, pitch) = toward(eye, at);
            held.fire = true;
            held.melee = distance < 2.2;
            held.grenade = distance > 7.0 && tick.is_multiple_of(240);
            held.weapon = [
                (distance > 9.0 && distance <= 16.0) || distance < 2.2,
                (2.2..=9.0).contains(&distance),
                distance > 16.0,
            ];
            // Back away when crowded, circle otherwise.
            let strafe = if (tick / 90).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            walk = if distance < 6.0 {
                Vec2::new(strafe, -0.7)
            } else {
                Vec2::new(strafe, 0.3)
            };
            None
        }
        Some((at, ..)) => Some(at),
        None if cleared => Some(terminal),
        None => None,
    };
    if let Some(goal) = goal {
        routes.update(goal);
        let dir = routes
            .direction(pos)
            .unwrap_or_else(|| (goal - pos).with_y(0.0).normalize_or_zero());
        yaw = (-dir.x).atan2(-dir.z);
        walk = Vec2::Y;
        held.sprint = true;
        held.interact = cleared && tick % 20 < 10;
        // Hop when pressed against a ledge.
        held.jump = tick % 50 < 2;
    }
    let mut input = world.resource_mut::<PlayerInput>();
    input.movement = walk.normalize_or_zero();
    input.yaw = yaw;
    input.pitch = pitch;
    input.held = held;
}

/// Plays from the first sector until death, the goal or the time limit.
pub fn run(seed: u64, goal: u32, minutes: f32, immortal: bool) -> Report {
    let mut app = App::new();
    app.add_plugins(SimPlugin);
    start_run(app.world_mut(), seed);
    let mut routes = NavField::new(app.world().resource::<Arena>());
    let mut sector = 1;
    let mut report = Report::default();
    let mut lull = 0u32;
    let mut kills = 0;
    let mut cursor = app.world().resource::<Messages<SimEvent>>().get_cursor();
    for tick in 0..(minutes * 60.0 * TICK_HZ as f32) as u32 {
        think(&mut app, &mut routes, tick);
        app.world_mut().run_schedule(SimTick);
        report.hurt += cursor
            .read(app.world().resource::<Messages<SimEvent>>())
            .filter(|e| matches!(e, SimEvent::HealthHit))
            .count() as u32;
        app.world_mut()
            .resource_mut::<Messages<SimEvent>>()
            .update();
        if immortal {
            app.world_mut().resource_mut::<Player>().vitals.health = 100.0;
        }
        let director = app.world().resource::<Director>();
        if director.sector != sector {
            sector = director.sector;
            routes = NavField::new(app.world().resource::<Arena>());
        }
        let cleared = director.cleared;
        let now = app.world().resource::<Stats>().kills;
        lull = if now > kills || cleared { 0 } else { lull + 1 };
        kills = now;
        report.longest_lull = report.longest_lull.max(lull as f32 / TICK_HZ as f32);
        report.seconds = tick as f32 / TICK_HZ as f32;
        report.sector = sector;
        report.kills = now;
        report.died = !app.world().resource::<Player>().alive();
        if report.died || sector >= goal {
            break;
        }
    }
    report
}

/// Every arena can be fought through and left, with no enemy out of reach.
#[test]
fn a_bot_can_clear_every_arena() {
    for seed in [1, 2, 3] {
        let report = run(seed, 5, 15.0, true);
        println!("seed {seed}: {report:?}");
        assert!(report.sector >= 5, "stalled: {report:?}");
        assert!(
            report.longest_lull < 45.0,
            "enemies out of reach: {report:?}"
        );
    }
}

/// Reports how long a mortal bot lasts, to judge the pacing.
#[test]
#[ignore = "a balance report, not a check"]
fn pacing_report() {
    for seed in 1..=8 {
        println!("seed {seed}: {:?}", run(seed, 12, 12.0, false));
    }
}
