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
        // Charged guns are let go now and then.
        input.held.fire = !gun.frame.charges() || tick % 90 < 75;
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
        Frame::Ram | Frame::Drill => 2.4,
        Frame::Fan | Frame::Doorknocker => 5.0,
        Frame::Furnace | Frame::Bellows => 4.0,
        Frame::Choir | Frame::Crucible => 6.0,
        _ => 8.0,
    }
}

#[test]
fn every_type_hurts_with_either_trigger() {
    for &frame in Frame::ALL {
        for secondary in [false, true] {
            // These need something set up first, or a trigger let go.
            let set_up = matches!(
                frame,
                Frame::Flare | Frame::Punch | Frame::Bellows | Frame::Thresher | Frame::Hopper
            );
            if frame == Frame::Limpet && !secondary || frame.charges() || secondary && set_up {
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
        let quality = [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic][i % 4];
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
            let gun = Gun::roll(&mut rng, frame, Rarity::Epic, 3);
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

#[test]
fn grade_buys_options_more_than_power() {
    let plain = |rarity| Gun {
        rarity,
        ..Gun::plain(Frame::Riveter)
    };
    let ratio = plain(Rarity::Mythical).damage() / plain(Rarity::Trash).damage();
    assert!(ratio <= 1.4, "{ratio}");
    let mut rng = fastrand::Rng::with_seed(3);
    for i in 0..3000 {
        let rarity = Rarity::ALL[i % Rarity::ALL.len()];
        let gun = Gun::roll(&mut rng, Frame::ALL[i % Frame::ALL.len()], rarity, 1);
        assert!(gun.fitted() <= gun.rarity.capacity(), "{gun:?}");
    }
}

#[test]
fn guns_saved_with_the_old_grades_still_load() {
    let old = r#"{"frame":"Riveter","barrel":"Long","action":null,"core":null,"twist":null,"quality":"Forged","mark":2,"named":null,"tag":7}"#;
    let gun: Gun = serde_json::from_str(old).unwrap();
    assert_eq!(gun.rarity, Rarity::Rare);
    assert_eq!(gun.sight, None);
}

#[test]
fn a_lens_and_a_stock_change_how_it_fires() {
    let plain = Gun::plain(Frame::Riveter);
    let mut fitted = plain;
    fitted.set(Slot::Sight, Some(Piece::Sight(Sight::Scope)));
    fitted.set(Slot::Stock, Some(Piece::Stock(Stock::Folding)));
    assert!(fitted.spread() < plain.spread());
    assert!(fitted.range() > plain.range());
    assert!(fitted.kick_scale() > plain.kick_scale());
}

/// Any two types differ in at least two ways a player would notice.
#[test]
fn no_two_types_are_the_same_gun() {
    let print = |frame: Frame| {
        let spec = frame.spec();
        [
            spec.delivery as u32,
            spec.pellets,
            (spec.cooldown * 100.0) as u32,
            (spec.damage * 10.0) as u32,
            spec.range as u32,
            (spec.spread * 1000.0) as u32,
        ]
    };
    for (i, &a) in Frame::ALL.iter().enumerate() {
        for &b in &Frame::ALL[i + 1..] {
            let differ = print(a)
                .iter()
                .zip(print(b))
                .filter(|(x, y)| **x != *y)
                .count();
            assert!(differ >= 2, "{a:?} {b:?}");
            assert_ne!(a.spec().job, b.spec().job);
        }
    }
}

/// Every grenade does something to a monster or the thrower.
#[test]
fn every_grenade_goes_off() {
    for &kind in Nade::ALL {
        let (mut app, dummy) = range(Gun::plain(Frame::Stub), 5.0);
        app.world_mut().resource_mut::<Player>().arsenal.nade = Some(kind);
        app.world_mut().resource_mut::<Player>().vitals.health = 50.0;
        let start = app.world().resource::<Player>().pos;
        let mut effect = false;
        for tick in 0..200 {
            app.world_mut().resource_mut::<PlayerInput>().held.grenade = tick == 1;
            app.world_mut().run_schedule(SimTick);
            let foe = app.world().get::<Enemy>(dummy).unwrap();
            let player = app.world().resource::<Player>();
            effect |= foe.health < foe.max_health
                || foe.slow > 0.0
                || foe.flinch > 0.0
                || foe.grudge.is_some()
                || player.pos.distance(start) > 1.0;
        }
        // These two need more than one monster, or a shot to stop.
        let needs_company = matches!(kind, Nade::Madness | Nade::Ward | Nade::Parasite);
        assert!(effect || needs_company, "{kind:?}");
    }
}

#[test]
fn a_third_blow_finishes() {
    for &blade in Melee::ALL {
        let (mut app, dummy) = range(Gun::plain(Frame::Stub), 2.0);
        app.world_mut().resource_mut::<Player>().arsenal.blade = blade;
        let mut taken = Vec::new();
        for _ in 0..3 {
            let before = app.world().get::<Enemy>(dummy).unwrap().health;
            for tick in 0..60 {
                let start = app.world().resource::<Player>().pos + Vec3::NEG_Z * 2.0;
                app.world_mut().get_mut::<Body>(dummy).unwrap().pos = start;
                app.world_mut().resource_mut::<PlayerInput>().held.melee = tick == 1;
                app.world_mut().run_schedule(SimTick);
            }
            taken.push(before - app.world().get::<Enemy>(dummy).unwrap().health);
        }
        assert!(taken[2] > taken[0] && taken[0] > 0.0, "{blade:?} {taken:?}");
    }
}

/// Sixty named guns, each sound, each with a name of its own.
#[test]
fn every_unique_is_legal_and_twenty_are_mythical() {
    let mut names = std::collections::HashSet::new();
    let mut mythical = 0;
    for index in 0..crate::weapons::UNIQUES {
        let gun = Gun::named(index, 2);
        assert!(gun.is_legal(), "{}", gun.name());
        assert!(gun.powers().count() >= 1);
        assert!(names.insert(gun.name()), "{}", gun.name());
        mythical += usize::from(gun.powers().count() == 2);
    }
    assert_eq!(mythical, 20);
}

/// Kills fill the Crucible; its own do not.
#[test]
fn kills_charge_the_crucible() {
    for (frame, filled) in [(Frame::Stub, 1), (Frame::Crucible, 0)] {
        let (mut app, dummy) = range(Gun::plain(frame), 6.0);
        app.world_mut().resource_mut::<Player>().arsenal.crucible = 0;
        if frame == Frame::Crucible {
            app.world_mut().resource_mut::<Player>().arsenal.crucible = CRUCIBLE_CHARGE;
        }
        app.world_mut().get_mut::<Enemy>(dummy).unwrap().health = 1.0;
        for _ in 0..120 {
            app.world_mut().resource_mut::<PlayerInput>().held.fire = true;
            app.world_mut().run_schedule(SimTick);
        }
        assert!(app.world().get::<Enemy>(dummy).is_none(), "{frame:?}");
        assert_eq!(app.world().resource::<Player>().arsenal.crucible, filled);
    }
}

/// Patience pays for misses only.
#[test]
fn patience_gives_nothing_without_a_miss() {
    let plain = Gun::plain(Frame::Stub);
    let patient = Gun {
        twist: Some(Twist::Patience),
        ..plain
    };
    assert_eq!(dealt(patient, 8.0, 2, false), dealt(plain, 8.0, 2, false));
}

/// A flame that is renewed faster than it bites still bites.
#[test]
fn a_renewed_burn_keeps_ticking() {
    let (mut app, dummy) = range(Gun::plain(Frame::Stub), 8.0);
    app.world_mut().get_mut::<Enemy>(dummy).unwrap().burn_damage = 5.0;
    for _ in 0..61 {
        app.world_mut().get_mut::<Enemy>(dummy).unwrap().burn = 3.0;
        app.world_mut().run_schedule(SimTick);
    }
    assert!(app.world().get::<Enemy>(dummy).unwrap().health < 1.0e6);
}
