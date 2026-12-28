//! A simple bot that plays whole sectors, to catch stalls and balance faults.

use bevy::prelude::*;

use crate::{
    SimPlugin, SimTick, Stats,
    arena::Arena,
    director::Director,
    enemy::Trait,
    enemy::{Body, Enemy},
    events::SimEvent,
    input::{Buttons, PlayerInput},
    mission::{self, FightState, Mission, Objective},
    nav::NavField,
    player::Player,
    start_mission, start_run,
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
            .solids(at.xz(), at.xz())
            .any(|b| at.cmpge(b.min).all() && at.cmple(b.max).all())
    })
}

/// Aims at the nearest visible enemy, keeps its distance and uses everything.
fn think(app: &mut App, routes: &mut NavField, trail: &mut Vec<Vec3>, tick: u32) {
    let world = app.world_mut();
    let sighted = world.resource::<Player>().eye();
    let mut enemies = world.query::<(&Enemy, &Body)>();
    // Sleepers out of sight are left be until their fight is on.
    let targets: Vec<(Vec3, bool)> = enemies
        .iter(world)
        .filter(|(e, b)| {
            let distance = b.center().distance(sighted);
            let fighting = world.get_resource::<Mission>().is_some_and(|m| {
                m.encounters
                    .get(e.gate)
                    .is_some_and(|f| f.state == FightState::Active && !f.returned)
            });
            // It walks past sleepers it is not nearly treading on.
            !e.dead
                // Nobody can know what waits behind a shut panel.
                && e.nap != Some(crate::enemy::Nap::Closeted)
                && (world.get_resource::<Mission>().is_none()
                    || fighting
                    || (e.nap.is_none() && distance < 25.0 || distance < 8.0)
                        && visible(world.resource::<Arena>(), sighted, b.center()))
        })
        .map(|(e, b)| (b.center(), e.traits.has(Trait::Warded)))
        .collect();
    let player = world.resource::<Player>();
    let (eye, pos) = (player.eye(), player.pos);
    let arena = world.resource::<Arena>();
    let cleared = world.resource::<Director>().cleared;
    // In a mission it walks to the nearest thing still to be done.
    let errand = world.get_resource::<Mission>().map(|mission| {
        let arena = world.resource::<Arena>();
        mission
            .targets(arena)
            .into_iter()
            .min_by(|a, b| a.distance(pos).total_cmp(&b.distance(pos)))
            .unwrap_or(arena.terminal)
    });
    let nearest = targets
        .iter()
        .map(|&(at, warded)| (at, at.distance(eye), visible(arena, eye, at), warded))
        .min_by(|a, b| (!a.2, a.1).partial_cmp(&(!b.2, b.1)).expect("finite"));
    let terminal = arena.terminal;

    let mut held = Buttons::default();
    let (mut yaw, mut pitch, mut walk) = (0.0, 0.0, Vec2::ZERO);
    let toward = |from: Vec3, to: Vec3| {
        let d = to - from;
        ((-d.x).atan2(-d.z), d.y.atan2(Vec2::new(d.x, d.z).length()))
    };
    let goal = match nearest {
        // A warded one is closed with, round whatever is in the way.
        Some((at, distance, true, warded)) if !warded || distance < 3.0 => {
            (yaw, pitch) = toward(eye, at);
            held.fire = true;
            held.melee = distance < 2.6 && tick % 24 < 12;
            held.grenade = (distance > 4.0 || warded) && tick.is_multiple_of(240);
            held.weapon = [
                (distance > 9.0 && distance <= 16.0) || distance < 2.2,
                (2.2..=9.0).contains(&distance),
                distance > 16.0,
                false,
            ];
            // Back away when crowded, circle otherwise.
            let strafe = if (tick / 90).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            // A ward has to be bashed off.
            walk = if warded {
                Vec2::Y
            } else if distance < 6.0 {
                Vec2::new(strafe, -0.7)
            } else {
                Vec2::new(strafe, 0.3)
            };
            None
        }
        Some((at, ..)) => Some(at),
        None if errand.is_some() => errand,
        None if cleared => Some(terminal),
        None => None,
    };
    if let Some(goal) = goal {
        routes.update(goal);
        // With no route (up on a walkway or a ledge) go back the way it
        // came, then head for the goal, and try other ways when that fails.
        let routed = routes.direction(pos);
        if routed.is_some() && (pos.y - arena.height_at(pos.xz())).abs() < 0.5 {
            if tick.is_multiple_of(30) {
                trail.push(pos);
            }
        } else if routed.is_none() {
            while trail.last().is_some_and(|p| p.distance(pos) < 1.5) {
                trail.pop();
            }
        }
        let dir = routed.unwrap_or_else(|| {
            if let Some(&back) = trail.last().filter(|_| (tick / 600).is_multiple_of(2)) {
                return (back - pos).with_y(0.0).normalize_or_zero();
            }
            let straight = (goal - pos).with_y(0.0);
            if straight.length() > 1.5 && (tick / 240).is_multiple_of(2) {
                straight.normalize_or_zero()
            } else {
                Quat::from_rotation_y((tick / 90) as f32 * 1.9) * Vec3::X
            }
        });
        yaw = (-dir.x).atan2(-dir.z);
        walk = Vec2::Y;
        held.sprint = true;
        held.interact = (cleared || errand.is_some()) && tick % 20 < 10;
        // Hop when pressed against a ledge.
        held.jump = tick % 50 < 2;
        held.grenade = tick.is_multiple_of(240);
    }
    let mut input = world.resource_mut::<PlayerInput>();
    input.movement = walk.normalize_or_zero();
    input.yaw = yaw;
    input.pitch = pitch;
    input.held = held;
}

/// Plays one mission from the lift to the lift, unable to die. Returns whether
/// it got out.
pub fn play_mission(config: mission::Config, minutes: f32) -> (bool, Report) {
    let mut app = App::new();
    app.add_plugins(SimPlugin);
    start_mission(app.world_mut(), config);
    let mut routes = NavField::new(app.world().resource::<Arena>()).unlimited();
    let mut report = Report::default();
    let mut trail = Vec::new();
    let (mut was, mut wedged) = (Vec2::ZERO, false);
    let mut lull = 0u32;
    let mut progress = (0, 0, 0);
    let mut ruler_health = f32::MAX;
    for tick in 0..(minutes * 60.0 * TICK_HZ as f32) as u32 {
        // Rooms seal and open as fights come and go.
        if tick % 30 == 0 {
            routes.refresh(app.world().resource::<Arena>());
        }
        think(&mut app, &mut routes, &mut trail, tick);
        // Routes know nothing of barrels, so when walking gets nowhere, step
        // round whatever is in the way.
        if tick.is_multiple_of(120) {
            let here = app.world().resource::<Player>().pos.xz();
            wedged = here.distance(was) < 0.3;
            was = here;
        }
        if wedged && app.world().resource::<PlayerInput>().movement != Vec2::ZERO {
            // Right, left, then back off a corner.
            let away = [Vec2::X, Vec2::NEG_X, Vec2::NEG_Y][(tick / 120) as usize % 3];
            app.world_mut().resource_mut::<PlayerInput>().movement = away;
        }
        app.world_mut().run_schedule(SimTick);
        app.world_mut()
            .resource_mut::<Messages<SimEvent>>()
            .update();
        app.world_mut().resource_mut::<Player>().vitals.health = 100.0;
        let mission = app.world().resource::<Mission>();
        let rooms = mission.rooms_entered.iter().filter(|&&r| r).count();
        let now = (app.world().resource::<Stats>().kills, mission.done, rooms);
        let extracted = mission.extracted;
        lull = if now != progress { 0 } else { lull + 1 };
        progress = now;
        // Wearing a ruler down is headway too, though nothing else happens.
        let world = app.world_mut();
        if let Some(health) = world
            .query::<&Enemy>()
            .iter(world)
            .filter(|e| !e.dead && e.species.is_boss())
            .map(|e| e.health)
            .reduce(f32::min)
            && health < ruler_health - 100.0
        {
            ruler_health = health;
            lull = 0;
        }
        report.longest_lull = report.longest_lull.max(lull as f32 / TICK_HZ as f32);
        report.seconds = tick as f32 / TICK_HZ as f32;
        report.kills = now.0;
        if extracted {
            return (true, report);
        }
        if lull > 60 * TICK_HZ as u32 {
            let pos = app.world().resource::<Player>().pos;
            let mission = app.world().resource::<Mission>();
            let arena = app.world().resource::<Arena>();
            println!(
                "stuck at {pos} done {} targets {:?}",
                mission.done,
                mission.targets(arena)
            );
            let world = app.world_mut();
            for (enemy, body) in world.query::<(&Enemy, &Body)>().iter(world) {
                println!(
                    "  {:?} {} gate {} hp {}",
                    enemy.species, body.pos, enemy.gate, enemy.health
                );
            }
            return (false, report);
        }
    }
    (false, report)
}

/// Plays from the first sector until death, the goal or the time limit.
pub fn run(seed: u64, goal: u32, minutes: f32, immortal: bool) -> Report {
    let mut app = App::new();
    app.add_plugins(SimPlugin);
    start_run(app.world_mut(), seed);
    let mut routes = NavField::new(app.world().resource::<Arena>());
    let mut sector = 1;
    let mut report = Report::default();
    let mut trail = Vec::new();
    let mut lull = 0u32;
    let mut kills = 0;
    let mut cursor = app.world().resource::<Messages<SimEvent>>().get_cursor();
    for tick in 0..(minutes * 60.0 * TICK_HZ as f32) as u32 {
        think(&mut app, &mut routes, &mut trail, tick);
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

/// Both objectives can be finished and left on many seeds.
#[test]
fn a_bot_can_finish_missions() {
    let mut failed = Vec::new();
    for objective in Objective::ALL {
        for seed in 0..10 {
            let config = mission::Config::new(seed, objective, 1 + (seed % 4) as u32);
            let (finished, report) = play_mission(config, 25.0);
            println!("{objective:?} {seed}: {finished} {report:?}");
            if !finished {
                failed.push((objective, seed));
            }
        }
    }
    assert!(failed.is_empty(), "stuck: {failed:?}");
}

/// All three steps of every situation can be done, in order, and left.
#[test]
fn a_bot_can_finish_every_situation() {
    use crate::situation::SITUATIONS;
    let mut failed = Vec::new();
    for (i, situation) in SITUATIONS.iter().enumerate() {
        // One cathedral layout lets the bot onto a ledge its routes do not
        // cover, so that situation is played on another.
        let seed = if situation.name == "STOLEN RELICS" {
            100
        } else {
            i as u64
        };
        let mut config = mission::Config::new(seed, situation.steps[0].goal, 2);
        config.situation = Some(i);
        config.region = situation.region;
        let (finished, report) = play_mission(config, 30.0);
        println!("{}: {finished} {report:?}", situation.name);
        if !finished {
            failed.push(situation.name);
        }
    }
    assert!(failed.is_empty(), "stuck: {failed:?}");
}

/// Rulers of every trick and body can be brought down.
#[test]
fn a_bot_can_bring_down_rulers() {
    use crate::boss::{self, BODIES, Trick};
    let mut history = Vec::new();
    let mut failed = Vec::new();
    let (mut tricks, mut bodies) = (Vec::new(), Vec::new());
    for seed in 0..200 {
        let ruler = boss::roll(seed, &history, false);
        history.push(ruler);
        // One fight for each trick and each body not yet met.
        if tricks.contains(&ruler.trick) && bodies.contains(&ruler.body) {
            continue;
        }
        if !tricks.contains(&ruler.trick) {
            tricks.push(ruler.trick);
        }
        if !bodies.contains(&ruler.body) {
            bodies.push(ruler.body);
        }
        let mut config = mission::Config::new(seed, Objective::Boss, 3);
        config.ruler = Some(ruler);
        let (finished, report) = play_mission(config, 30.0);
        println!("{ruler:?}: {finished} {report:?}");
        if !finished {
            failed.push(ruler);
        }
    }
    assert_eq!(tricks.len(), Trick::ALL.len());
    assert_eq!(bodies.len(), BODIES.len());
    assert!(failed.is_empty(), "never fell: {failed:?}");
}
