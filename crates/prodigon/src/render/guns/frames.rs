//! The models of the other thirteen weapon types, and the pieces that parts and
//! twists add to any of them.

use bevy::prelude::*;
use prodigon_sim::weapons::{Action, Barrel, Core, Frame, Gun, ShotKind, Sight, Stock};

use super::arsenal;
use super::{Rig, bar, blank, collar, grip, left_arm, part, right_arm, tile};
use crate::render::model::{Bone, Model};

/// A lit line along the gun.
pub(super) fn glow(model: &mut Model, tile: u8, from: [f32; 3], to: [f32; 3], radius: f32) {
    model.glow_tube(
        tile,
        5,
        &[
            (Bone::Hips, from.into(), Vec2::splat(radius)),
            (Bone::Hips, to.into(), Vec2::splat(radius)),
        ],
    );
}

/// Grip, hand and a plain receiver, which every type starts from.
pub(super) fn receiver(tile: u8, half: f32, length: f32) -> Model {
    let half = half * 0.62;
    let length = length * 0.8;
    let mut body = blank();
    grip(&mut body);
    right_arm(&mut body);
    // A flat sided block, so that the rear never reads as a second muzzle.
    let long = length * 0.75;
    let mid = 0.09 - long / 2.0;
    part(
        &mut body,
        tile,
        [0.0, -0.005, mid],
        [half * 1.5, half * 1.7, long],
    );
    part(
        &mut body,
        tile::IRON,
        [0.0, half * 0.85, mid],
        [half * 0.5, 0.014, long * 0.9],
    );
    part(
        &mut body,
        tile::BRASS,
        [0.0, -0.005, 0.1],
        [half * 1.1, half * 1.2, 0.016],
    );
    for side in [-0.78, 0.78] {
        part(
            &mut body,
            tile::BRASS,
            [half * side, half * 0.3, mid],
            [0.008, 0.016, long * 0.7],
        );
    }
    body
}

pub(super) fn done(
    frame: Frame,
    mut body: Model,
    mut moving: Model,
    muzzle: [f32; 3],
    support: f32,
) -> Rig {
    // Held a little high, where the camera can read the shape.
    body.lift(0.02);
    moving.lift(0.02);
    let muzzle = [muzzle[0], muzzle[1] + 0.02, muzzle[2]];
    left_arm(&mut body, -0.09, support);
    Rig {
        frame,
        body,
        moving,
        muzzle: muzzle.into(),
    }
}

/// A heavy six shooter.
fn stub() -> Rig {
    let mut body = receiver(tile::IRON, 0.045, 0.2);
    bar(
        &mut body,
        tile::STEEL,
        6,
        0.0,
        0.035,
        &[(-0.08, 0.022, 0.022), (-0.34, 0.02, 0.02)],
    );
    part(
        &mut body,
        tile::IRON,
        [0.0, 0.07, -0.31],
        [0.01, 0.03, 0.03],
    );
    part(
        &mut body,
        tile::RUST,
        [0.0, 0.005, -0.2],
        [0.035, 0.03, 0.14],
    );
    let mut drum = blank();
    collar(&mut drum, tile::STEEL, 0.0, 0.01, -0.02, 0.062, 0.1);
    collar(&mut drum, tile::BRASS, 0.0, 0.01, 0.04, 0.05, 0.02);
    done(Frame::Stub, body, drum, [0.0, 0.035, -0.37], -0.02)
}

/// A rack of long iron nails.
fn spiker() -> Rig {
    let mut body = receiver(tile::RUST, 0.06, 0.28);
    for x in [-0.035, 0.0, 0.035] {
        bar(
            &mut body,
            tile::STEEL,
            4,
            x,
            0.055,
            &[(-0.05, 0.012, 0.012), (-0.46, 0.004, 0.004)],
        );
    }
    part(
        &mut body,
        tile::HAZARD,
        [0.0, -0.09, -0.05],
        [0.07, 0.09, 0.12],
    );
    let mut feed = blank();
    part(
        &mut feed,
        tile::IRON,
        [0.0, 0.055, -0.14],
        [0.12, 0.05, 0.05],
    );
    done(Frame::Spiker, body, feed, [0.0, 0.055, -0.48], -0.2)
}

/// A squat pot with a wide mouth.
fn mortar() -> Rig {
    let mut body = receiver(tile::IRON, 0.07, 0.2);
    bar(
        &mut body,
        tile::RUST,
        8,
        0.0,
        0.02,
        &[
            (-0.06, 0.08, 0.08),
            (-0.3, 0.11, 0.11),
            (-0.36, 0.095, 0.095),
        ],
    );
    collar(&mut body, tile::FLASH, 0.0, 0.02, -0.365, 0.06, 0.012);
    for z in [-0.13, -0.24] {
        collar(&mut body, tile::IRON, 0.0, 0.02, z, 0.112, 0.025);
    }
    let mut lever = blank();
    part(
        &mut lever,
        tile::BRASS,
        [0.09, 0.08, -0.02],
        [0.02, 0.09, 0.02],
    );
    done(Frame::Mortar, body, lever, [0.0, 0.02, -0.4], -0.22)
}

/// A toothed disc in an open fork.
fn ripsaw() -> Rig {
    let mut body = receiver(tile::STEEL, 0.055, 0.18);
    for x in [-0.075, 0.075] {
        part(&mut body, tile::RUST, [x, 0.0, -0.22], [0.022, 0.04, 0.3]);
    }
    part(
        &mut body,
        tile::HAZARD,
        [0.0, -0.06, -0.08],
        [0.15, 0.04, 0.05],
    );
    let mut blade = blank();
    part(
        &mut blade,
        tile::STEEL,
        [0.0, 0.0, -0.32],
        [0.17, 0.012, 0.17],
    );
    for (x, z) in [(0.1, -0.32), (-0.1, -0.32), (0.0, -0.42), (0.0, -0.22)] {
        part(&mut blade, tile::IRON, [x, 0.0, z], [0.035, 0.016, 0.035]);
    }
    collar(&mut blade, tile::BRASS, 0.0, 0.0, -0.32, 0.03, 0.04);
    done(Frame::Ripsaw, body, blade, [0.0, 0.0, -0.45], -0.14)
}

/// A wound coil with a forked emitter.
fn coil() -> Rig {
    let mut body = receiver(tile::IRON, 0.065, 0.24);
    glow(
        &mut body,
        tile::ARC,
        [0.0, 0.0, -0.12],
        [0.0, 0.0, -0.38],
        0.028,
    );
    for z in [-0.17, -0.22, -0.27, -0.32] {
        collar(&mut body, tile::BRASS, 0.0, 0.0, z, 0.062, 0.02);
    }
    for x in [-0.06, 0.06] {
        part(&mut body, tile::STEEL, [x, 0.0, -0.42], [0.025, 0.03, 0.14]);
    }
    let mut spark = blank();
    glow(
        &mut spark,
        tile::ARC,
        [-0.05, 0.0, -0.49],
        [0.05, 0.0, -0.49],
        0.01,
    );
    done(Frame::ArcCoil, body, spark, [0.0, 0.0, -0.52], -0.14)
}

/// A barbed spear on a winch.
fn harpoon() -> Rig {
    let mut body = receiver(tile::WOOD, 0.055, 0.3);
    collar(&mut body, tile::RUST, 0.085, -0.03, -0.05, 0.05, 0.11);
    collar(&mut body, tile::BRASS, 0.085, -0.03, -0.05, 0.02, 0.14);
    // The winch's axle, and the channel the spear rides in.
    part(
        &mut body,
        tile::IRON,
        [0.05, -0.03, -0.05],
        [0.07, 0.02, 0.02],
    );
    part(
        &mut body,
        tile::WOOD,
        [0.0, 0.035, -0.17],
        [0.024, 0.045, 0.3],
    );
    let mut spear = blank();
    bar(
        &mut spear,
        tile::STEEL,
        6,
        0.0,
        0.07,
        &[
            (0.02, 0.014, 0.014),
            (-0.46, 0.014, 0.014),
            (-0.56, 0.002, 0.002),
        ],
    );
    for x in [-0.03, 0.03] {
        part(
            &mut spear,
            tile::STEEL,
            [x, 0.07, -0.45],
            [0.035, 0.008, 0.02],
        );
    }
    done(Frame::Harpoon, body, spear, [0.0, 0.07, -0.57], -0.2)
}

/// A hydraulic piston with a block for a head.
fn ram() -> Rig {
    let mut body = receiver(tile::RUST, 0.08, 0.22);
    for x in [-0.075, 0.075] {
        collar(&mut body, tile::STEEL, x, 0.02, -0.08, 0.022, 0.24);
    }
    let mut head = blank();
    collar(&mut head, tile::STEEL, 0.0, 0.0, -0.24, 0.04, 0.16);
    part(
        &mut head,
        tile::HAZARD,
        [0.0, 0.0, -0.35],
        [0.19, 0.19, 0.08],
    );
    part(&mut head, tile::IRON, [0.0, 0.0, -0.4], [0.17, 0.17, 0.03]);
    done(Frame::Ram, body, head, [0.0, 0.0, -0.44], -0.12)
}

/// A nozzle, a tank and a pilot light.
fn furnace() -> Rig {
    let mut body = receiver(tile::IRON, 0.05, 0.24);
    bar(
        &mut body,
        tile::RUST,
        6,
        0.0,
        0.01,
        &[
            (-0.14, 0.03, 0.03),
            (-0.4, 0.028, 0.028),
            (-0.46, 0.055, 0.055),
        ],
    );
    collar(&mut body, tile::HAZARD, 0.0, -0.11, -0.08, 0.065, 0.22);
    glow(
        &mut body,
        tile::FLASH,
        [0.0, -0.045, -0.44],
        [0.0, -0.045, -0.48],
        0.012,
    );
    let mut valve = blank();
    collar(&mut valve, tile::BRASS, 0.0, 0.08, -0.02, 0.035, 0.015);
    done(Frame::Furnace, body, valve, [0.0, 0.01, -0.5], -0.24)
}

/// A horseshoe magnet around a scrap hopper.
fn lodestone() -> Rig {
    let mut body = receiver(tile::IRON, 0.06, 0.2);
    for x in [-0.1, 0.1] {
        part(&mut body, tile::FLASH, [x, 0.0, -0.3], [0.045, 0.06, 0.2]);
        part(
            &mut body,
            tile::STEEL,
            [x, 0.0, -0.43],
            [0.047, 0.062, 0.07],
        );
    }
    part(
        &mut body,
        tile::FLASH,
        [0.0, 0.0, -0.19],
        [0.24, 0.06, 0.05],
    );
    let mut scrap = blank();
    part(
        &mut scrap,
        tile::RUST,
        [0.0, 0.01, -0.31],
        [0.07, 0.07, 0.07],
    );
    part(
        &mut scrap,
        tile::BRASS,
        [0.025, 0.04, -0.34],
        [0.04, 0.03, 0.04],
    );
    done(Frame::Lodestone, body, scrap, [0.0, 0.0, -0.46], -0.12)
}

/// A dispenser of squat charges.
fn limpet() -> Rig {
    let mut body = receiver(tile::STEEL, 0.065, 0.24);
    bar(
        &mut body,
        tile::IRON,
        8,
        0.0,
        0.0,
        &[(-0.14, 0.07, 0.07), (-0.34, 0.07, 0.07)],
    );
    let mut charges = blank();
    for z in [-0.05, -0.13] {
        collar(&mut charges, tile::HAZARD, 0.0, 0.11, z, 0.038, 0.045);
        glow(
            &mut charges,
            tile::FLASH,
            [0.0, 0.14, z],
            [0.0, 0.165, z],
            0.01,
        );
    }
    done(Frame::Limpet, body, charges, [0.0, 0.0, -0.37], -0.22)
}

/// A bell on a yoke with its hammer.
fn toll() -> Rig {
    let mut body = receiver(tile::WOOD, 0.05, 0.2);
    bar(
        &mut body,
        tile::BRASS,
        8,
        0.0,
        0.01,
        &[
            (-0.08, 0.035, 0.035),
            (-0.14, 0.08, 0.08),
            (-0.28, 0.09, 0.09),
            (-0.36, 0.135, 0.135),
        ],
    );
    collar(&mut body, tile::IRON, 0.0, 0.01, -0.365, 0.1, 0.012);
    let mut hammer = blank();
    part(
        &mut hammer,
        tile::IRON,
        [0.0, 0.14, -0.14],
        [0.03, 0.09, 0.03],
    );
    part(
        &mut hammer,
        tile::STEEL,
        [0.0, 0.19, -0.16],
        [0.06, 0.05, 0.1],
    );
    done(Frame::Toll, body, hammer, [0.0, 0.01, -0.4], -0.1)
}

/// A caged jar of small skulls.
fn choir() -> Rig {
    let mut body = receiver(tile::IRON, 0.05, 0.18);
    for z in [-0.1, -0.34] {
        collar(&mut body, tile::RUST, 0.0, 0.02, z, 0.105, 0.025);
    }
    for (x, y) in [(-0.09, 0.02), (0.09, 0.02), (0.0, 0.11), (0.0, -0.07)] {
        part(&mut body, tile::IRON, [x, y, -0.22], [0.016, 0.016, 0.24]);
    }
    let mut skulls = blank();
    for (x, y, z) in [(-0.025, 0.0, -0.18), (0.03, 0.05, -0.27)] {
        part(&mut skulls, tile::GAUGE, [x, y, z], [0.055, 0.06, 0.05]);
        glow(
            &mut skulls,
            tile::SULFUR,
            [x - 0.012, y, z - 0.028],
            [x + 0.012, y, z - 0.028],
            0.007,
        );
    }
    done(Frame::Choir, body, skulls, [0.0, 0.02, -0.38], -0.12)
}

/// A crucible of white hot metal held in claws.
fn crucible() -> Rig {
    let mut body = receiver(tile::IRON, 0.085, 0.24);
    collar(&mut body, tile::HAZARD, 0.0, 0.0, -0.1, 0.115, 0.08);
    for (x, y) in [(-0.1, 0.06), (0.1, 0.06), (0.0, -0.11)] {
        part(&mut body, tile::RUST, [x, y, -0.3], [0.03, 0.03, 0.28]);
        part(
            &mut body,
            tile::STEEL,
            [x * 0.7, y * 0.7, -0.45],
            [0.028, 0.028, 0.05],
        );
    }
    let mut orb = blank();
    bar(
        &mut orb,
        tile::FLASH,
        8,
        0.0,
        0.0,
        &[
            (-0.22, 0.02, 0.02),
            (-0.3, 0.075, 0.075),
            (-0.38, 0.02, 0.02),
        ],
    );
    glow(
        &mut orb,
        tile::SULFUR,
        [0.0, 0.0, -0.23],
        [0.0, 0.0, -0.39],
        0.03,
    );
    done(Frame::Crucible, body, orb, [0.0, 0.0, -0.5], -0.14)
}

/// The plain model of a type not built in the parent module.
pub(super) fn frame(frame: Frame) -> Rig {
    match frame {
        Frame::Stub => stub(),
        Frame::Spiker => spiker(),
        Frame::Mortar => mortar(),
        Frame::Ripsaw => ripsaw(),
        Frame::ArcCoil => coil(),
        Frame::Harpoon => harpoon(),
        Frame::Ram => ram(),
        Frame::Furnace => furnace(),
        Frame::Lodestone => lodestone(),
        Frame::Limpet => limpet(),
        Frame::Toll => toll(),
        Frame::Choir => choir(),
        Frame::Crucible => crucible(),
        Frame::Twinspit => arsenal::twinspit(),
        Frame::Flare => arsenal::flare(),
        Frame::Coachlock => arsenal::coachlock(),
        Frame::Punch => arsenal::punch(),
        Frame::Thresher => arsenal::thresher(),
        Frame::Drill => arsenal::drill(),
        Frame::Doorknocker => arsenal::doorknocker(),
        Frame::Fan => arsenal::fan(),
        Frame::Bellows => arsenal::bellows(),
        Frame::Hopper => arsenal::hopper(),
        Frame::Longnail => arsenal::longnail(),
        Frame::Arbalest => arsenal::arbalest(),
        Frame::Prism => arsenal::prism(),
        Frame::Stovepipe => arsenal::stovepipe(),
        Frame::Anvil => arsenal::anvil(),
        Frame::Riveter => super::riveter(),
        Frame::Boiler => super::boiler(),
        Frame::Lance => super::lance(),
    }
}

/// Bolts the visible pieces of a gun's parts onto its model.
pub(super) fn fit(rig: &mut Rig, gun: Gun) {
    let muzzle = rig.muzzle;
    let body = &mut rig.body;
    let near = muzzle.z + 0.07;
    let (x, y) = (muzzle.x, muzzle.y);
    match gun.barrel {
        Some(Barrel::Long) => {
            bar(
                body,
                tile::STEEL,
                6,
                x,
                y,
                &[(near, 0.028, 0.028), (near - 0.22, 0.024, 0.024)],
            );
            rig.muzzle.z -= 0.14;
        }
        Some(Barrel::Sawn) => collar(body, tile::RUST, x, y, near, 0.07, 0.03),
        Some(Barrel::Split) => {
            for side in [-0.045, 0.045] {
                bar(
                    body,
                    tile::IRON,
                    6,
                    x + side,
                    y,
                    &[(near + 0.1, 0.02, 0.02), (near - 0.09, 0.02, 0.02)],
                );
            }
        }
        Some(Barrel::Rifled) => {
            for i in 0..3 {
                collar(
                    body,
                    tile::STEEL,
                    x,
                    y,
                    near + 0.045 * i as f32,
                    0.05,
                    0.015,
                );
            }
        }
        Some(Barrel::Vented) => {
            for i in 0..3 {
                part(
                    body,
                    tile::BRASS,
                    [x, y + 0.055, near + 0.055 * i as f32],
                    [0.07, 0.015, 0.025],
                );
            }
        }
        Some(Barrel::Heavy) => collar(body, tile::IRON, x, y, near + 0.04, 0.078, 0.12),
        Some(Barrel::Crooked) => {
            part(
                body,
                tile::RUST,
                [x + 0.03, y + 0.035, near - 0.03],
                [0.03, 0.03, 0.12],
            );
        }
        Some(Barrel::Choked) => collar(body, tile::BRASS, x, y, near - 0.02, 0.042, 0.05),
        None => {}
    }
    match gun.sight {
        Some(Sight::Ring) => {
            part(body, tile::IRON, [0.0, 0.075, -0.04], [0.012, 0.04, 0.012]);
            collar(body, tile::BRASS, 0.0, 0.11, -0.04, 0.028, 0.012);
        }
        Some(Sight::Scope) => {
            part(body, tile::IRON, [0.0, 0.07, -0.02], [0.02, 0.03, 0.08]);
            collar(body, tile::STEEL, 0.0, 0.105, -0.02, 0.027, 0.15);
            collar(body, tile::BRASS, 0.0, 0.105, -0.1, 0.034, 0.025);
        }
        Some(Sight::Lens) => {
            part(body, tile::IRON, [0.0, 0.075, -0.05], [0.012, 0.045, 0.012]);
            part(body, tile::ARC, [0.0, 0.115, -0.05], [0.04, 0.035, 0.008]);
        }
        Some(Sight::Heat) => {
            part(body, tile::RUST, [0.0, 0.08, -0.03], [0.045, 0.045, 0.06]);
            part(
                body,
                tile::SULFUR,
                [0.0, 0.08, 0.002],
                [0.028, 0.028, 0.006],
            );
        }
        None => {}
    }
    match gun.stock {
        Some(Stock::Padded) => part(body, tile::GLOVE, [0.0, -0.02, 0.17], [0.075, 0.11, 0.06]),
        Some(Stock::Braced) => {
            part(body, tile::IRON, [0.0, -0.01, 0.15], [0.035, 0.05, 0.14]);
            part(body, tile::STEEL, [0.0, -0.07, 0.17], [0.035, 0.09, 0.03]);
        }
        Some(Stock::Folding) => {
            for side in [-0.04, 0.04] {
                part(body, tile::STEEL, [side, 0.0, 0.14], [0.01, 0.018, 0.13]);
            }
        }
        Some(Stock::Light) => part(body, tile::RUST, [0.0, 0.0, 0.15], [0.025, 0.035, 0.13]),
        None => {}
    }
    // The action sits on the left of the receiver, in view.
    let at = [-0.09, 0.03, 0.02];
    match gun.action {
        Some(Action::Quick) => part(body, tile::BRASS, at, [0.025, 0.04, 0.11]),
        Some(Action::Weighted) => part(body, tile::IRON, at, [0.06, 0.08, 0.08]),
        Some(Action::Burst) => {
            for i in 0..3 {
                part(
                    body,
                    tile::BRASS,
                    [at[0], at[1], at[2] - 0.035 * i as f32],
                    [0.035, 0.035, 0.022],
                );
            }
        }
        Some(Action::WindUp) => collar(body, tile::BRASS, at[0], at[1], at[2], 0.05, 0.03),
        Some(Action::Hair) => part(body, tile::STEEL, at, [0.012, 0.09, 0.02]),
        Some(Action::Pressure) => collar(body, tile::GAUGE, at[0], at[1], at[2], 0.045, 0.012),
        Some(Action::Alternating) => {
            part(body, tile::HAZARD, at, [0.04, 0.04, 0.09]);
            part(
                body,
                tile::IRON,
                [at[0], at[1] + 0.045, at[2]],
                [0.03, 0.03, 0.03],
            );
        }
        Some(Action::KillFed) => part(body, tile::GAUGE, at, [0.04, 0.07, 0.07]),
        None => {}
    }
    // The core is a lit vial on top, in its own colour.
    if let Some(colour) = gun.core.and_then(core_tile) {
        glow(
            body,
            colour,
            [-0.055, 0.095, 0.08],
            [-0.055, 0.095, -0.07],
            0.022,
        );
        collar(body, tile::IRON, -0.055, 0.095, 0.09, 0.03, 0.02);
    }
    // A twisted gun carries a charm hung under the muzzle.
    if gun.twist.is_some() {
        part(
            body,
            tile::BRASS,
            [-0.07, -0.085, -0.12],
            [0.012, 0.07, 0.012],
        );
        part(
            body,
            tile::GAUGE,
            [-0.07, -0.135, -0.12],
            [0.045, 0.05, 0.04],
        );
    }
}

/// The atlas cell a core glows with.
fn core_tile(core: Core) -> Option<u8> {
    Some(match core {
        Core::Plain => return None,
        Core::Burning => tile::FLASH,
        Core::Shock => tile::SULFUR,
        Core::Bile => tile::BILE,
        Core::Magnetic => tile::VIOLET,
        Core::Cold => tile::ARC,
        Core::Blast => tile::HAZARD,
        Core::Blood => tile::BLOOD,
    })
}

/// The model of something in flight, or of a planted rod.
pub fn projectile(kind: ShotKind) -> Model {
    let mut model = blank();
    match kind {
        ShotKind::Spike => {
            bar(
                &mut model,
                tile::STEEL,
                4,
                0.0,
                0.0,
                &[(0.2, 0.025, 0.025), (-0.3, 0.004, 0.004)],
            );
            collar(&mut model, tile::RUST, 0.0, 0.0, 0.2, 0.05, 0.03);
        }
        ShotKind::Slag => {
            bar(
                &mut model,
                tile::FLASH,
                7,
                0.0,
                0.0,
                &[(0.14, 0.04, 0.04), (0.0, 0.17, 0.15), (-0.14, 0.05, 0.05)],
            );
        }
        ShotKind::Saw => {
            part(&mut model, tile::STEEL, [0.0, 0.0, 0.0], [0.56, 0.03, 0.56]);
            for (x, z) in [(0.34, 0.0), (-0.34, 0.0), (0.0, 0.34), (0.0, -0.34)] {
                part(&mut model, tile::IRON, [x, 0.0, z], [0.12, 0.04, 0.12]);
            }
            collar(&mut model, tile::BRASS, 0.0, 0.0, 0.0, 0.1, 0.09);
        }
        ShotKind::Harpoon => {
            bar(
                &mut model,
                tile::STEEL,
                6,
                0.0,
                0.0,
                &[(0.45, 0.03, 0.03), (-0.3, 0.03, 0.03), (-0.5, 0.004, 0.004)],
            );
            for x in [-0.08, 0.08] {
                part(&mut model, tile::STEEL, [x, 0.0, -0.28], [0.09, 0.02, 0.05]);
            }
        }
        ShotKind::Flare => {
            bar(
                &mut model,
                tile::FLASH,
                6,
                0.0,
                0.0,
                &[(0.08, 0.05, 0.05), (-0.08, 0.06, 0.06)],
            );
        }
        ShotKind::Dart => {
            part(
                &mut model,
                tile::STEEL,
                [0.0, 0.0, 0.0],
                [0.025, 0.025, 0.55],
            );
            part(&mut model, tile::RUST, [0.0, 0.0, 0.24], [0.1, 0.012, 0.09]);
        }
        ShotKind::Rocket => {
            bar(
                &mut model,
                tile::RUST,
                7,
                0.0,
                0.0,
                &[(0.2, 0.07, 0.07), (-0.16, 0.08, 0.08), (-0.3, 0.004, 0.004)],
            );
            part(
                &mut model,
                tile::HAZARD,
                [0.0, 0.0, 0.2],
                [0.24, 0.02, 0.08],
            );
            part(
                &mut model,
                tile::FLASH,
                [0.0, 0.0, 0.26],
                [0.08, 0.08, 0.06],
            );
        }
        ShotKind::Weight => {
            part(&mut model, tile::IRON, [0.0, 0.0, 0.0], [0.5, 0.5, 0.3]);
            part(&mut model, tile::STEEL, [0.0, 0.0, -0.3], [0.8, 0.6, 0.22]);
        }
        ShotKind::Scrap => {
            part(&mut model, tile::RUST, [0.0, 0.0, 0.0], [0.2, 0.15, 0.17]);
            part(
                &mut model,
                tile::STEEL,
                [0.08, 0.08, 0.03],
                [0.1, 0.09, 0.1],
            );
        }
        ShotKind::Limpet => {
            collar(&mut model, tile::HAZARD, 0.0, 0.0, 0.0, 0.14, 0.1);
            glow(
                &mut model,
                tile::FLASH,
                [0.0, 0.0, -0.05],
                [0.0, 0.0, -0.11],
                0.035,
            );
        }
        ShotKind::Skull => {
            part(&mut model, tile::GAUGE, [0.0, 0.0, 0.0], [0.24, 0.22, 0.22]);
            part(
                &mut model,
                tile::GAUGE,
                [0.0, -0.14, -0.03],
                [0.14, 0.07, 0.12],
            );
            for x in [-0.055, 0.055] {
                glow(
                    &mut model,
                    tile::SULFUR,
                    [x, 0.02, -0.1],
                    [x, 0.02, -0.13],
                    0.035,
                );
            }
        }
        ShotKind::Orb => {
            bar(
                &mut model,
                tile::FLASH,
                10,
                0.0,
                0.0,
                &[
                    (0.8, 0.15, 0.15),
                    (0.45, 0.68, 0.68),
                    (0.0, 0.86, 0.86),
                    (-0.45, 0.68, 0.68),
                    (-0.8, 0.15, 0.15),
                ],
            );
            for x in [-0.85, 0.85] {
                part(&mut model, tile::RUST, [x, 0.0, 0.0], [0.12, 0.5, 0.5]);
            }
        }
    }
    model
}

/// A lightning rod driven into the floor.
pub fn rod() -> Model {
    let mut model = blank();
    part(&mut model, tile::IRON, [0.0, 0.7, 0.0], [0.08, 1.4, 0.08]);
    part(&mut model, tile::BRASS, [0.0, 0.06, 0.0], [0.4, 0.12, 0.4]);
    for y in [1.1, 1.25] {
        part(&mut model, tile::BRASS, [0.0, y, 0.0], [0.22, 0.04, 0.22]);
    }
    part(&mut model, tile::ARC, [0.0, 1.46, 0.0], [0.14, 0.14, 0.14]);
    model
}
