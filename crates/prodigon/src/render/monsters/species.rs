//! How each species is made from one of the four rigs: its size, the parts that
//! give it its own outline, and the marks its elites carry.

use bevy::prelude::*;
use prodigon_sim::enemy::{Species, Trait};

use super::{Kind, joints, model, tile, wide, xyz};
use crate::render::model::{Bone, Model};
use Bone::*;

/// The rig a species is built on and moves like.
pub fn rig(species: Species) -> Kind {
    use Species as S;
    match species {
        S::Gnasher | S::Skitter | S::Creeper => Kind::Gnasher,
        S::Retcher | S::Bloater | S::Shrike | S::Nest | S::MotherStitch => Kind::Retcher,
        S::Warden | S::Tether | S::Sightline | S::Stitcher | S::Bellkeeper => Kind::Warden,
        S::Hulk | S::Bulwark | S::FurnaceTitan | S::DrownedEngine => Kind::Hulk,
    }
}

/// How much faster or slower a species' voice plays than its rig's.
pub fn voice_rate(species: Species) -> f32 {
    use Species as S;
    match species {
        S::Skitter => 1.8,
        S::Shrike => 1.6,
        S::Creeper => 1.4,
        S::Stitcher => 1.3,
        S::Sightline => 1.15,
        S::Tether => 0.85,
        S::Bulwark => 0.8,
        S::Bloater => 0.7,
        S::Nest | S::DrownedEngine => 0.6,
        S::FurnaceTitan | S::MotherStitch => 0.65,
        S::Bellkeeper => 0.55,
        _ => 1.0,
    }
}

/// How the rig is stretched so that the body fills its hitbox.
pub fn scale(species: Species) -> Vec3 {
    use Species as S;
    let height = match rig(species) {
        Kind::Gnasher | Kind::Retcher => 1.1,
        Kind::Warden => 2.1,
        Kind::Hulk => 2.6,
    };
    let tall = species.spec().height / height;
    let wide = match species {
        S::Bloater | S::MotherStitch => 1.15,
        S::Sightline => 0.82,
        S::DrownedEngine => 1.15,
        _ => 1.0,
    };
    match species {
        S::Nest => Vec3::ONE,
        _ => Vec3::new(tall * wide, tall, tall * wide),
    }
}

/// The finished model of a species.
pub fn body(species: Species) -> Model {
    if species == Species::Nest {
        return nest();
    }
    let mut m = model(rig(species));
    dress(species, &mut m);
    m
}

/// Adds what sets a species apart from the rig it shares.
fn dress(species: Species, m: &mut Model) {
    use Species as S;
    match species {
        S::Gnasher | S::Retcher | S::Warden | S::Hulk | S::Nest => {}
        // A head full of long feelers.
        S::Skitter => {
            for x in [-1.0, 1.0] {
                m.spike(
                    tile::CLAW,
                    Head,
                    xyz(x * 0.08, 0.9, -0.55),
                    xyz(x * 0.36, 1.05, -0.9),
                    0.03,
                );
            }
        }
        // Long hooked forelimbs for hanging.
        S::Creeper => {
            for (x, bone) in [(-1.0, ForeL), (1.0, ForeR)] {
                m.spike(
                    tile::BONE,
                    bone,
                    xyz(x * 0.36, 0.1, -0.4),
                    xyz(x * 0.55, 0.02, -0.85),
                    0.05,
                );
                m.spike(
                    tile::BONE,
                    bone,
                    xyz(x * 0.39, 0.46, -0.08),
                    xyz(x * 0.6, 0.85, 0.1),
                    0.04,
                );
            }
        }
        // More and bigger sores, ready to go.
        S::Bloater => {
            for (at, r) in [
                (xyz(0.0, 0.68, -0.36), 0.16),
                (xyz(-0.36, 0.8, -0.1), 0.13),
                (xyz(0.34, 0.86, 0.02), 0.14),
                (xyz(0.0, 0.5, 0.38), 0.15),
            ] {
                sore(m, at, r);
            }
        }
        // Ragged wings.
        S::Shrike => {
            for (x, arm, fore) in [(-1.0, ArmL, ForeL), (1.0, ArmR, ForeR)] {
                m.tube(
                    tile::BACK,
                    4,
                    &[
                        (arm, xyz(x * 0.3, 0.82, -0.05), wide(0.03, 0.2)),
                        (fore, xyz(x * 0.8, 0.86, 0.05), wide(0.02, 0.26)),
                        (fore, xyz(x * 1.3, 0.6, 0.2), wide(0.008, 0.03)),
                    ],
                );
                m.spike(
                    tile::BONE,
                    fore,
                    xyz(x * 0.8, 0.9, 0.0),
                    xyz(x * 1.35, 1.05, -0.1),
                    0.035,
                );
            }
        }
        // A barbed hook on a length of chain.
        S::Tether => {
            for i in 0..4 {
                let y = 0.82 - i as f32 * 0.11;
                m.block(
                    tile::PLATE,
                    ForeL,
                    xyz(-0.58, y, -0.1),
                    xyz(0.06, 0.08, 0.06),
                );
            }
            m.spike(
                tile::BONE,
                ForeL,
                xyz(-0.58, 0.42, -0.1),
                xyz(-0.58, 0.26, -0.45),
                0.07,
            );
            m.spike(
                tile::BONE,
                ForeL,
                xyz(-0.58, 0.3, -0.38),
                xyz(-0.58, 0.46, -0.5),
                0.045,
            );
        }
        // A very long barrel and a single lens.
        S::Sightline => {
            m.tube(
                tile::PLATE,
                5,
                &[
                    (ForeR, xyz(0.49, 0.74, -0.38), wide(0.05, 0.05)),
                    (ForeR, xyz(0.49, 0.2, -0.9), wide(0.04, 0.04)),
                ],
            );
            m.card(tile::EYE, Head, xyz(0.0, 1.9, -0.3), wide(0.09, 0.09), true);
        }
        // A slab of iron carried in front, with a slit to see by.
        S::Bulwark => {
            m.block(
                tile::PLATE,
                ForeL,
                xyz(-0.35, 1.35, -0.85),
                xyz(1.25, 1.9, 0.12),
            );
            m.block(
                tile::TRIM,
                ForeL,
                xyz(-0.35, 2.0, -0.93),
                xyz(1.1, 0.1, 0.05),
            );
            m.block(
                tile::TRIM,
                ForeL,
                xyz(-0.35, 0.75, -0.93),
                xyz(1.1, 0.1, 0.05),
            );
            for x in [-0.8, 0.1] {
                m.spike(
                    tile::BONE,
                    ForeL,
                    xyz(x, 1.4, -0.9),
                    xyz(x, 1.4, -1.2),
                    0.08,
                );
            }
        }
        // A hood of needles and needle fingers.
        S::Stitcher => {
            for i in 0..5 {
                let x = -0.2 + i as f32 * 0.1;
                m.spike(
                    tile::BONE,
                    Head,
                    xyz(x, 1.98, -0.02),
                    xyz(x * 2.0, 2.3, 0.2),
                    0.02,
                );
            }
            for (x, fore) in [(-1.0, ForeL), (1.0, ForeR)] {
                for z in [-0.12, 0.0, 0.12] {
                    m.spike(
                        tile::CLAW,
                        fore,
                        xyz(x * 0.5, 0.85, z - 0.2),
                        xyz(x * 0.52, 0.4, z - 0.45),
                        0.015,
                    );
                }
            }
            sore(m, xyz(0.0, 1.45, 0.42), 0.16);
        }
        // Chimneys and a crown of iron.
        S::FurnaceTitan => {
            for x in [-0.5, 0.0, 0.5] {
                m.tube(
                    tile::TRIM,
                    6,
                    &[
                        (Chest, xyz(x, 2.3, 0.42), wide(0.14, 0.14)),
                        (Chest, xyz(x * 1.2, 3.0, 0.62), wide(0.12, 0.12)),
                    ],
                );
                m.glow_tube(
                    tile::EMBER,
                    6,
                    &[
                        (Chest, xyz(x * 1.2, 2.98, 0.62), wide(0.1, 0.1)),
                        (Chest, xyz(x * 1.2, 3.04, 0.63), wide(0.09, 0.09)),
                    ],
                );
                m.spike(
                    tile::BONE,
                    Head,
                    xyz(x * 0.4, 2.3, -0.6),
                    xyz(x * 0.6, 2.75, -0.6),
                    0.07,
                );
            }
        }
        // Pipes, a porthole and a flywheel.
        S::DrownedEngine => {
            for x in [-1.0, 1.0] {
                m.tube(
                    tile::PLATE,
                    6,
                    &[
                        (Chest, xyz(x * 0.6, 1.4, 0.45), wide(0.14, 0.14)),
                        (Chest, xyz(x * 0.95, 2.3, 0.55), wide(0.14, 0.14)),
                        (Chest, xyz(x * 0.45, 2.75, 0.2), wide(0.12, 0.12)),
                    ],
                );
            }
            m.block(tile::TRIM, Chest, xyz(0.0, 2.25, 0.62), xyz(1.1, 1.1, 0.14));
            m.block(
                tile::PLATE,
                Head,
                xyz(0.0, 2.08, -0.86),
                xyz(0.46, 0.46, 0.1),
            );
            m.card(
                tile::EYE,
                Head,
                xyz(0.0, 2.08, -0.92),
                wide(0.26, 0.26),
                true,
            );
        }
        // Sewn arms sprouting from her back.
        S::MotherStitch => {
            for (x, y) in [(-1.0, 0.9), (1.0, 0.9), (-0.7, 1.05), (0.7, 1.05)] {
                m.tube(
                    tile::HIDE,
                    4,
                    &[
                        (Chest, xyz(x * 0.2, 0.8, 0.2), wide(0.06, 0.06)),
                        (Chest, xyz(x * 0.6, y + 0.15, 0.3), wide(0.035, 0.035)),
                        (Chest, xyz(x * 0.75, y - 0.3, -0.2), wide(0.03, 0.03)),
                    ],
                );
                m.spike(
                    tile::CLAW,
                    Chest,
                    xyz(x * 0.75, y - 0.3, -0.2),
                    xyz(x * 0.7, y - 0.55, -0.4),
                    0.03,
                );
            }
            sore(m, xyz(0.0, 0.6, -0.34), 0.14);
        }
        // A great bell carried on the shoulders.
        S::Bellkeeper => {
            m.tube(
                tile::TRIM,
                8,
                &[
                    (Chest, xyz(0.0, 2.12, 0.34), wide(0.1, 0.1)),
                    (Chest, xyz(0.0, 2.0, 0.42), wide(0.3, 0.3)),
                    (Chest, xyz(0.0, 1.5, 0.52), wide(0.38, 0.38)),
                    (Chest, xyz(0.0, 1.3, 0.56), wide(0.52, 0.52)),
                ],
            );
            m.glow_tube(
                tile::EMBER,
                8,
                &[
                    (Chest, xyz(0.0, 1.3, 0.56), wide(0.4, 0.4)),
                    (Chest, xyz(0.0, 1.27, 0.56), wide(0.38, 0.38)),
                ],
            );
        }
    }
}

/// A swollen glowing lump.
fn sore(m: &mut Model, at: Vec3, size: f32) {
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

/// A mound of flesh and bone with egg sacs, rooted to the floor.
fn nest() -> Model {
    let mut m = Model::new(joints(
        xyz(0.0, 0.3, 0.0),
        xyz(0.0, 0.8, 0.0),
        xyz(0.0, 1.0, -0.4),
        xyz(0.0, 0.9, -0.5),
        xyz(-0.5, 0.6, 0.0),
        xyz(-0.8, 0.3, 0.0),
        xyz(-0.3, 0.2, 0.3),
        xyz(-0.5, 0.1, 0.5),
    ));
    m.tube(
        tile::BELLY,
        8,
        &[
            (Hips, xyz(0.0, 0.0, 0.0), wide(0.9, 0.9)),
            (Hips, xyz(0.0, 0.35, 0.0), wide(0.72, 0.72)),
            (Chest, xyz(0.05, 0.85, 0.02), wide(0.46, 0.46)),
            (Chest, xyz(0.0, 1.2, 0.0), wide(0.2, 0.2)),
        ],
    );
    m.glow_tube(
        tile::SORE,
        6,
        &[
            (Chest, xyz(0.0, 1.18, 0.0), wide(0.18, 0.18)),
            (Chest, xyz(0.0, 1.4, 0.0), wide(0.04, 0.04)),
        ],
    );
    for i in 0..5 {
        let angle = i as f32 * std::f32::consts::TAU / 5.0;
        let (s, c) = angle.sin_cos();
        sore(&mut m, xyz(c * 0.66, 0.42, s * 0.66), 0.32);
        m.spike(
            tile::BONE,
            Hips,
            xyz(s * 0.8, 0.1, -c * 0.8),
            xyz(s * 0.95, 0.95, -c * 0.95),
            0.07,
        );
    }
    m
}

/// The mark an elite carries for one trait, built around the middle of a body
/// one metre wide and two tall.
pub fn mark(trait_: Trait) -> Model {
    let mut m = Model::new([Vec3::ZERO; crate::render::model::BONES]);
    match trait_ {
        Trait::Plated => {
            for x in [-0.42, 0.42] {
                m.block(tile::PLATE, Hips, xyz(x, 1.5, 0.0), xyz(0.22, 0.34, 0.5));
            }
            m.block(tile::PLATE, Hips, xyz(0.0, 1.2, -0.42), xyz(0.5, 0.3, 0.1));
        }
        Trait::Swift => {
            for x in [-0.3, 0.3] {
                m.spike(
                    tile::BONE,
                    Hips,
                    xyz(x, 1.3, 0.3),
                    xyz(x * 2.4, 1.6, 0.95),
                    0.07,
                );
            }
        }
        Trait::Volatile => {
            for (x, y) in [(-0.25, 1.55), (0.28, 1.2), (0.0, 1.85)] {
                m.glow_tube(
                    tile::EMBER,
                    6,
                    &[
                        (Hips, xyz(x, y - 0.14, 0.42), wide(0.06, 0.06)),
                        (Hips, xyz(x, y, 0.42), wide(0.15, 0.15)),
                        (Hips, xyz(x, y + 0.14, 0.42), wide(0.05, 0.05)),
                    ],
                );
            }
        }
        Trait::Splitting => {
            for x in [-0.55, 0.55] {
                for y in [0.9, 1.3] {
                    m.spike(
                        tile::MEAT,
                        Hips,
                        xyz(x * 0.6, y, 0.0),
                        xyz(x, y + 0.1, 0.0),
                        0.12,
                    );
                }
            }
        }
        Trait::SlagBlooded => {
            for x in [-0.45, 0.0, 0.45] {
                m.glow_tube(
                    tile::SORE,
                    4,
                    &[
                        (Hips, xyz(x, 0.9, 0.3), wide(0.04, 0.04)),
                        (Hips, xyz(x, 0.3, 0.34), wide(0.015, 0.015)),
                    ],
                );
            }
        }
        Trait::Warded => {
            // A ring of glowing iron links round the body.
            for i in 0..10 {
                let angle = i as f32 * std::f32::consts::TAU / 10.0;
                let (s, c) = angle.sin_cos();
                let at = xyz(c * 0.72, 1.15, s * 0.72);
                m.glow_tube(
                    tile::EMBER,
                    4,
                    &[
                        (Hips, at - Vec3::Y * 0.05, wide(0.07, 0.07)),
                        (Hips, at + Vec3::Y * 0.05, wide(0.07, 0.07)),
                    ],
                );
            }
        }
        Trait::PackLeader => {
            m.spike(
                tile::BONE,
                Hips,
                xyz(0.0, 1.8, 0.2),
                xyz(0.0, 2.7, 0.3),
                0.06,
            );
            m.block(tile::MEAT, Hips, xyz(0.0, 2.35, 0.28), xyz(0.5, 0.34, 0.04));
        }
        Trait::Leech => {
            for x in [-0.35, 0.35] {
                m.tube(
                    tile::MEAT,
                    5,
                    &[
                        (Hips, xyz(x, 1.0, 0.3), wide(0.07, 0.07)),
                        (Hips, xyz(x * 1.8, 1.6, 0.45), wide(0.05, 0.05)),
                        (Hips, xyz(x * 0.6, 1.95, 0.1), wide(0.06, 0.06)),
                    ],
                );
            }
        }
    }
    m
}
