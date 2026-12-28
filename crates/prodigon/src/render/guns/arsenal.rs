//! The models of the later weapon types. Each is read by one bold shape.

use prodigon_sim::weapons::{Frame, Melee};

use super::{
    Rig, bar, blank, collar,
    frames::{done, glow, receiver},
    part, tile,
};
use crate::render::model::Model;

/// A straight barrel from the receiver forward.
fn tube(model: &mut Model, tile: u8, x: f32, y: f32, reach: f32, radius: f32) {
    let rings = [
        (-0.05, radius, radius),
        (-reach, radius * 0.92, radius * 0.92),
    ];
    bar(model, tile, 6, x, y, &rings);
}

pub(super) fn twinspit() -> Rig {
    let mut body = receiver(tile::IRON, 0.07, 0.18);
    for x in [-0.06, 0.06] {
        tube(&mut body, tile::STEEL, x, 0.03, 0.34, 0.022);
        collar(&mut body, tile::BRASS, x, 0.03, -0.34, 0.03, 0.02);
    }
    let mut slide = blank();
    part(
        &mut slide,
        tile::BRASS,
        [0.0, 0.07, -0.05],
        [0.14, 0.02, 0.09],
    );
    done(Frame::Twinspit, body, slide, [0.06, 0.03, -0.36], -0.06)
}

pub(super) fn flare() -> Rig {
    let mut body = receiver(tile::BRASS, 0.05, 0.14);
    tube(&mut body, tile::RUST, 0.0, 0.03, 0.24, 0.05);
    collar(&mut body, tile::HAZARD, 0.0, 0.03, -0.24, 0.062, 0.035);
    let mut hammer = blank();
    part(
        &mut hammer,
        tile::IRON,
        [0.0, 0.08, 0.07],
        [0.02, 0.05, 0.02],
    );
    done(Frame::Flare, body, hammer, [0.0, 0.03, -0.28], -0.02)
}

pub(super) fn coachlock() -> Rig {
    let mut body = receiver(tile::IRON, 0.08, 0.3);
    tube(&mut body, tile::RUST, 0.0, 0.03, 0.56, 0.055);
    for z in [-0.2, -0.38, -0.55] {
        collar(&mut body, tile::BRASS, 0.0, 0.03, z, 0.07, 0.025);
    }
    let mut lock = blank();
    part(
        &mut lock,
        tile::STEEL,
        [0.075, 0.06, -0.02],
        [0.03, 0.07, 0.05],
    );
    done(Frame::Coachlock, body, lock, [0.0, 0.03, -0.59], -0.22)
}

pub(super) fn punch() -> Rig {
    let mut body = receiver(tile::STEEL, 0.055, 0.2);
    for y in [0.065, -0.005] {
        part(&mut body, tile::IRON, [0.0, y, -0.24], [0.06, 0.022, 0.2]);
    }
    collar(&mut body, tile::BRASS, 0.0, 0.03, -0.33, 0.028, 0.04);
    let mut spool = blank();
    collar(&mut spool, tile::HAZARD, 0.09, 0.02, -0.06, 0.05, 0.03);
    done(Frame::Punch, body, spool, [0.0, 0.03, -0.37], -0.08)
}

pub(super) fn thresher() -> Rig {
    let mut body = receiver(tile::IRON, 0.085, 0.24);
    let mut rotor = blank();
    for i in 0..6 {
        let (sin, cos) = (i as f32 * std::f32::consts::TAU / 6.0).sin_cos();
        tube(
            &mut rotor,
            tile::STEEL,
            cos * 0.05,
            0.01 + sin * 0.05,
            0.48,
            0.016,
        );
    }
    for z in [-0.2, -0.45] {
        collar(&mut body, tile::RUST, 0.0, 0.01, z, 0.078, 0.02);
    }
    part(
        &mut body,
        tile::HAZARD,
        [0.0, -0.1, -0.04],
        [0.12, 0.09, 0.14],
    );
    done(Frame::Thresher, body, rotor, [0.0, 0.03, -0.51], -0.18)
}

pub(super) fn drill() -> Rig {
    let mut body = receiver(tile::RUST, 0.08, 0.2);
    collar(&mut body, tile::BRASS, 0.0, 0.02, -0.14, 0.085, 0.09);
    let mut bit = blank();
    let rings = [
        (-0.18, 0.07, 0.07),
        (-0.34, 0.045, 0.045),
        (-0.5, 0.004, 0.004),
    ];
    bar(&mut bit, tile::STEEL, 5, 0.0, 0.02, &rings);
    done(Frame::Drill, body, bit, [0.0, 0.02, -0.5], -0.14)
}

pub(super) fn doorknocker() -> Rig {
    let mut body = receiver(tile::IRON, 0.1, 0.2);
    for x in [-0.055, 0.055] {
        tube(&mut body, tile::RUST, x, 0.025, 0.3, 0.055);
        collar(&mut body, tile::IRON, x, 0.025, -0.3, 0.064, 0.03);
    }
    let mut ring = blank();
    collar(&mut ring, tile::BRASS, 0.0, 0.11, -0.12, 0.04, 0.015);
    done(Frame::Doorknocker, body, ring, [0.0, 0.025, -0.34], -0.16)
}

pub(super) fn fan() -> Rig {
    let mut body = receiver(tile::STEEL, 0.06, 0.2);
    part(
        &mut body,
        tile::RUST,
        [0.0, 0.02, -0.22],
        [0.18, 0.05, 0.09],
    );
    part(
        &mut body,
        tile::IRON,
        [0.0, 0.02, -0.3],
        [0.32, 0.045, 0.06],
    );
    part(
        &mut body,
        tile::FLASH,
        [0.0, 0.02, -0.332],
        [0.3, 0.012, 0.006],
    );
    let mut pump = blank();
    part(
        &mut pump,
        tile::BRASS,
        [0.0, -0.045, -0.2],
        [0.09, 0.04, 0.11],
    );
    done(Frame::Fan, body, pump, [0.0, 0.02, -0.36], -0.2)
}

pub(super) fn bellows() -> Rig {
    let mut body = receiver(tile::STEEL, 0.065, 0.18);
    tube(&mut body, tile::IRON, 0.0, 0.02, 0.3, 0.035);
    collar(&mut body, tile::ARC, 0.0, 0.02, -0.31, 0.065, 0.035);
    let mut lung = blank();
    for z in [-0.02, 0.04, 0.1] {
        collar(&mut lung, tile::GLOVE, 0.0, 0.1, z, 0.06, 0.035);
    }
    done(Frame::Bellows, body, lung, [0.0, 0.02, -0.34], -0.18)
}

pub(super) fn hopper() -> Rig {
    let mut body = receiver(tile::RUST, 0.08, 0.2);
    tube(&mut body, tile::IRON, 0.0, 0.0, 0.34, 0.05);
    part(
        &mut body,
        tile::RUST,
        [0.0, 0.12, -0.08],
        [0.15, 0.09, 0.14],
    );
    let mut teeth = blank();
    for x in [-0.045, 0.0, 0.045] {
        part(&mut teeth, tile::BRASS, [x, 0.18, -0.08], [0.02, 0.04, 0.1]);
    }
    done(Frame::Hopper, body, teeth, [0.0, 0.0, -0.37], -0.18)
}

pub(super) fn longnail() -> Rig {
    let mut body = receiver(tile::IRON, 0.055, 0.3);
    for x in [-0.035, 0.035] {
        part(&mut body, tile::STEEL, [x, 0.02, -0.36], [0.018, 0.04, 0.5]);
    }
    for z in [-0.2, -0.34, -0.48] {
        collar(&mut body, tile::BRASS, 0.0, 0.02, z, 0.06, 0.02);
    }
    let mut nail = blank();
    glow(
        &mut nail,
        tile::ARC,
        [0.0, 0.02, -0.1],
        [0.0, 0.02, -0.56],
        0.01,
    );
    done(Frame::Longnail, body, nail, [0.0, 0.02, -0.63], -0.22)
}

pub(super) fn arbalest() -> Rig {
    let mut body = receiver(tile::RUST, 0.05, 0.3);
    part(
        &mut body,
        tile::IRON,
        [0.0, 0.02, -0.34],
        [0.46, 0.028, 0.035],
    );
    for x in [-0.22, 0.22] {
        part(
            &mut body,
            tile::STEEL,
            [x, 0.02, -0.29],
            [0.025, 0.03, 0.08],
        );
    }
    // The rail that carries the bow out from the receiver.
    part(
        &mut body,
        tile::RUST,
        [0.0, 0.03, -0.22],
        [0.022, 0.06, 0.28],
    );
    let mut bolt = blank();
    part(
        &mut bolt,
        tile::STEEL,
        [0.0, 0.07, -0.22],
        [0.018, 0.018, 0.34],
    );
    done(Frame::Arbalest, body, bolt, [0.0, 0.07, -0.42], -0.2)
}

pub(super) fn prism() -> Rig {
    let mut body = receiver(tile::BRASS, 0.055, 0.2);
    for x in [-0.045, 0.045] {
        part(&mut body, tile::IRON, [x, 0.03, -0.22], [0.016, 0.03, 0.18]);
    }
    let mut crystal = blank();
    part(
        &mut crystal,
        tile::ARC,
        [0.0, 0.035, -0.3],
        [0.055, 0.08, 0.055],
    );
    done(Frame::Prism, body, crystal, [0.0, 0.035, -0.36], -0.08)
}

pub(super) fn stovepipe() -> Rig {
    let mut body = receiver(tile::IRON, 0.05, 0.2);
    let rings = [
        (0.14, 0.05, 0.05),
        (-0.46, 0.05, 0.05),
        (-0.52, 0.064, 0.064),
    ];
    bar(&mut body, tile::RUST, 8, 0.0, 0.065, &rings);
    collar(&mut body, tile::HAZARD, 0.0, 0.065, -0.2, 0.057, 0.06);
    let mut flap = blank();
    part(
        &mut flap,
        tile::BRASS,
        [0.075, 0.1, -0.05],
        [0.02, 0.07, 0.05],
    );
    done(Frame::Stovepipe, body, flap, [0.0, 0.065, -0.56], -0.2)
}

pub(super) fn anvil() -> Rig {
    let mut body = receiver(tile::STEEL, 0.07, 0.2);
    part(&mut body, tile::IRON, [0.0, 0.09, -0.2], [0.16, 0.06, 0.16]);
    part(&mut body, tile::IRON, [0.0, 0.14, -0.2], [0.24, 0.05, 0.18]);
    part(
        &mut body,
        tile::RUST,
        [0.0, 0.14, -0.32],
        [0.08, 0.04, 0.09],
    );
    // The neck that holds the head to the receiver.
    part(&mut body, tile::IRON, [0.0, 0.03, -0.1], [0.05, 0.07, 0.16]);
    let mut lever = blank();
    part(
        &mut lever,
        tile::SULFUR,
        [-0.09, 0.06, 0.0],
        [0.02, 0.1, 0.02],
    );
    // Its axle, into the side of the receiver.
    part(
        &mut lever,
        tile::IRON,
        [-0.055, 0.02, 0.0],
        [0.064, 0.016, 0.016],
    );
    done(Frame::Anvil, body, lever, [0.0, 0.02, -0.34], -0.16)
}

/// A melee weapon, held upright in a fist.
pub fn melee(kind: Melee) -> Model {
    let mut model = blank();
    part(
        &mut model,
        tile::GLOVE,
        [0.0, -0.06, 0.0],
        [0.08, 0.09, 0.09],
    );
    part(
        &mut model,
        tile::RUST,
        [0.0, 0.1, 0.0],
        [0.028, 0.34, 0.028],
    );
    match kind {
        Melee::Fists => {}
        Melee::Hammer => {
            part(&mut model, tile::IRON, [0.0, 0.31, 0.0], [0.26, 0.13, 0.13]);
            part(
                &mut model,
                tile::BRASS,
                [0.0, 0.31, 0.0],
                [0.05, 0.14, 0.14],
            );
        }
        Melee::Cleaver => {
            part(
                &mut model,
                tile::STEEL,
                [0.07, 0.3, 0.0],
                [0.17, 0.26, 0.02],
            );
            part(
                &mut model,
                tile::IRON,
                [-0.02, 0.3, 0.0],
                [0.03, 0.27, 0.035],
            );
        }
        Melee::Pike => {
            part(
                &mut model,
                tile::STEEL,
                [0.0, 0.42, 0.0],
                [0.022, 0.32, 0.022],
            );
            part(&mut model, tile::ARC, [0.0, 0.6, 0.0], [0.07, 0.06, 0.07]);
        }
        Melee::Hook => {
            part(
                &mut model,
                tile::STEEL,
                [0.0, 0.32, 0.0],
                [0.03, 0.12, 0.03],
            );
            part(
                &mut model,
                tile::STEEL,
                [0.06, 0.37, 0.0],
                [0.13, 0.03, 0.03],
            );
            part(
                &mut model,
                tile::STEEL,
                [0.11, 0.32, 0.0],
                [0.03, 0.09, 0.03],
            );
        }
    }
    model
}
