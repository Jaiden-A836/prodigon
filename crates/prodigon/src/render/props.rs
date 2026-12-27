//! The shapes of the things standing about a room.

use bevy::prelude::*;
use prodigon_sim::{props::PropKind, tuning::barrel};

use crate::render::{
    model::{BONES, Bone, Model},
    monsters::tile,
};

/// Every kind, in the order of the enum.
pub const KINDS: [PropKind; 15] = [
    PropKind::Barrel,
    PropKind::Crates,
    PropKind::GasBottle,
    PropKind::SteamPipe,
    PropKind::Coolant,
    PropKind::FuseBox,
    PropKind::Crucible,
    PropKind::Rack,
    PropKind::Crusher,
    PropKind::JumpPlate,
    PropKind::Turret,
    PropKind::Locker,
    PropKind::Cache,
    PropKind::Corpses,
    PropKind::Spikes,
];

/// A round stack through `(height, radius)`.
fn drum(model: &mut Model, tile: u8, at: [f32; 2], rings: &[(f32, f32)]) {
    let rings: Vec<_> = rings
        .iter()
        .map(|&(y, r)| (Bone::Hips, Vec3::new(at[0], y, at[1]), Vec2::splat(r)))
        .collect();
    model.tube(tile, 8, &rings);
}

/// A small lit cylinder.
fn glow(model: &mut Model, at: Vec3, height: f32, radius: f32) {
    let rings = [
        (Bone::Hips, at, Vec2::splat(radius)),
        (Bone::Hips, at + Vec3::Y * height, Vec2::splat(radius * 0.8)),
    ];
    model.glow_tube(tile::EMBER, 6, &rings);
}

fn block(model: &mut Model, tile: u8, centre: [f32; 3], size: [f32; 3]) {
    model.block(tile, Bone::Hips, centre.into(), size.into());
}

/// The hooped barrel with a lit cap.
fn barrel_shape(m: &mut Model) {
    let r = barrel::RADIUS;
    let height = barrel::HEIGHT;
    let body = [(0.0, r * 0.86), (0.6, r), (height, r * 0.86)];
    drum(m, tile::TRIM, [0.0, 0.0], &body);
    for y in [0.1, 0.6, 1.1] {
        let width = if y == 0.6 { r + 0.04 } else { r };
        let hoop = [(y - 0.05, width), (y + 0.05, width)];
        drum(m, tile::PLATE, [0.0, 0.0], &hoop);
    }
    glow(m, Vec3::Y * (height - 0.01), 0.04, 0.16);
}

/// The model of one kind, standing on the floor at the origin.
pub fn model(kind: PropKind) -> Model {
    let mut m = Model::new([Vec3::ZERO; BONES]);
    let mid = [0.0, 0.0];
    match kind {
        PropKind::Barrel => barrel_shape(&mut m),
        PropKind::Spikes => {
            block(&mut m, tile::PLATE, [0.0, 0.04, 0.0], [2.1, 0.08, 2.1]);
            for i in 0..25u8 {
                let x = f32::from(i % 5) * 0.42 - 0.84;
                let z = f32::from(i / 5) * 0.42 - 0.84;
                let foot = Vec3::new(x, 0.06, z);
                let tip = foot + Vec3::Y * 0.42;
                m.spike(tile::CLAW, Bone::Hips, foot, tip, 0.08);
            }
        }
        PropKind::Crates => {
            block(&mut m, tile::HIDE, [0.0, 0.4, 0.0], [1.1, 0.8, 1.1]);
            block(&mut m, tile::TRIM, [0.1, 1.05, -0.05], [0.7, 0.5, 0.7]);
            for y in [0.1, 0.7] {
                block(&mut m, tile::PLATE, [0.0, y, 0.0], [1.16, 0.08, 1.16]);
            }
        }
        PropKind::GasBottle => {
            let body = [(0.0, 0.22), (1.1, 0.22), (1.3, 0.08)];
            drum(&mut m, tile::PLATE, mid, &body);
            drum(&mut m, tile::TRIM, mid, &[(1.3, 0.07), (1.45, 0.07)]);
            drum(&mut m, tile::EMBER, mid, &[(0.8, 0.235), (0.92, 0.235)]);
        }
        PropKind::SteamPipe => {
            drum(&mut m, tile::PLATE, mid, &[(0.0, 0.18), (2.2, 0.18)]);
            for y in [0.2, 1.2, 2.0] {
                drum(&mut m, tile::TRIM, mid, &[(y, 0.27), (y + 0.12, 0.27)]);
            }
            glow(&mut m, Vec3::new(0.0, 0.85, 0.17), 0.13, 0.08);
        }
        PropKind::Coolant => {
            let tank = [(0.2, 0.4), (0.4, 0.58), (1.4, 0.58), (1.6, 0.35)];
            drum(&mut m, tile::BONE, mid, &tank);
            drum(&mut m, tile::PLATE, mid, &[(0.85, 0.61), (0.95, 0.61)]);
            for x in [-0.4, 0.4] {
                block(&mut m, tile::TRIM, [x, 0.12, 0.0], [0.14, 0.24, 0.8]);
            }
        }
        PropKind::FuseBox => {
            block(&mut m, tile::TRIM, [0.0, 0.35, 0.0], [0.16, 0.7, 0.16]);
            block(&mut m, tile::PLATE, [0.0, 1.1, 0.0], [0.7, 0.8, 0.35]);
            for x in [-0.18, 0.0, 0.18] {
                glow(&mut m, Vec3::new(x, 1.2, 0.2), 0.12, 0.05);
            }
        }
        PropKind::Crucible => {
            // The chain it hangs by, then the pot.
            block(&mut m, tile::PLATE, [0.0, 4.9, 0.0], [0.09, 3.6, 0.09]);
            let pot = [(2.1, 0.35), (2.5, 0.65), (3.1, 0.72)];
            drum(&mut m, tile::TRIM, mid, &pot);
            drum(&mut m, tile::PLATE, mid, &[(3.0, 0.76), (3.15, 0.76)]);
            glow(&mut m, Vec3::Y * 3.1, 0.12, 0.6);
        }
        PropKind::Rack => {
            block(&mut m, tile::PLATE, [0.0, 4.6, 0.0], [0.07, 3.2, 0.07]);
            block(&mut m, tile::TRIM, [0.0, 3.0, 0.0], [1.2, 0.14, 0.3]);
            for x in [-0.4, 0.05, 0.45] {
                let side = [(1.8, 0.05), (2.2, 0.17), (2.9, 0.1)];
                drum(&mut m, tile::MEAT, [x, 0.0], &side);
            }
        }
        PropKind::Crusher => {
            // The head; it is moved up and down from here.
            block(&mut m, tile::PLATE, [0.0, 0.35, 0.0], [2.6, 0.7, 2.6]);
            block(&mut m, tile::TRIM, [0.0, 2.6, 0.0], [0.6, 3.8, 0.6]);
            for x in [-1.0, 1.0] {
                for z in [-1.0, 1.0] {
                    let (root, tip) = (Vec3::new(x, 0.0, z), Vec3::new(x, -0.3, z));
                    m.spike(tile::BONE, Bone::Hips, root, tip, 0.14);
                }
            }
        }
        PropKind::JumpPlate => {
            drum(&mut m, tile::PLATE, mid, &[(0.0, 0.95), (0.1, 0.85)]);
            glow(&mut m, Vec3::Y * 0.09, 0.04, 0.5);
        }
        PropKind::Turret => {
            let post = [(0.0, 0.45), (0.3, 0.25), (1.0, 0.2)];
            drum(&mut m, tile::TRIM, mid, &post);
            block(&mut m, tile::PLATE, [0.0, 1.25, 0.0], [0.6, 0.45, 0.6]);
            for x in [-0.16, 0.16] {
                block(&mut m, tile::PLATE, [x, 1.25, -0.55], [0.11, 0.11, 0.6]);
            }
            glow(&mut m, Vec3::new(0.0, 1.3, -0.31), 0.1, 0.06);
        }
        PropKind::Locker => {
            block(&mut m, tile::PLATE, [0.0, 1.0, 0.0], [1.0, 2.0, 0.6]);
            block(&mut m, tile::TRIM, [0.0, 1.0, -0.32], [0.06, 1.8, 0.04]);
            glow(&mut m, Vec3::new(0.2, 1.1, -0.33), 0.1, 0.05);
        }
        PropKind::Cache => {
            // A patched panel that does not quite sit right.
            block(&mut m, tile::HIDE, [0.0, 0.9, 0.0], [1.2, 1.8, 0.25]);
            block(&mut m, tile::TRIM, [-0.15, 1.2, 0.0], [0.7, 0.1, 0.3]);
            block(&mut m, tile::TRIM, [0.2, 0.6, 0.0], [0.6, 0.08, 0.3]);
        }
        PropKind::Corpses => {
            for (x, z, r) in [
                (-0.3, 0.1, 0.34),
                (0.35, -0.2, 0.3),
                (0.1, 0.35, 0.26),
                (0.0, -0.1, 0.36),
            ] {
                let heap = [(0.0, r), (r * 0.7, r * 0.8), (r, r * 0.2)];
                drum(&mut m, tile::MEAT, [x, z], &heap);
            }
            for (x, z) in [(-0.4, -0.3), (0.45, 0.25), (0.0, 0.1)] {
                let tip = Vec3::new(x * 1.6, 0.55, z * 1.3);
                m.spike(tile::BONE, Bone::Hips, Vec3::new(x, 0.1, z), tip, 0.05);
            }
        }
    }
    m
}
