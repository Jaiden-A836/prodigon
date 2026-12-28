//! Monster shapes and the poses they move through: four rigs that every
//! species is built on.

mod species;

use bevy::prelude::*;
use prodigon_sim::enemy::Attack;

pub use species::{body, mark, rig, scale, voice_rate};

use super::model::{BONES, Bone, Model, Pose};
use Bone::*;

/// Skin atlas cells, shared by every monster.
pub mod tile {
    pub const HIDE: u8 = 0;
    pub const BELLY: u8 = 1;
    pub const PLATE: u8 = 2;
    pub const LEATHER: u8 = 3;
    pub const BONE: u8 = 4;
    pub const FACE: u8 = 5;
    pub const EYE: u8 = 6;
    pub const MAW: u8 = 7;
    pub const MEAT: u8 = 8;
    pub const TRIM: u8 = 9;
    pub const CLAW: u8 = 10;
    pub const BACK: u8 = 11;
    pub const EMBER: u8 = 12;
    pub const SORE: u8 = 13;
}

/// Which body a monster has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Hunched flayed beast that pounces.
    Gnasher,
    /// Bloated sac that spits bile.
    Retcher,
    /// Tall armoured trooper with a blade and a gun arm.
    Warden,
    /// Huge pale brute with a furnace in its chest.
    Hulk,
}

impl Kind {
    pub const ALL: [Self; 4] = [Self::Gnasher, Self::Retcher, Self::Warden, Self::Hulk];

    /// Height of the hips when standing.
    fn standing(self) -> f32 {
        match self {
            Self::Gnasher => 0.62,
            Self::Retcher => 0.46,
            Self::Warden => 1.06,
            Self::Hulk => 1.05,
        }
    }

    /// Height of the hips above the floor when lying dead.
    fn lying(self) -> f32 {
        match self {
            Self::Gnasher => 0.16,
            Self::Retcher => 0.3,
            Self::Warden => 0.2,
            Self::Hulk => 0.55,
        }
    }
}

/// What a monster is doing, as far as its body shows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Anim {
    Idle,
    Walk,
    /// Telegraphing an attack; the fraction done.
    Windup(Attack, f32),
    Strike(Attack),
    Recover,
    Pain,
    /// Falling down; the variant picks the direction.
    Death(u8),
}

const fn xyz(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

const fn wide(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// Joint positions in the order of [`Bone`], mirrored from the left side.
#[allow(clippy::too_many_arguments)]
fn joints(
    hips: Vec3,
    chest: Vec3,
    head: Vec3,
    jaw: Vec3,
    arm: Vec3,
    fore: Vec3,
    leg: Vec3,
    shin: Vec3,
) -> [Vec3; BONES] {
    let right = |p: Vec3| xyz(-p.x, p.y, p.z);
    [
        hips,
        chest,
        head,
        jaw,
        arm,
        fore,
        right(arm),
        right(fore),
        leg,
        shin,
        right(leg),
        right(shin),
    ]
}

/// Left and right: the sign of x and the bones on that side.
const SIDES: [(f32, Bone, Bone, Bone, Bone); 2] = [
    (-1.0, ArmL, ForeL, LegL, ShinL),
    (1.0, ArmR, ForeR, LegR, ShinR),
];

/// The hunched biting beast.
fn gnasher() -> Model {
    let mut m = Model::new(joints(
        xyz(0.0, 0.62, 0.24),
        xyz(0.0, 0.7, 0.04),
        xyz(0.0, 0.84, -0.3),
        xyz(0.0, 0.77, -0.38),
        xyz(-0.25, 0.8, -0.18),
        xyz(-0.39, 0.46, -0.08),
        xyz(-0.17, 0.6, 0.24),
        xyz(-0.24, 0.36, 0.04),
    ));
    m.tube(
        tile::HIDE,
        6,
        &[
            (Hips, xyz(0.0, 0.58, 0.36), wide(0.12, 0.11)),
            (Hips, xyz(0.0, 0.66, 0.2), wide(0.15, 0.15)),
            (Chest, xyz(0.0, 0.74, 0.02), wide(0.22, 0.2)),
            (Chest, xyz(0.0, 0.8, -0.17), wide(0.28, 0.21)),
            (Chest, xyz(0.0, 0.82, -0.31), wide(0.15, 0.13)),
        ],
    );
    // Ridge of spines down the back.
    for (i, (z, y)) in [(-0.2, 0.99), (-0.06, 0.96), (0.08, 0.9), (0.22, 0.79)]
        .into_iter()
        .enumerate()
    {
        let bone = if i < 2 { Chest } else { Hips };
        let tall = 0.19 - i as f32 * 0.025;
        m.spike(
            tile::BONE,
            bone,
            xyz(0.0, y - 0.04, z),
            xyz(0.0, y + tall, z + 0.1),
            0.035,
        );
    }
    m.tube(
        tile::BACK,
        4,
        &[
            (Hips, xyz(0.0, 0.62, 0.34), wide(0.06, 0.06)),
            (Hips, xyz(0.0, 0.5, 0.56), wide(0.035, 0.035)),
            (Hips, xyz(0.0, 0.52, 0.78), wide(0.008, 0.008)),
        ],
    );
    // Skull, long snout and a jaw that drops.
    m.tube(
        tile::HIDE,
        6,
        &[
            (Head, xyz(0.0, 0.83, -0.27), wide(0.1, 0.1)),
            (Head, xyz(0.0, 0.86, -0.43), wide(0.17, 0.13)),
            (Head, xyz(0.0, 0.84, -0.55), wide(0.11, 0.08)),
            (Head, xyz(0.0, 0.82, -0.7), wide(0.08, 0.055)),
        ],
    );
    m.tube(
        tile::MAW,
        4,
        &[
            (Jaw, xyz(0.0, 0.74, -0.4), wide(0.11, 0.035)),
            (Jaw, xyz(0.0, 0.71, -0.66), wide(0.065, 0.028)),
        ],
    );
    for side in [-1.0, 1.0] {
        for (i, z) in [-0.68, -0.6, -0.52].into_iter().enumerate() {
            let x = side * (0.05 + i as f32 * 0.018);
            m.spike(
                tile::BONE,
                Head,
                xyz(x, 0.79, z),
                xyz(x, 0.71, z - 0.01),
                0.016,
            );
            m.spike(
                tile::BONE,
                Jaw,
                xyz(x, 0.73, z + 0.03),
                xyz(x, 0.81, z + 0.02),
                0.014,
            );
        }
        m.card(
            tile::EYE,
            Head,
            xyz(side * 0.075, 0.9, -0.555),
            wide(0.06, 0.035),
            true,
        );
        m.spike(
            tile::BONE,
            Head,
            xyz(side * 0.11, 0.93, -0.42),
            xyz(side * 0.24, 1.08, -0.3),
            0.035,
        );
    }
    for (x, arm, fore, leg, shin) in SIDES {
        m.tube(
            tile::HIDE,
            5,
            &[
                (arm, xyz(x * 0.2, 0.84, -0.17), wide(0.1, 0.11)),
                (arm, xyz(x * 0.34, 0.66, -0.12), wide(0.085, 0.085)),
                (fore, xyz(x * 0.39, 0.46, -0.08), wide(0.055, 0.055)),
                (fore, xyz(x * 0.37, 0.25, -0.24), wide(0.08, 0.075)),
                (fore, xyz(x * 0.36, 0.09, -0.36), wide(0.05, 0.05)),
            ],
        );
        m.block(
            tile::BELLY,
            fore,
            xyz(x * 0.36, 0.055, -0.41),
            xyz(0.14, 0.09, 0.15),
        );
        for claw in [-0.05, 0.0, 0.05] {
            m.spike(
                tile::CLAW,
                fore,
                xyz(x * 0.36 + claw, 0.07, -0.47),
                xyz(x * 0.36 + claw * 1.5, 0.005, -0.61),
                0.022,
            );
        }
        m.tube(
            tile::HIDE,
            5,
            &[
                (leg, xyz(x * 0.15, 0.63, 0.25), wide(0.11, 0.13)),
                (leg, xyz(x * 0.22, 0.48, 0.12), wide(0.09, 0.1)),
                (shin, xyz(x * 0.24, 0.36, 0.04), wide(0.055, 0.06)),
                (shin, xyz(x * 0.22, 0.2, 0.28), wide(0.04, 0.045)),
                (shin, xyz(x * 0.22, 0.04, 0.17), wide(0.05, 0.035)),
            ],
        );
        m.block(
            tile::CLAW,
            shin,
            xyz(x * 0.22, 0.035, 0.09),
            xyz(0.1, 0.06, 0.18),
        );
    }
    m
}

/// The bloated beast that spits.
fn retcher() -> Model {
    let mut m = Model::new(joints(
        xyz(0.0, 0.46, 0.06),
        xyz(0.0, 0.62, 0.04),
        xyz(0.0, 0.86, -0.24),
        xyz(0.0, 0.8, -0.34),
        xyz(-0.3, 0.74, -0.14),
        xyz(-0.46, 0.5, -0.14),
        xyz(-0.18, 0.42, 0.08),
        xyz(-0.3, 0.24, -0.08),
    ));
    m.tube(
        tile::BELLY,
        8,
        &[
            (Hips, xyz(0.0, 0.32, 0.06), wide(0.14, 0.14)),
            (Hips, xyz(0.0, 0.46, 0.08), wide(0.32, 0.3)),
            (Chest, xyz(0.0, 0.66, 0.08), wide(0.39, 0.37)),
            (Chest, xyz(0.0, 0.88, 0.07), wide(0.3, 0.3)),
            (Chest, xyz(0.0, 1.02, 0.02), wide(0.11, 0.11)),
        ],
    );
    // Swollen glowing sores over the back.
    for (at, size) in [
        (xyz(-0.2, 0.92, 0.26), 0.13),
        (xyz(0.17, 0.78, 0.4), 0.11),
        (xyz(0.06, 1.02, 0.14), 0.1),
        (xyz(-0.32, 0.64, 0.24), 0.09),
        (xyz(0.33, 0.6, 0.18), 0.08),
    ] {
        let half = Vec2::splat(size / 2.0);
        m.glow_tube(
            tile::SORE,
            5,
            &[
                (Chest, at - xyz(0.0, size / 2.0, 0.0), half * 0.7),
                (Chest, at, half),
                (Chest, at + xyz(0.0, size / 2.0, 0.0), half * 0.4),
            ],
        );
    }
    m.tube(
        tile::HIDE,
        6,
        &[
            (Head, xyz(0.0, 0.84, -0.2), wide(0.12, 0.11)),
            (Head, xyz(0.0, 0.9, -0.37), wide(0.16, 0.12)),
            (Head, xyz(0.0, 0.88, -0.5), wide(0.13, 0.08)),
        ],
    );
    m.tube(
        tile::MAW,
        6,
        &[
            (Jaw, xyz(0.0, 0.77, -0.3), wide(0.1, 0.05)),
            (Jaw, xyz(0.0, 0.74, -0.51), wide(0.13, 0.04)),
        ],
    );
    for side in [-1.0, 1.0] {
        for x in [0.03, 0.085] {
            m.spike(
                tile::BONE,
                Head,
                xyz(side * x, 0.82, -0.5),
                xyz(side * x, 0.76, -0.52),
                0.016,
            );
        }
        m.card(
            tile::EYE,
            Head,
            xyz(side * 0.085, 0.95, -0.49),
            wide(0.05, 0.04),
            true,
        );
        m.card(
            tile::EYE,
            Head,
            xyz(side * 0.12, 0.89, -0.505),
            wide(0.028, 0.028),
            true,
        );
    }
    for (x, arm, fore, leg, shin) in SIDES {
        m.tube(
            tile::HIDE,
            4,
            &[
                (arm, xyz(x * 0.3, 0.76, -0.14), wide(0.055, 0.055)),
                (fore, xyz(x * 0.46, 0.5, -0.14), wide(0.033, 0.033)),
                (fore, xyz(x * 0.42, 0.28, -0.3), wide(0.045, 0.045)),
            ],
        );
        for claw in [-0.04, 0.03] {
            m.spike(
                tile::CLAW,
                fore,
                xyz(x * 0.42 + claw, 0.28, -0.3),
                xyz(x * 0.4 + claw * 2.0, 0.14, -0.4),
                0.022,
            );
        }
        m.tube(
            tile::BACK,
            5,
            &[
                (leg, xyz(x * 0.17, 0.44, 0.08), wide(0.11, 0.11)),
                (shin, xyz(x * 0.31, 0.24, -0.08), wide(0.065, 0.065)),
                (shin, xyz(x * 0.28, 0.04, 0.1), wide(0.05, 0.05)),
            ],
        );
        m.block(
            tile::CLAW,
            shin,
            xyz(x * 0.28, 0.035, 0.01),
            xyz(0.13, 0.065, 0.24),
        );
    }
    m
}

/// The armoured guard with a cannon and a blade.
fn warden() -> Model {
    let mut m = Model::new(joints(
        xyz(0.0, 1.06, 0.02),
        xyz(0.0, 1.22, 0.0),
        xyz(0.0, 1.76, -0.08),
        xyz(0.0, 1.78, -0.1),
        xyz(-0.36, 1.62, 0.0),
        xyz(-0.48, 1.27, 0.03),
        xyz(-0.15, 1.02, 0.02),
        xyz(-0.2, 0.56, -0.04),
    ));
    m.tube(
        tile::LEATHER,
        6,
        &[
            (Hips, xyz(0.0, 0.94, 0.02), wide(0.19, 0.13)),
            (Hips, xyz(0.0, 1.1, 0.02), wide(0.21, 0.15)),
            (Chest, xyz(0.0, 1.24, 0.0), wide(0.16, 0.12)),
        ],
    );
    m.card(
        tile::TRIM,
        Hips,
        xyz(0.0, 0.88, -0.15),
        wide(0.2, 0.34),
        false,
    );
    m.tube(
        tile::PLATE,
        6,
        &[
            (Chest, xyz(0.0, 1.2, 0.0), wide(0.17, 0.13)),
            (Chest, xyz(0.0, 1.45, -0.02), wide(0.31, 0.21)),
            (Chest, xyz(0.0, 1.66, -0.01), wide(0.35, 0.2)),
            (Chest, xyz(0.0, 1.76, 0.0), wide(0.13, 0.11)),
        ],
    );
    m.card(
        tile::TRIM,
        Chest,
        xyz(0.0, 1.55, -0.24),
        wide(0.2, 0.2),
        false,
    );
    // Power pack and its vents.
    m.block(
        tile::TRIM,
        Chest,
        xyz(0.0, 1.52, 0.27),
        xyz(0.36, 0.42, 0.18),
    );
    for side in [-1.0, 1.0] {
        m.tube(
            tile::CLAW,
            5,
            &[
                (Chest, xyz(side * 0.11, 1.68, 0.32), wide(0.045, 0.045)),
                (Chest, xyz(side * 0.14, 1.98, 0.38), wide(0.055, 0.055)),
            ],
        );
    }
    // Helmet with a red slit and a jutting chin guard.
    m.tube(
        tile::PLATE,
        6,
        &[
            (Head, xyz(0.0, 1.74, -0.08), wide(0.1, 0.1)),
            (Head, xyz(0.0, 1.88, -0.11), wide(0.15, 0.15)),
            (Head, xyz(0.0, 2.02, -0.09), wide(0.13, 0.13)),
            (Head, xyz(0.0, 2.08, -0.07), wide(0.05, 0.05)),
        ],
    );
    m.card(
        tile::FACE,
        Head,
        xyz(0.0, 1.88, -0.268),
        wide(0.24, 0.22),
        false,
    );
    m.card(
        tile::EYE,
        Head,
        xyz(0.0, 1.91, -0.272),
        wide(0.18, 0.032),
        true,
    );
    m.spike(
        tile::TRIM,
        Head,
        xyz(0.0, 2.05, -0.1),
        xyz(0.0, 2.24, 0.04),
        0.035,
    );
    for (x, arm, fore, leg, shin) in SIDES {
        m.tube(
            tile::TRIM,
            5,
            &[
                (arm, xyz(x * 0.34, 1.75, 0.0), wide(0.11, 0.14)),
                (arm, xyz(x * 0.46, 1.66, 0.0), wide(0.17, 0.18)),
                (arm, xyz(x * 0.48, 1.52, 0.0), wide(0.11, 0.13)),
            ],
        );
        m.spike(
            tile::BONE,
            arm,
            xyz(x * 0.48, 1.76, 0.0),
            xyz(x * 0.64, 1.95, 0.02),
            0.05,
        );
        m.tube(
            tile::LEATHER,
            5,
            &[
                (arm, xyz(x * 0.42, 1.6, 0.0), wide(0.085, 0.085)),
                (fore, xyz(x * 0.48, 1.27, 0.03), wide(0.07, 0.07)),
            ],
        );
        m.tube(
            tile::LEATHER,
            5,
            &[
                (leg, xyz(x * 0.14, 1.04, 0.02), wide(0.13, 0.13)),
                (leg, xyz(x * 0.19, 0.74, -0.01), wide(0.11, 0.11)),
                (shin, xyz(x * 0.2, 0.56, -0.04), wide(0.085, 0.085)),
            ],
        );
        m.tube(
            tile::PLATE,
            5,
            &[
                (shin, xyz(x * 0.2, 0.58, -0.04), wide(0.1, 0.1)),
                (shin, xyz(x * 0.21, 0.3, 0.02), wide(0.11, 0.11)),
                (shin, xyz(x * 0.21, 0.08, 0.03), wide(0.08, 0.08)),
            ],
        );
        m.spike(
            tile::BONE,
            shin,
            xyz(x * 0.2, 0.58, -0.12),
            xyz(x * 0.2, 0.66, -0.26),
            0.045,
        );
        m.block(
            tile::CLAW,
            shin,
            xyz(x * 0.21, 0.06, -0.05),
            xyz(0.17, 0.12, 0.32),
        );
    }
    // Left hand and its long serrated blade.
    m.tube(
        tile::PLATE,
        5,
        &[
            (ForeL, xyz(-0.48, 1.27, 0.03), wide(0.08, 0.08)),
            (ForeL, xyz(-0.5, 1.02, -0.06), wide(0.095, 0.095)),
            (ForeL, xyz(-0.5, 0.9, -0.1), wide(0.06, 0.06)),
        ],
    );
    m.block(
        tile::CLAW,
        ForeL,
        xyz(-0.5, 0.86, -0.12),
        xyz(0.12, 0.12, 0.12),
    );
    m.block(
        tile::TRIM,
        ForeL,
        xyz(-0.5, 0.86, -0.22),
        xyz(0.06, 0.24, 0.05),
    );
    m.tube(
        tile::BONE,
        4,
        &[
            (ForeL, xyz(-0.5, 0.86, -0.24), wide(0.018, 0.075)),
            (ForeL, xyz(-0.5, 0.72, -0.72), wide(0.016, 0.065)),
            (ForeL, xyz(-0.5, 0.66, -1.0), wide(0.003, 0.004)),
        ],
    );
    // Right forearm replaced by a cannon.
    m.tube(
        tile::PLATE,
        6,
        &[
            (ForeR, xyz(0.48, 1.29, 0.05), wide(0.1, 0.1)),
            (ForeR, xyz(0.49, 1.08, -0.1), wide(0.15, 0.15)),
            (ForeR, xyz(0.49, 0.93, -0.22), wide(0.13, 0.13)),
            (ForeR, xyz(0.49, 0.72, -0.4), wide(0.09, 0.09)),
        ],
    );
    m.tube(
        tile::TRIM,
        6,
        &[
            (ForeR, xyz(0.49, 0.77, -0.35), wide(0.12, 0.12)),
            (ForeR, xyz(0.49, 0.67, -0.44), wide(0.12, 0.12)),
        ],
    );
    m.glow_tube(
        tile::EMBER,
        6,
        &[
            (ForeR, xyz(0.49, 0.69, -0.425), wide(0.055, 0.055)),
            (ForeR, xyz(0.49, 0.65, -0.46), wide(0.045, 0.045)),
        ],
    );
    m
}

/// The towering brute with a furnace in its chest.
fn hulk() -> Model {
    let mut m = Model::new(joints(
        xyz(0.0, 1.05, 0.12),
        xyz(0.0, 1.34, 0.08),
        xyz(0.0, 2.04, -0.42),
        xyz(0.0, 1.92, -0.56),
        xyz(-0.76, 2.04, -0.02),
        xyz(-1.04, 1.36, -0.1),
        xyz(-0.4, 1.0, 0.12),
        xyz(-0.52, 0.52, -0.08),
    ));
    m.tube(
        tile::HIDE,
        8,
        &[
            (Hips, xyz(0.0, 0.84, 0.14), wide(0.36, 0.28)),
            (Hips, xyz(0.0, 1.14, 0.12), wide(0.5, 0.4)),
            (Chest, xyz(0.0, 1.48, 0.06), wide(0.6, 0.48)),
            (Chest, xyz(0.0, 1.9, 0.02), wide(0.84, 0.56)),
            (Chest, xyz(0.0, 2.24, 0.04), wide(0.72, 0.48)),
            (Chest, xyz(0.0, 2.44, 0.06), wide(0.3, 0.26)),
        ],
    );
    // Furnace grate set into the chest, with an iron surround.
    m.card(
        tile::EMBER,
        Chest,
        xyz(0.0, 1.7, -0.6),
        wide(0.5, 0.44),
        true,
    );
    for (at, size) in [
        (xyz(0.0, 1.96, -0.6), xyz(0.66, 0.1, 0.12)),
        (xyz(0.0, 1.44, -0.56), xyz(0.66, 0.1, 0.12)),
        (xyz(-0.31, 1.7, -0.58), xyz(0.1, 0.52, 0.12)),
        (xyz(0.31, 1.7, -0.58), xyz(0.1, 0.52, 0.12)),
        (xyz(0.0, 1.7, -0.63), xyz(0.04, 0.46, 0.04)),
        (xyz(-0.13, 1.7, -0.63), xyz(0.04, 0.46, 0.04)),
        (xyz(0.13, 1.7, -0.63), xyz(0.04, 0.46, 0.04)),
    ] {
        m.block(tile::PLATE, Chest, at, size);
    }
    // Smoke stacks and bolted plates on the back.
    for side in [-1.0, 1.0] {
        m.tube(
            tile::TRIM,
            6,
            &[
                (Chest, xyz(side * 0.32, 2.1, 0.46), wide(0.13, 0.13)),
                (Chest, xyz(side * 0.4, 2.62, 0.6), wide(0.11, 0.11)),
                (Chest, xyz(side * 0.42, 2.74, 0.63), wide(0.14, 0.14)),
            ],
        );
        m.block(
            tile::PLATE,
            Chest,
            xyz(side * 0.3, 1.7, 0.56),
            xyz(0.44, 0.5, 0.14),
        );
    }
    // Small head sunk forward between the shoulders.
    m.tube(
        tile::HIDE,
        6,
        &[
            (Head, xyz(0.0, 2.08, -0.36), wide(0.19, 0.18)),
            (Head, xyz(0.0, 2.08, -0.62), wide(0.25, 0.21)),
            (Head, xyz(0.0, 2.04, -0.82), wide(0.18, 0.13)),
        ],
    );
    m.tube(
        tile::MAW,
        4,
        &[
            (Jaw, xyz(0.0, 1.89, -0.58), wide(0.19, 0.06)),
            (Jaw, xyz(0.0, 1.85, -0.86), wide(0.16, 0.06)),
        ],
    );
    for side in [-1.0, 1.0] {
        for x in [0.05, 0.13] {
            m.spike(
                tile::BONE,
                Head,
                xyz(side * x, 1.95, -0.83),
                xyz(side * x, 1.82, -0.85),
                0.03,
            );
            m.spike(
                tile::BONE,
                Jaw,
                xyz(side * x, 1.89, -0.86),
                xyz(side * x, 2.02, -0.88),
                0.03,
            );
        }
        m.card(
            tile::EYE,
            Head,
            xyz(side * 0.085, 2.13, -0.835),
            wide(0.06, 0.03),
            true,
        );
        m.tube(
            tile::BONE,
            5,
            &[
                (Head, xyz(side * 0.18, 2.2, -0.6), wide(0.08, 0.08)),
                (Head, xyz(side * 0.44, 2.36, -0.64), wide(0.055, 0.055)),
                (Head, xyz(side * 0.52, 2.5, -0.86), wide(0.006, 0.006)),
            ],
        );
    }
    for (x, arm, fore, leg, shin) in SIDES {
        m.tube(
            tile::HIDE,
            6,
            &[
                (arm, xyz(x * 0.66, 2.16, 0.0), wide(0.3, 0.3)),
                (arm, xyz(x * 0.94, 1.8, -0.04), wide(0.27, 0.27)),
                (fore, xyz(x * 1.04, 1.36, -0.1), wide(0.18, 0.18)),
                (fore, xyz(x * 1.08, 0.98, -0.22), wide(0.3, 0.3)),
                (fore, xyz(x * 1.06, 0.66, -0.3), wide(0.18, 0.18)),
            ],
        );
        m.block(
            tile::PLATE,
            arm,
            xyz(x * 0.9, 2.28, 0.0),
            xyz(0.52, 0.3, 0.6),
        );
        m.spike(
            tile::BONE,
            arm,
            xyz(x * 0.96, 2.4, -0.1),
            xyz(x * 1.2, 2.74, -0.14),
            0.09,
        );
        m.spike(
            tile::BONE,
            arm,
            xyz(x * 0.8, 2.4, 0.16),
            xyz(x * 0.92, 2.68, 0.26),
            0.07,
        );
        m.tube(
            tile::PLATE,
            6,
            &[
                (fore, xyz(x * 1.08, 1.08, -0.19), wide(0.32, 0.32)),
                (fore, xyz(x * 1.08, 0.88, -0.25), wide(0.32, 0.32)),
            ],
        );
        m.block(
            tile::BACK,
            fore,
            xyz(x * 1.06, 0.52, -0.33),
            xyz(0.44, 0.34, 0.44),
        );
        for claw in [-0.13, 0.0, 0.13] {
            m.spike(
                tile::CLAW,
                fore,
                xyz(x * 1.06 + claw, 0.4, -0.45),
                xyz(x * 1.06 + claw * 1.3, 0.14, -0.62),
                0.055,
            );
        }
        m.tube(
            tile::BACK,
            6,
            &[
                (leg, xyz(x * 0.36, 1.06, 0.12), wide(0.27, 0.29)),
                (leg, xyz(x * 0.52, 0.72, 0.02), wide(0.23, 0.24)),
                (shin, xyz(x * 0.52, 0.52, -0.08), wide(0.16, 0.16)),
                (shin, xyz(x * 0.54, 0.24, 0.1), wide(0.17, 0.17)),
                (shin, xyz(x * 0.54, 0.08, 0.04), wide(0.14, 0.14)),
            ],
        );
        m.block(
            tile::CLAW,
            shin,
            xyz(x * 0.54, 0.08, -0.08),
            xyz(0.36, 0.16, 0.46),
        );
    }
    m
}

/// Builds the model of one monster.
pub fn model(kind: Kind) -> Model {
    match kind {
        Kind::Gnasher => gnasher(),
        Kind::Retcher => retcher(),
        Kind::Warden => warden(),
        Kind::Hulk => hulk(),
    }
}

/// Uneven stride so that walking lurches instead of gliding.
const STRIDE: [f32; 8] = [0.0, 0.08, 0.24, 0.43, 0.5, 0.58, 0.74, 0.93];

/// How far a fall has got on each of its frames, with a small bounce.
const FALL: [f32; 9] = [0.0, 0.06, 0.16, 0.34, 0.6, 0.9, 1.08, 0.97, 1.0];

/// Frames a death takes before the body stays put.
pub const DEATH_FRAMES: u32 = FALL.len() as u32 - 1;

/// Frames from one idle habit to the next, and how long each lasts.
const HABIT_EVERY: u32 = 64;
const HABIT: u32 = 18;

/// What a waiting monster does now and then, taking three habits in turn: a
/// look round, a roar with the arms thrown wide and a shake.
fn fidget(kind: Kind, frame: u32, p: &mut Pose) {
    let beat = frame % HABIT_EVERY;
    if beat >= HABIT {
        return;
    }
    let u = beat as f32 / HABIT as f32;
    let hold = ((u * std::f32::consts::PI).sin() * 1.6).min(1.0);
    // The big ones move less.
    let size = if kind == Kind::Hulk { 0.6 } else { 1.0 };
    match (frame / HABIT_EVERY) % 3 {
        0 => {
            let look = (u * std::f32::consts::TAU).sin();
            p.turn(Bone::Head, 0.0, look * 0.9 * size, 0.0).turn(
                Bone::Chest,
                0.0,
                look * 0.25 * size,
                0.0,
            );
        }
        1 => {
            let by = hold * size;
            p.turn(Bone::Head, 0.55 * by, 0.0, 0.0)
                .turn(Bone::Chest, 0.25 * by, 0.0, 0.0)
                .turn(Bone::ArmL, 0.3 * by, 0.0, -0.9 * by)
                .turn(Bone::ArmR, 0.3 * by, 0.0, 0.9 * by);
        }
        _ => {
            let shake = if beat.is_multiple_of(2) { 0.22 } else { -0.22 } * hold * size;
            p.turn(Bone::Head, 0.0, 0.0, shake)
                .turn(Bone::Chest, 0.0, -shake * 0.6, 0.0);
        }
    }
}

/// The pose of a monster on one tenth-of-a-second frame of an animation.
pub fn pose(kind: Kind, anim: Anim, frame: u32) -> Pose {
    let mut p = Pose::default();
    match anim {
        Anim::Idle => {
            idle(kind, frame, &mut p);
            fidget(kind, frame, &mut p);
        }
        Anim::Walk => walk(kind, frame, &mut p),
        Anim::Windup(attack, progress) => windup(kind, attack, progress, frame, &mut p),
        Anim::Strike(attack) => strike(kind, attack, &mut p),
        Anim::Recover => recover(kind, frame, &mut p),
        Anim::Pain => pain(kind, frame, &mut p),
        Anim::Death(variant) => death(kind, variant, frame.min(DEATH_FRAMES), &mut p),
    }
    p
}

fn arms(p: &mut Pose, x: f32, spread: f32, elbow: f32) {
    p.turn(ArmL, x, 0.0, -spread)
        .turn(ArmR, x, 0.0, spread)
        .turn(ForeL, elbow, 0.0, 0.0)
        .turn(ForeR, elbow, 0.0, 0.0);
}

fn legs(p: &mut Pose, thigh: f32, shin: f32) {
    p.turn(LegL, thigh, 0.0, 0.0)
        .turn(LegR, thigh, 0.0, 0.0)
        .turn(ShinL, shin, 0.0, 0.0)
        .turn(ShinR, shin, 0.0, 0.0);
}

/// Breathing and small twitches while standing.
fn idle(kind: Kind, frame: u32, p: &mut Pose) {
    let breath = [0.0, 0.3, 0.7, 1.0, 1.0, 0.7, 0.3, 0.0][(frame / 2) as usize % 8];
    let size = if kind == Kind::Hulk { 2.0 } else { 1.0 };
    p.offset.y = -0.015 * breath * size;
    p.turn(Chest, -0.05 * breath, 0.0, 0.0);
    arms(p, 0.04 * breath, 0.04 * breath, 0.05 * breath);
    // An occasional look to the side.
    let glance = match (frame / 14) % 4 {
        1 => 0.35,
        3 => -0.35,
        _ => 0.0,
    };
    p.turn(Head, 0.0, glance, 0.0);
    if kind == Kind::Retcher {
        p.turn(Jaw, -0.3 * breath, 0.0, 0.0);
    }
}

/// One step of the gait.
fn walk(kind: Kind, frame: u32, p: &mut Pose) {
    let phase = STRIDE[frame as usize % STRIDE.len()] * std::f32::consts::TAU;
    let (s, c) = phase.sin_cos();
    match kind {
        // Gallop: the forelegs reach together, then the hind legs drive.
        Kind::Gnasher => {
            p.offset.y = 0.11 * s.max(0.0);
            p.turn(Hips, 0.16 * c, 0.0, 0.0)
                .turn(Chest, 0.12 * s, 0.0, 0.0)
                .turn(Head, -0.2 * c, 0.0, 0.0)
                .turn(Jaw, -0.25 - 0.2 * s, 0.0, 0.0);
            arms(p, 0.75 * s, 0.05, -0.5 * c.max(0.0));
            legs(p, -0.7 * s, 0.6 * (-c).max(0.0));
        }
        Kind::Retcher => {
            p.offset.y = 0.05 * s.abs();
            p.turn(Hips, 0.0, 0.0, 0.14 * s)
                .turn(Chest, 0.08 * c, 0.0, -0.08 * s)
                .turn(LegL, 0.5 * s, 0.0, 0.0)
                .turn(LegR, -0.5 * s, 0.0, 0.0)
                .turn(ShinL, -0.4 * c.max(0.0), 0.0, 0.0)
                .turn(ShinR, -0.4 * (-c).max(0.0), 0.0, 0.0)
                .turn(ArmL, -0.4 * s, 0.0, -0.1)
                .turn(ArmR, 0.4 * s, 0.0, 0.1);
        }
        Kind::Warden | Kind::Hulk => {
            let heavy = kind == Kind::Hulk;
            let swing = if heavy { 0.45 } else { 0.62 };
            p.offset.y = if heavy { 0.12 } else { 0.06 } * (c.abs() - 0.7);
            p.turn(Hips, -0.08, 0.1 * s, if heavy { 0.1 * c } else { 0.0 })
                .turn(Chest, -0.1, -0.2 * s, 0.0)
                .turn(Head, 0.08, 0.12 * s, 0.0)
                .turn(LegL, swing * s, 0.0, 0.0)
                .turn(LegR, -swing * s, 0.0, 0.0)
                .turn(ShinL, -0.9 * c.max(0.0), 0.0, 0.0)
                .turn(ShinR, -0.9 * (-c).max(0.0), 0.0, 0.0)
                .turn(ArmL, -0.4 * s, 0.0, if heavy { -0.12 } else { -0.04 })
                .turn(ArmR, 0.4 * s, 0.0, if heavy { 0.12 } else { 0.04 })
                .turn(ForeL, 0.25, 0.0, 0.0)
                .turn(ForeR, 0.25, 0.0, 0.0);
        }
    }
}

/// The telegraph that warns of an attack.
fn windup(kind: Kind, attack: Attack, progress: f32, frame: u32, p: &mut Pose) {
    let t = progress.clamp(0.0, 1.0);
    // The strain shows as a tremble that grows until release.
    let tremble = if frame.is_multiple_of(2) { 0.05 } else { -0.05 } * t;
    p.turn(Head, tremble, 0.0, tremble);
    match (kind, attack) {
        (Kind::Gnasher, _) => {
            p.offset.y = -0.16 * t;
            p.turn(Chest, -0.2 * t, 0.0, 0.0)
                .turn(Head, 0.35 * t, 0.0, 0.0)
                .turn(Jaw, -0.9 * t, 0.0, 0.0);
            arms(p, -0.55 * t, 0.2 * t, 0.7 * t);
            legs(p, 0.55 * t, -0.9 * t);
        }
        (Kind::Retcher, _) => {
            p.offset.y = 0.05 * t;
            p.turn(Chest, 0.5 * t, 0.0, tremble)
                .turn(Head, 0.35 * t, 0.0, 0.0)
                .turn(Jaw, -t, 0.0, 0.0);
            arms(p, -0.4 * t, 0.7 * t, 0.0);
        }
        (Kind::Warden, Attack::Raise) => {
            arms(p, 2.4 * t, 0.7 * t, 0.3 * t);
            p.turn(Head, -0.3 * t, 0.0, tremble);
        }
        (Kind::Warden, Attack::Lunge | Attack::Hook) => {
            p.offset.y = -0.2 * t;
            p.turn(Chest, -0.3 * t, -0.5 * t, 0.0)
                .turn(ArmL, 2.5 * t, 0.0, -0.3 * t)
                .turn(ForeL, 0.9 * t, 0.0, 0.0)
                .turn(ArmR, -0.4 * t, 0.0, 0.2 * t)
                .turn(LegL, 0.7 * t, 0.0, 0.0)
                .turn(ShinL, -0.9 * t, 0.0, 0.0)
                .turn(LegR, -0.5 * t, 0.0, 0.0)
                .turn(ShinR, -0.4 * t, 0.0, 0.0);
        }
        (Kind::Warden, _) => {
            // Levels the cannon and braces it with a wide stance.
            let raise = (t * 3.0).min(1.0);
            p.turn(Chest, -0.05 * raise, 0.25 * raise, 0.0)
                .turn(ArmR, 1.0 * raise, 0.0, 0.0)
                .turn(ForeR, 0.55 * raise, -0.1 * raise, 0.0)
                .turn(ArmL, -0.2 * raise, 0.0, -0.3 * raise)
                .turn(LegL, 0.3 * raise, 0.0, -0.12 * raise)
                .turn(LegR, -0.3 * raise, 0.0, 0.12 * raise);
            p.offset.y = -0.08 * raise;
        }
        (Kind::Hulk, Attack::Charge) => {
            p.offset.y = -0.3 * t;
            p.turn(Chest, -0.6 * t, 0.0, tremble)
                .turn(Head, 0.4 * t, 0.0, 0.0);
            arms(p, -0.9 * t, 0.3 * t, 0.4 * t);
            legs(p, 0.6 * t, -0.9 * t);
        }
        (Kind::Hulk, Attack::Shockwave | Attack::Slam) => {
            p.offset.y = 0.12 * t;
            p.turn(Chest, 0.45 * t, 0.0, tremble * 0.6)
                .turn(Head, 0.2 * t, 0.0, 0.0)
                .turn(Jaw, -0.8 * t, 0.0, 0.0);
            arms(p, 2.7 * t, 0.25 * t, 0.5 * t);
            legs(p, 0.1 * t, -0.2 * t);
        }
        (Kind::Hulk, _) => {
            // Rears back and roars while the furnace throws embers.
            p.turn(Chest, 0.35 * t, tremble, 0.0)
                .turn(Head, 0.55 * t, 0.0, 0.0)
                .turn(Jaw, -t, 0.0, 0.0);
            arms(p, -0.3 * t, 1.2 * t, 1.0 * t);
        }
    }
}

/// The moment an attack lands.
fn strike(kind: Kind, attack: Attack, p: &mut Pose) {
    match (kind, attack) {
        (Kind::Gnasher, _) => {
            p.turn(Hips, 0.2, 0.0, 0.0)
                .turn(Head, 0.2, 0.0, 0.0)
                .turn(Jaw, -1.1, 0.0, 0.0);
            arms(p, 1.5, 0.35, -0.2);
            legs(p, -0.95, 0.5);
        }
        (Kind::Retcher, _) => {
            p.turn(Chest, -0.55, 0.0, 0.0)
                .turn(Head, 0.2, 0.0, 0.0)
                .turn(Jaw, -1.2, 0.0, 0.0);
            arms(p, 0.5, 0.4, 0.0);
        }
        (Kind::Warden, Attack::Lunge | Attack::Hook) => {
            p.offset.y = -0.25;
            p.turn(Chest, -0.55, 0.7, 0.0)
                .turn(ArmL, 0.75, 0.0, 0.55)
                .turn(ForeL, 0.1, 0.0, 0.0)
                .turn(ArmR, -0.9, 0.0, 0.4)
                .turn(LegL, 0.9, 0.0, 0.0)
                .turn(ShinL, -0.8, 0.0, 0.0)
                .turn(LegR, -0.8, 0.0, 0.0);
        }
        (Kind::Warden, _) => {
            // Recoil.
            p.offset.y = -0.08;
            p.turn(Chest, 0.2, 0.25, 0.0)
                .turn(ArmR, 1.25, 0.0, 0.0)
                .turn(ForeR, 0.75, -0.1, 0.0)
                .turn(ArmL, -0.3, 0.0, -0.4)
                .turn(LegL, 0.3, 0.0, -0.12)
                .turn(LegR, -0.3, 0.0, 0.12);
        }
        (Kind::Hulk, Attack::Shockwave | Attack::Slam) => {
            p.offset.y = -0.4;
            p.turn(Chest, -0.8, 0.0, 0.0)
                .turn(Head, 0.5, 0.0, 0.0)
                .turn(Jaw, -0.9, 0.0, 0.0);
            arms(p, 1.45, -0.1, 0.1);
            legs(p, 0.75, -1.25);
        }
        (Kind::Hulk, _) => {
            p.turn(Chest, -0.3, 0.0, 0.0).turn(Jaw, -1.1, 0.0, 0.0);
            arms(p, 1.6, 0.6, 0.3);
            legs(p, 0.2, -0.3);
        }
    }
}

/// Catching its breath after an attack.
fn recover(kind: Kind, frame: u32, p: &mut Pose) {
    // Heaving, slumped and open to punishment.
    let heave = if (frame / 3).is_multiple_of(2) {
        1.0
    } else {
        0.0
    };
    p.offset.y = -0.1 - 0.03 * heave;
    let droop = if kind == Kind::Retcher { -0.25 } else { -0.45 };
    p.turn(Chest, droop - 0.07 * heave, 0.0, 0.0)
        .turn(Head, -0.3, 0.0, 0.12)
        .turn(Jaw, -0.5 * heave, 0.0, 0.0);
    arms(p, 0.35, 0.05, 0.1);
    legs(p, 0.35, -0.6);
}

/// The flinch from a hit.
fn pain(kind: Kind, frame: u32, p: &mut Pose) {
    let side = if (frame / 2).is_multiple_of(2) {
        1.0
    } else {
        -1.0
    };
    let size = if kind == Kind::Hulk { 0.5 } else { 1.0 };
    p.offset.y = -0.05 * size;
    p.turn(Chest, 0.4 * size, 0.25 * side * size, 0.18 * side * size)
        .turn(Head, 0.45 * size, 0.0, -0.3 * side)
        .turn(Jaw, -0.9, 0.0, 0.0)
        .turn(ArmL, -0.5 * size, 0.0, -0.6 * size)
        .turn(ArmR, 0.3 * size, 0.0, 0.7 * size)
        .turn(LegL, 0.25 * side * size, 0.0, 0.0)
        .turn(ShinL, -0.4 * size, 0.0, 0.0);
}

/// Falling and lying dead.
fn death(kind: Kind, variant: u8, frame: u32, p: &mut Pose) {
    let k = FALL[frame as usize];
    let done = k.min(1.0);
    p.offset.y = (kind.lying() - kind.standing()) * done;
    let quarter = std::f32::consts::FRAC_PI_2;
    match variant % 3 {
        // Thrown onto its back.
        0 => {
            p.turn(Hips, quarter * k, 0.0, 0.0)
                .turn(Head, 0.4 * done, 0.3, 0.0)
                .turn(Jaw, -0.9 * done, 0.0, 0.0);
            arms(p, 2.2 * done, 0.9 * done, 0.2);
            legs(p, -0.1 * done, -0.3 * done);
            p.turn(LegL, 0.0, 0.0, -0.3 * done)
                .turn(LegR, 0.0, 0.0, 0.3 * done);
        }
        // Pitches onto its face.
        1 => {
            p.turn(Hips, -quarter * k, 0.0, 0.0)
                .turn(Chest, 0.12 * done, 0.0, 0.0)
                .turn(Head, 0.3 * done, -0.7 * done, 0.0);
            arms(p, 2.5 * done, 0.6 * done, -0.2);
            legs(p, 0.15 * done, -0.2 * done);
        }
        // Spins down onto its side.
        _ => {
            p.turn(Hips, 0.0, 1.2 * done, quarter * k)
                .turn(Chest, -0.25 * done, 0.0, 0.0)
                .turn(Head, -0.3 * done, 0.0, 0.4 * done)
                .turn(ArmL, 1.1 * done, 0.0, -0.4 * done)
                .turn(ArmR, 0.4 * done, 0.0, 1.3 * done)
                .turn(LegL, 0.8 * done, 0.0, 0.0)
                .turn(ShinL, -1.1 * done, 0.0, 0.0)
                .turn(LegR, -0.2 * done, 0.0, 0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use prodigon_sim::enemy::Species;

    use super::*;

    /// Every species stays low polygon and fills its hitbox.
    #[test]
    fn models_match_their_hitboxes() {
        for species in Species::ALL {
            let model = body(species);
            assert!((60..1600).contains(&model.faces()), "{species:?}");
            let mesh = model.mesh(&Pose::default(), Vec3::ONE);
            let positions = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|a| a.as_float3())
                .unwrap_or_default();
            let size = scale(species).y;
            let top = positions.iter().map(|p| p[1]).fold(0.0, f32::max) * size;
            let bottom = positions.iter().map(|p| p[1]).fold(9.0, f32::min) * size;
            let height = species.spec().height;
            // Horns, wings and banners may poke out above.
            assert!(
                top > height * 0.8 && top < height * 1.4,
                "{species:?} top {top}"
            );
            assert!(bottom > -0.2, "{species:?} bottom {bottom}");
        }
    }
}
