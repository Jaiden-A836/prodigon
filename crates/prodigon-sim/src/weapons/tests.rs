use super::*;
use crate::{
    SimPlugin, SimTick,
    director::DirectorSignal,
    enemy::{Body, Enemy, Species},
    input::PlayerInput,
    player::Player,
};

/// A still target that cannot die, straight ahead of the player.
fn range(gun: Gun, distance: f32) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins(SimPlugin);
    let world = app.world_mut();
    for gate in 0..3 {
        world.write_message(DirectorSignal::SetGate { gate, open: false });
    }
    let mut player = world.resource_mut::<Player>();
    player.arsenal = Arsenal::new([Some(gun), None, None, None]);
    player.arsenal.crucible = CRUCIBLE_CHARGE;
    let pos = player.pos + Vec3::new(0.0, 0.0, -distance);
    let mut dummy = Enemy::new(Species::Hulk, 0, pos, 0.0);
    dummy.health = 1.0e6;
    dummy.max_health = 1.0e6;
    let body = Body::new(Species::Hulk, pos);
    let entity = world.spawn((dummy, body)).id();
    // Aim at the middle of it.
    let drop = world.resource::<Player>().eye().y - 1.2;
    world.resource_mut::<PlayerInput>().pitch = (-drop / distance).atan();
    (app, entity)
}

/// Damage taken over some seconds of holding fire and tapping the secondary.
fn dealt(gun: Gun, distance: f32, seconds: u32, secondary: bool) -> f32 {
    let (mut app, dummy) = range(gun, distance);
    let pitch = app.world().resource::<PlayerInput>().pitch;
    for tick in 0..seconds * 60 {
        let mut input = app.world_mut().resource_mut::<PlayerInput>();
        input.pitch = pitch;
        input.held.fire = true;
        input.held.secondary = secondary && tick % 90 < 30;
        // Hold the dummy where it stands.
        let start = app.world().resource::<Player>().pos + Vec3::new(0.0, 0.0, -distance);
        let mut body = app.world_mut().get_mut::<Body>(dummy).unwrap();
        body.pos = start;
        body.velocity = Vec3::ZERO;
        app.world_mut().resource_mut::<Player>().vitals.health = 100.0;
        app.world_mut().run_schedule(SimTick);
    }
    1.0e6 - app.world().get::<Enemy>(dummy).unwrap().health
}

fn distance(frame: Frame) -> f32 {
    match frame {
        Frame::Ram => 2.4,
        Frame::Furnace => 4.0,
        Frame::Choir | Frame::Crucible => 6.0,
        _ => 8.0,
    }
}

#[test]
fn every_type_hurts_with_either_trigger() {
    for &frame in Frame::ALL {
        for secondary in [false, true] {
            // A charge does nothing until it is set off.
            if frame == Frame::Limpet && !secondary {
                continue;
            }
            let total = dealt(Gun::plain(frame), distance(frame), 4, secondary);
            assert!(total > 0.0, "{frame:?} secondary {secondary}");
        }
    }
}

#[test]
fn rolled_guns_are_legal_and_stay_in_one_band() {
    let mut rng = fastrand::Rng::with_seed(5);
    let mut worst: (f32, f32) = (1.0, 1.0);
    for i in 0..2000 {
        let frame = Frame::ALL[i % Frame::ALL.len()];
        let quality = [
            Quality::Plain,
            Quality::Worked,
            Quality::Forged,
            Quality::Cursed,
        ][i % 4];
        let gun = Gun::roll(&mut rng, frame, quality, 1);
        assert!(gun.is_legal(), "{gun:?}");
        let ratio = gun.sustained() / Gun::plain(frame).sustained();
        worst = (worst.0.min(ratio), worst.1.max(ratio));
    }
    assert!(worst.0 > 0.55 && worst.1 < 1.9, "sustained band {worst:?}");
    for (index, named) in NAMED.iter().enumerate() {
        assert!(Gun::named(index, 3).is_legal(), "{}", named.name);
    }
}

#[test]
fn every_rolled_part_fires() {
    let mut rng = fastrand::Rng::with_seed(11);
    for &frame in Frame::ALL {
        for _ in 0..6 {
            let gun = Gun::roll(&mut rng, frame, Quality::Cursed, 3);
            assert!(dealt(gun, distance(frame), 3, true) > 0.0, "{gun:?}");
        }
    }
}

#[test]
fn a_gun_survives_being_saved() {
    let gun = Gun::named(2, 4);
    let text = serde_json::to_string(&gun).unwrap();
    assert_eq!(serde_json::from_str::<Gun>(&text).unwrap(), gun);
}
