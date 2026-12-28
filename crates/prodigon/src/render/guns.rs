//! The held weapons and the arms holding them, with their painted atlas.

use bevy::prelude::*;
use noise::{Fbm, MultiFractal, NoiseFn, Perlin};
use prodigon_sim::weapons::{Frame, Gun};

use super::model::{BONES, Bone, Model};

mod arsenal;
pub use arsenal::melee;
mod frames;

pub use frames::{projectile, rod};

/// Side of the atlas in pixels: four by four cells.
pub const SIZE: u32 = 128;

const CELL: u32 = SIZE / 4;

/// The cells of the atlas.
mod tile {
    pub const IRON: u8 = 0;
    pub const STEEL: u8 = 1;
    pub const RUST: u8 = 2;
    pub const BRASS: u8 = 3;
    pub const GLOVE: u8 = 4;
    pub const SLEEVE: u8 = 5;
    pub const HAZARD: u8 = 6;
    pub const SULFUR: u8 = 7;
    pub const ARC: u8 = 8;
    pub const FLASH: u8 = 9;
    pub const GAUGE: u8 = 10;
    pub const WOOD: u8 = 11;
    pub const BLOOD: u8 = 12;
    pub const BILE: u8 = 13;
    pub const VIOLET: u8 = 14;
    pub const SKIN: u8 = 15;
}

/// One weapon: what stays put, what recoils and where the barrel ends.
pub struct Rig {
    pub frame: Frame,
    pub body: Model,
    pub moving: Model,
    pub muzzle: Vec3,
}

/// An empty model whose parts all sit on one joint.
fn blank() -> Model {
    Model::new([Vec3::ZERO; BONES])
}

/// A tube along the barrel axis through `(z, half width, half height)`.
fn bar(model: &mut Model, tile: u8, sides: usize, x: f32, y: f32, rings: &[(f32, f32, f32)]) {
    let rings: Vec<_> = rings
        .iter()
        .map(|&(z, w, h)| (Bone::Hips, Vec3::new(x, y, z), Vec2::new(w, h)))
        .collect();
    model.tube(tile, sides, &rings);
}

/// A round band of even width.
fn collar(model: &mut Model, tile: u8, x: f32, y: f32, z: f32, radius: f32, length: f32) {
    let half = length / 2.0;
    bar(
        model,
        tile,
        8,
        x,
        y,
        &[(z + half, radius, radius), (z - half, radius, radius)],
    );
}

fn part(model: &mut Model, tile: u8, centre: [f32; 3], size: [f32; 3]) {
    model.block(tile, Bone::Hips, centre.into(), size.into());
}

/// A limb segment through joints with their thickness.
fn limb(model: &mut Model, tile: u8, joints: &[([f32; 3], f32)]) {
    let rings: Vec<_> = joints
        .iter()
        .map(|&(at, r)| (Bone::Hips, Vec3::from(at), Vec2::splat(r)))
        .collect();
    model.tube(tile, 6, &rings);
}

/// The hand on the grip: palm, three curled fingers and a thumb.
fn right_arm(model: &mut Model) {
    limb(
        model,
        tile::GLOVE,
        &[([0.19, -0.42, 0.52], 0.11), ([0.11, -0.3, 0.34], 0.088)],
    );
    limb(
        model,
        tile::SLEEVE,
        &[([0.11, -0.3, 0.34], 0.092), ([0.03, -0.17, 0.16], 0.052)],
    );
    collar(model, tile::GLOVE, 0.028, -0.165, 0.155, 0.064, 0.035);
    part(model, tile::SKIN, [0.012, -0.13, 0.11], [0.11, 0.1, 0.09]);
    for i in 0..3 {
        let y = -0.095 - 0.038 * i as f32;
        part(model, tile::SKIN, [-0.004, y, 0.038], [0.115, 0.033, 0.055]);
    }
    part(
        model,
        tile::SKIN,
        [-0.058, -0.062, 0.085],
        [0.035, 0.038, 0.1],
    );
}

/// The supporting hand, cupped under the weapon at depth `z`.
fn left_arm(model: &mut Model, y: f32, z: f32) {
    limb(
        model,
        tile::GLOVE,
        &[
            ([-0.5, y - 0.36, z + 0.46], 0.11),
            ([-0.29, y - 0.21, z + 0.26], 0.083),
        ],
    );
    limb(
        model,
        tile::SLEEVE,
        &[
            ([-0.29, y - 0.21, z + 0.26], 0.087),
            ([-0.09, y - 0.045, z + 0.04], 0.048),
        ],
    );
    part(
        model,
        tile::SKIN,
        [-0.035, y - 0.02, z],
        [0.13, 0.055, 0.12],
    );
    for i in 0..3 {
        let at = z - 0.042 + 0.042 * i as f32;
        part(
            model,
            tile::SKIN,
            [0.042, y + 0.02, at],
            [0.034, 0.08, 0.034],
        );
    }
}

/// The pistol grip and trigger shared by every weapon.
fn grip(model: &mut Model) {
    limb(
        model,
        tile::WOOD,
        &[([0.0, -0.22, 0.12], 0.034), ([0.0, -0.04, 0.07], 0.04)],
    );
    part(
        model,
        tile::IRON,
        [0.0, -0.085, 0.012],
        [0.018, 0.012, 0.075],
    );
    part(
        model,
        tile::IRON,
        [0.0, -0.064, -0.025],
        [0.018, 0.045, 0.012],
    );
}

/// A pneumatic rivet driver: receiver, air cylinder and a punching barrel.
fn riveter() -> Rig {
    let mut body = blank();
    grip(&mut body);
    right_arm(&mut body);
    bar(
        &mut body,
        tile::STEEL,
        8,
        0.0,
        0.005,
        &[
            (0.2, 0.022, 0.026),
            (0.11, 0.072, 0.075),
            (-0.17, 0.068, 0.072),
            (-0.21, 0.045, 0.048),
        ],
    );
    collar(&mut body, tile::RUST, 0.0, -0.075, -0.13, 0.042, 0.32);
    collar(&mut body, tile::BRASS, 0.0, -0.075, -0.3, 0.048, 0.025);
    collar(&mut body, tile::BRASS, 0.0, -0.075, 0.04, 0.048, 0.025);
    part(
        &mut body,
        tile::HAZARD,
        [0.0, 0.105, -0.01],
        [0.07, 0.07, 0.15],
    );
    part(
        &mut body,
        tile::IRON,
        [0.0, 0.15, -0.01],
        [0.085, 0.02, 0.17],
    );
    part(
        &mut body,
        tile::IRON,
        [0.0, 0.09, 0.16],
        [0.012, 0.04, 0.012],
    );
    body.glow_tube(
        tile::SULFUR,
        4,
        &[
            (
                Bone::Hips,
                Vec3::new(-0.074, 0.02, 0.07),
                Vec2::splat(0.008),
            ),
            (
                Bone::Hips,
                Vec3::new(-0.072, 0.02, -0.12),
                Vec2::splat(0.008),
            ),
        ],
    );
    left_arm(&mut body, -0.11, -0.22);

    let mut moving = blank();
    collar(&mut moving, tile::IRON, 0.0, 0.015, -0.33, 0.034, 0.3);
    for z in [-0.27, -0.33, -0.39] {
        collar(&mut moving, tile::RUST, 0.0, 0.015, z, 0.05, 0.022);
    }
    bar(
        &mut moving,
        tile::BRASS,
        8,
        0.0,
        0.015,
        &[(-0.45, 0.048, 0.048), (-0.52, 0.058, 0.058)],
    );
    Rig {
        frame: Frame::Riveter,
        body,
        moving,
        muzzle: Vec3::new(0.0, 0.015, -0.56),
    }
}

/// A twin barrelled pressure cannon fed by a small brass boiler.
fn boiler() -> Rig {
    let mut body = blank();
    grip(&mut body);
    right_arm(&mut body);
    bar(
        &mut body,
        tile::BRASS,
        8,
        0.0,
        0.01,
        &[
            (0.2, 0.026, 0.026),
            (0.11, 0.088, 0.086),
            (-0.08, 0.088, 0.086),
            (-0.13, 0.072, 0.066),
        ],
    );
    for z in [0.08, -0.05] {
        collar(&mut body, tile::IRON, 0.0, 0.01, z, 0.097, 0.028);
    }
    for x in [-0.052, 0.052] {
        collar(&mut body, tile::IRON, x, 0.025, -0.33, 0.05, 0.42);
        collar(&mut body, tile::BRASS, x, 0.025, -0.53, 0.062, 0.035);
    }
    part(
        &mut body,
        tile::RUST,
        [0.0, 0.025, -0.43],
        [0.22, 0.045, 0.045],
    );
    // A gauge on a short pipe, turned to face the shooter.
    limb(
        &mut body,
        tile::IRON,
        &[([-0.05, 0.06, 0.06], 0.014), ([-0.082, 0.11, 0.08], 0.014)],
    );
    collar(&mut body, tile::BRASS, -0.085, 0.13, 0.08, 0.034, 0.03);
    body.card(
        tile::GAUGE,
        Bone::Hips,
        Vec3::new(-0.085, 0.13, 0.099),
        Vec2::splat(0.054),
        false,
    );

    let mut pump = blank();
    part(
        &mut pump,
        tile::WOOD,
        [0.0, -0.062, -0.3],
        [0.15, 0.07, 0.17],
    );
    for z in [-0.34, -0.3, -0.26] {
        part(
            &mut pump,
            tile::IRON,
            [0.0, -0.062, z],
            [0.158, 0.076, 0.012],
        );
    }
    left_arm(&mut pump, -0.095, -0.3);
    Rig {
        frame: Frame::Boiler,
        body,
        moving: pump,
        muzzle: Vec3::new(0.0, 0.025, -0.58),
    }
}

/// An arc lance: two rails around a charged core ringed with coils.
fn lance() -> Rig {
    let mut body = blank();
    grip(&mut body);
    right_arm(&mut body);
    bar(
        &mut body,
        tile::STEEL,
        6,
        0.0,
        0.005,
        &[
            (0.2, 0.022, 0.028),
            (0.1, 0.072, 0.076),
            (-0.12, 0.068, 0.072),
            (-0.17, 0.04, 0.045),
        ],
    );
    for x in [-0.058, 0.058] {
        part(
            &mut body,
            tile::IRON,
            [x, 0.01, -0.37],
            [0.028, 0.055, 0.48],
        );
        part(
            &mut body,
            tile::BRASS,
            [x, 0.01, -0.63],
            [0.022, 0.03, 0.06],
        );
    }
    body.glow_tube(
        tile::ARC,
        6,
        &[
            (Bone::Hips, Vec3::new(0.0, 0.01, -0.12), Vec2::splat(0.02)),
            (Bone::Hips, Vec3::new(0.0, 0.01, -0.56), Vec2::splat(0.014)),
        ],
    );
    collar(&mut body, tile::IRON, 0.0, 0.108, -0.06, 0.022, 0.18);
    collar(&mut body, tile::BRASS, 0.0, 0.108, 0.03, 0.028, 0.025);
    part(
        &mut body,
        tile::IRON,
        [0.0, 0.078, -0.06],
        [0.02, 0.045, 0.08],
    );
    part(
        &mut body,
        tile::RUST,
        [0.0, -0.085, -0.04],
        [0.09, 0.07, 0.16],
    );
    body.glow_tube(
        tile::ARC,
        4,
        &[
            (
                Bone::Hips,
                Vec3::new(-0.048, -0.085, 0.02),
                Vec2::splat(0.01),
            ),
            (
                Bone::Hips,
                Vec3::new(-0.048, -0.085, -0.1),
                Vec2::splat(0.01),
            ),
        ],
    );
    left_arm(&mut body, -0.11, -0.12);

    let mut coils = blank();
    for z in [-0.22, -0.31, -0.4, -0.49] {
        for y in [-0.03, 0.05] {
            part(&mut coils, tile::BRASS, [0.0, y, z], [0.14, 0.018, 0.03]);
        }
    }
    Rig {
        frame: Frame::Lance,
        body,
        moving: coils,
        muzzle: Vec3::new(0.0, 0.01, -0.68),
    }
}

/// The model of one weapon with its parts fitted.
pub fn model(gun: Gun) -> Rig {
    let mut rig = frames::frame(gun.frame);
    frames::fit(&mut rig, gun);
    rig
}

/// The weapon on its own, for the armory wall and the floor.
pub fn display(gun: Gun) -> Rig {
    let mut rig = model(gun);
    let arms = [tile::GLOVE, tile::SLEEVE, tile::SKIN];
    rig.body.strip(&arms);
    rig.moving.strip(&arms);
    rig
}

/// The star of fire at a muzzle.
pub fn flash() -> Model {
    let mut model = blank();
    model.card(tile::FLASH, Bone::Hips, Vec3::ZERO, Vec2::splat(0.34), true);
    model
}

fn shade(color: [u8; 3], factor: f32) -> [u8; 3] {
    color.map(|c| (f32::from(c) * factor).clamp(0.0, 255.0) as u8)
}

/// One pixel of the atlas; `n` and `m` are two noise fields.
fn texel(cell: u8, x: u32, y: u32, n: f32, m: f32) -> [u8; 4] {
    let speck = ((x * 7 + y * 13) % 11) as f32 / 11.0 * 0.16 - 0.08;
    let base = 1.0 + n * 0.5 + speck;
    let edge = x.min(y).min(CELL - 1 - x).min(CELL - 1 - y);
    let (fx, fy) = (x as f32 - 15.5, y as f32 - 15.5);
    let bevel = match edge {
        0 => 0.5,
        1 => 1.4,
        _ => 1.0,
    };
    let rivet = x % 14 == 4 && y % 14 == 4;
    let metal = |color: [u8; 3]| {
        let mut out = shade(color, base * bevel);
        if rivet {
            out = shade(color, 1.8);
        }
        if (x * 3 + y * 5).is_multiple_of(41) {
            out = shade(color, 1.5);
        }
        if m > 0.3 {
            out = shade([112, 58, 28], base);
        }
        out
    };
    let rgb = match cell {
        tile::IRON => metal([62, 60, 60]),
        tile::STEEL => metal([104, 108, 106]),
        tile::RUST => metal([128, 66, 34]),
        tile::BRASS => metal([156, 116, 48]),
        // Leather, riveted forearm plate and skin, as on the Vanguards.
        tile::GLOVE => {
            let seam = y.is_multiple_of(8) || x.is_multiple_of(16);
            shade([92, 62, 40], base * if seam { 0.55 } else { 1.0 })
        }
        tile::SLEEVE => metal([96, 92, 76]),
        tile::SKIN => shade([188, 138, 104], 0.75 + n * 0.2 + speck * 0.5),
        tile::HAZARD => {
            if ((x + y) / 6).is_multiple_of(2) {
                shade([190, 148, 30], base * bevel)
            } else {
                shade([34, 28, 22], base)
            }
        }
        tile::SULFUR => shade([236, 204, 60], 1.0 + n * 0.3),
        tile::ARC => shade([120, 208, 255], 1.0 + n * 0.6 + speck),
        tile::FLASH => {
            // An eight pointed star, white hot at the heart.
            let r = fx.hypot(fy);
            let spikes = (fy.atan2(fx) * 4.0).cos().abs().powi(6);
            let reach = 6.0 + 9.5 * spikes + n * 5.0;
            if r > reach {
                return [0; 4];
            }
            if r < 4.5 {
                [255, 250, 214]
            } else if r < 9.0 {
                [255, 196, 60]
            } else {
                [232, 112, 24]
            }
        }
        tile::GAUGE => {
            let r = fx.hypot(fy);
            let needle = fx > 0.0 && fy < 0.0 && (fx + fy).abs() < 1.6;
            let ticks = (11.0..14.0).contains(&r) && (fy.atan2(fx) * 5.0).sin().abs() < 0.3;
            if r > 15.0 {
                return [0; 4];
            }
            if r > 14.0 || ticks {
                [40, 32, 24]
            } else if needle {
                [190, 30, 20]
            } else {
                [204, 192, 150]
            }
        }
        tile::WOOD => {
            let grain = 0.8 + 0.3 * ((x as f32 * 0.8 + m * 7.0).sin().abs());
            shade([104, 66, 36], base * grain * bevel)
        }
        tile::BLOOD => shade([214, 30, 22], 1.0 + n * 0.6 + speck),
        tile::BILE => shade([132, 196, 48], 1.0 + n * 0.6 + speck),
        tile::VIOLET => shade([168, 92, 220], 1.0 + n * 0.6 + speck),
        _ => [255, 0, 255],
    };
    [rgb[0], rgb[1], rgb[2], 255]
}

/// The RGBA pixels of the atlas.
pub fn paint() -> Vec<u8> {
    let grain = Fbm::<Perlin>::new(101).set_frequency(0.14).set_octaves(4);
    let blotch = Fbm::<Perlin>::new(131).set_frequency(0.08).set_octaves(3);
    (0..SIZE * SIZE)
        .flat_map(|i| {
            let (x, y) = (i % SIZE, i / SIZE);
            let cell = (y / CELL * 4 + x / CELL) as u8;
            let at = [f64::from(x) + 0.5, f64::from(y) + 0.5];
            texel(
                cell,
                x % CELL,
                y % CELL,
                grain.get(at) as f32,
                blotch.get(at) as f32,
            )
        })
        .collect()
}
