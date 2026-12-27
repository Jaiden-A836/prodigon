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
        S::Gnasher
        | S::Skitter
        | S::Creeper
        | S::Ramhound
        | S::Leechling
        | S::SlagSerpent
        | S::Skullcap
        | S::Spinegraft
        | S::Swellworm
        | S::Splitlouse => Kind::Gnasher,
        S::Retcher
        | S::Bloater
        | S::Shrike
        | S::Nest
        | S::Keystone
        | S::Stormkite
        | S::Hivemind
        | S::MotherStitch
        | S::Mimic
        | S::Cinderwasp
        | S::Gasbag
        | S::Hookwing => Kind::Retcher,
        S::Warden
        | S::Tether
        | S::Sightline
        | S::Stitcher
        | S::Bellkeeper
        | S::Carver
        | S::Smelter
        | S::Drowner
        | S::Frostjaw
        | S::Wraith
        | S::Censer
        | S::Gravecaller
        | S::ValvePriest
        | S::Mender
        | S::Drummer
        | S::Lamplighter
        | S::Puppeteer
        | S::Twins
        | S::Chorister
        | S::Surgeon => Kind::Warden,
        S::Hulk
        | S::Bulwark
        | S::FurnaceTitan
        | S::DrownedEngine
        | S::Kilnback
        | S::Slab
        | S::Shellbearer
        | S::VultureEngine
        | S::Ashwalker => Kind::Hulk,
    }
}

/// How much faster or slower a species' voice plays than its rig's.
pub fn voice_rate(species: Species) -> f32 {
    use Species as S;
    match species {
        S::Skitter | S::Cinderwasp | S::Skullcap | S::Splitlouse => 1.8,
        S::Leechling | S::Spinegraft | S::Swellworm => 1.6,
        S::Slab | S::Kilnback | S::VultureEngine => 0.7,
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
        S::Hivemind | S::SlagSerpent => 0.6,
        S::Stormkite => 1.3,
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
        S::Gasbag | S::Slab | S::Mimic => 1.3,
        S::Wraith | S::Lamplighter => 0.75,
        S::Sightline => 0.82,
        S::DrownedEngine => 1.15,
        _ => 1.0,
    };
    match species {
        S::Nest | S::Keystone => Vec3::ONE,
        _ => Vec3::new(tall * wide, tall, tall * wide),
    }
}

/// The finished model of a species.
pub fn body(species: Species) -> Model {
    if species == Species::Nest {
        return nest();
    }
    if species == Species::Keystone {
        return keystone();
    }
    let mut m = model(rig(species));
    dress(species, &mut m);
    m
}

/// Adds what sets a species apart from the rig it shares.
fn dress(species: Species, m: &mut Model) {
    use Species as S;
    match species {
        S::Gnasher | S::Retcher | S::Warden | S::Hulk | S::Nest | S::Keystone => {}
        // A high collar and a mouth that never shuts.
        S::Chorister => {
            for x in [-1.0, 1.0] {
                m.spike(
                    tile::TRIM,
                    Chest,
                    xyz(x * 0.12, 1.5, 0.05),
                    xyz(x * 0.34, 2.05, 0.12),
                    0.09,
                );
            }
            sore(m, xyz(0.0, 1.62, -0.2), 0.16);
        }
        // Chimneys of cinder out of its back.
        S::Ashwalker => {
            for x in [-0.3, 0.0, 0.3] {
                let top = xyz(x, 2.6, 0.45);
                rod(m, tile::EMBER, Chest, xyz(x * 0.6, 1.8, 0.3), top, 0.09);
                sore(m, top, 0.14);
            }
        }
        // Long blades where a hand should be, and a lamp on its brow.
        S::Surgeon => {
            for x in [-1.0, 1.0] {
                m.spike(
                    tile::CLAW,
                    if x < 0.0 { ForeL } else { ForeR },
                    xyz(x * 0.5, 0.8, -0.1),
                    xyz(x * 0.55, 0.3, -0.55),
                    0.05,
                );
            }
            sore(m, xyz(0.0, 1.92, -0.18), 0.12);
        }
        // Broad wings of skin over long bones.
        S::Stormkite => {
            for x in [-1.0, 1.0] {
                let root = xyz(x * 0.2, 0.75, 0.0);
                let elbow = xyz(x * 0.95, 0.98, 0.15);
                let tip = xyz(x * 1.6, 0.6, 0.35);
                rod(m, tile::BONE, Chest, root, elbow, 0.05);
                rod(m, tile::BONE, Chest, elbow, tip, 0.035);
                for (from, to) in [(root, elbow), (elbow, tip)] {
                    m.spike(tile::CLAW, Chest, from, to + xyz(0.0, -0.4, 0.3), 0.14);
                }
            }
        }
        // A crowd of heads and sores grown into one.
        S::Hivemind => {
            for i in 0..9 {
                let turn = i as f32 * 2.4;
                let at = xyz(turn.cos() * 0.34, 0.45 + i as f32 * 0.06, turn.sin() * 0.3);
                sore(m, at, 0.2);
                m.spike(tile::CLAW, Chest, at, at * 1.35, 0.04);
            }
        }
        // A long ridged tail dragged behind.
        S::SlagSerpent => {
            let mut from = xyz(0.0, 0.5, 0.3);
            for i in 0..5 {
                let to = xyz(
                    if i % 2 == 0 { 0.18 } else { -0.18 },
                    0.45 - i as f32 * 0.07,
                    0.55 + i as f32 * 0.28,
                );
                let girth = 0.24 - i as f32 * 0.035;
                rod(m, tile::EMBER, Chest, from, to, girth);
                m.spike(tile::BONE, Chest, to, to + xyz(0.0, 0.24, 0.08), 0.05);
                from = to;
            }
        }
        // Each wears half a mask and the stump of what joined them.
        S::Twins => {
            rod(
                m,
                tile::BONE,
                Chest,
                xyz(0.2, 1.3, 0.0),
                xyz(0.62, 1.2, 0.1),
                0.07,
            );
            sore(m, xyz(0.62, 1.2, 0.1), 0.18);
            m.spike(
                tile::TRIM,
                Head,
                xyz(-0.12, 1.85, -0.16),
                xyz(-0.3, 2.3, -0.1),
                0.08,
            );
        }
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
        S::Ramhound => {
            for x in [-1.0, 1.0] {
                m.spike(
                    tile::BONE,
                    Head,
                    xyz(x * 0.14, 0.98, -0.5),
                    xyz(x * 0.42, 0.86, -0.95),
                    0.09,
                );
            }
            m.block(
                tile::PLATE,
                Head,
                xyz(0.0, 1.0, -0.6),
                xyz(0.34, 0.14, 0.14),
            );
        }
        S::Leechling => {
            sore(m, xyz(0.0, 0.66, 0.5), 0.26);
            m.spike(
                tile::MEAT,
                Head,
                xyz(0.0, 0.84, -0.6),
                xyz(0.0, 0.7, -0.95),
                0.06,
            );
        }
        S::Skullcap => {
            stack(
                m,
                tile::BONE,
                Chest,
                0.0,
                0.0,
                &[(0.7, 0.42), (0.98, 0.24), (1.08, 0.03)],
            );
        }
        S::Spinegraft => {
            rod(
                m,
                tile::PLATE,
                Chest,
                xyz(0.0, 1.02, 0.3),
                xyz(0.0, 1.14, -0.55),
                0.08,
            );
        }
        S::Swellworm => {
            for (z, r) in [(0.1, 0.3), (0.45, 0.24), (0.75, 0.16)] {
                sore(m, xyz(0.0, 0.6, z), r);
            }
        }
        S::Splitlouse => {
            for x in [-1.0, 1.0] {
                m.spike(
                    tile::CLAW,
                    Head,
                    xyz(x * 0.14, 0.86, -0.55),
                    xyz(x * 0.34, 0.8, -0.95),
                    0.05,
                );
                sore(m, xyz(x * 0.2, 0.82, 0.14), 0.16);
            }
        }
        S::Mimic => {
            m.block(
                tile::PLATE,
                Chest,
                xyz(0.0, 1.05, 0.02),
                xyz(0.82, 0.14, 0.72),
            );
            for i in 0..6 {
                let x = -0.3 + i as f32 * 0.12;
                m.spike(
                    tile::BONE,
                    Chest,
                    xyz(x, 0.98, -0.34),
                    xyz(x, 0.78, -0.42),
                    0.035,
                );
            }
        }
        S::Cinderwasp => {
            for x in [-1.0, 1.0] {
                rod(
                    m,
                    tile::TRIM,
                    Chest,
                    xyz(x * 0.2, 0.9, 0.1),
                    xyz(x * 0.95, 1.2, 0.3),
                    0.09,
                );
            }
            m.spike(
                tile::EMBER,
                Chest,
                xyz(0.0, 0.6, 0.35),
                xyz(0.0, 0.4, 0.8),
                0.17,
            );
        }
        S::Gasbag => {
            stack(
                m,
                tile::BELLY,
                Chest,
                0.0,
                0.0,
                &[(0.75, 0.3), (1.08, 0.6), (1.42, 0.2)],
            );
            sore(m, xyz(0.0, 1.15, -0.55), 0.18);
        }
        S::Hookwing => {
            for x in [-1.0, 1.0] {
                rod(
                    m,
                    tile::BACK,
                    Chest,
                    xyz(x * 0.3, 0.85, 0.0),
                    xyz(x * 1.25, 1.05, 0.35),
                    0.1,
                );
            }
            m.spike(
                tile::CLAW,
                Head,
                xyz(0.0, 0.62, -0.45),
                xyz(0.0, 0.2, -0.75),
                0.08,
            );
        }
        S::VultureEngine => {
            for x in [-1.0, 1.0] {
                m.block(
                    tile::PLATE,
                    Chest,
                    xyz(x * 1.25, 2.6, 0.1),
                    xyz(1.5, 0.1, 0.55),
                );
                m.block(
                    tile::TRIM,
                    Chest,
                    xyz(x * 1.9, 2.75, 0.1),
                    xyz(0.14, 0.2, 1.2),
                );
                m.spike(
                    tile::EMBER,
                    Hips,
                    xyz(x * 0.45, 0.95, 0.0),
                    xyz(x * 0.45, 0.45, 0.0),
                    0.16,
                );
            }
        }
        S::Carver => {
            for (x, fore) in [(-1.0, ForeL), (1.0, ForeR)] {
                m.spike(
                    tile::PLATE,
                    fore,
                    xyz(x * 0.5, 0.85, -0.15),
                    xyz(x * 0.55, 0.5, -1.0),
                    0.07,
                );
            }
        }
        S::Smelter => {
            stack(
                m,
                tile::TRIM,
                Chest,
                0.0,
                0.52,
                &[(1.35, 0.24), (2.05, 0.36)],
            );
            m.spike(
                tile::EMBER,
                Chest,
                xyz(0.0, 2.04, 0.53),
                xyz(0.0, 2.35, 0.55),
                0.3,
            );
        }
        S::Drowner => {
            m.block(
                tile::TRIM,
                Head,
                xyz(0.0, 1.95, -0.05),
                xyz(0.46, 0.44, 0.46),
            );
            m.card(
                tile::EYE,
                Head,
                xyz(0.0, 1.95, -0.3),
                wide(0.14, 0.14),
                true,
            );
            for x in [-1.0, 1.0] {
                rod(
                    m,
                    tile::PLATE,
                    Chest,
                    xyz(x * 0.2, 1.9, 0.15),
                    xyz(x * 0.34, 1.3, 0.4),
                    0.05,
                );
            }
        }
        S::Frostjaw => {
            for i in 0..5 {
                let x = -0.16 + i as f32 * 0.08;
                m.spike(
                    tile::BONE,
                    Jaw,
                    xyz(x, 1.8, -0.28),
                    xyz(x, 1.5, -0.34),
                    0.03,
                );
            }
            for x in [-0.45, 0.45] {
                m.spike(
                    tile::BONE,
                    Chest,
                    xyz(x, 1.75, 0.0),
                    xyz(x * 1.6, 2.35, 0.1),
                    0.1,
                );
            }
        }
        S::Wraith => {
            for x in [-0.22, 0.0, 0.22] {
                m.spike(
                    tile::BACK,
                    Hips,
                    xyz(x, 1.0, 0.1),
                    xyz(x * 1.8, 0.05, 0.55),
                    0.11,
                );
            }
            m.card(tile::EYE, Head, xyz(0.0, 1.92, -0.3), wide(0.2, 0.08), true);
        }
        S::Censer => {
            for i in 0..3 {
                m.block(
                    tile::PLATE,
                    ForeL,
                    xyz(-0.55, 0.75 - i as f32 * 0.14, -0.2),
                    xyz(0.04, 0.1, 0.04),
                );
            }
            m.block(
                tile::TRIM,
                ForeL,
                xyz(-0.55, 0.3, -0.2),
                xyz(0.26, 0.24, 0.26),
            );
            sore(m, xyz(-0.55, 0.3, -0.34), 0.1);
        }
        S::Gravecaller => {
            m.spike(
                tile::BACK,
                Head,
                xyz(0.0, 1.95, 0.0),
                xyz(0.0, 2.6, 0.2),
                0.2,
            );
            rod(
                m,
                tile::PLATE,
                ForeR,
                xyz(0.55, 0.1, -0.25),
                xyz(0.55, 2.2, -0.25),
                0.035,
            );
            m.block(
                tile::BONE,
                ForeR,
                xyz(0.55, 2.3, -0.25),
                xyz(0.22, 0.22, 0.22),
            );
        }
        S::ValvePriest => {
            for i in 0..8 {
                let (sin, cos) = (i as f32 * std::f32::consts::TAU / 8.0).sin_cos();
                m.block(
                    tile::TRIM,
                    Head,
                    xyz(cos * 0.42, 2.05 + sin * 0.42, 0.2),
                    xyz(0.15, 0.15, 0.07),
                );
            }
        }
        S::Mender => {
            stack(
                m,
                tile::EYE,
                ForeL,
                -0.55,
                -0.4,
                &[(0.75, 0.05), (0.95, 0.18), (1.15, 0.04)],
            );
        }
        S::Shellbearer => {
            stack(
                m,
                tile::PLATE,
                Chest,
                0.0,
                0.6,
                &[(1.6, 0.6), (2.5, 0.8), (3.1, 0.35)],
            );
        }
        S::Drummer => {
            stack(
                m,
                tile::BELLY,
                Hips,
                0.0,
                -0.55,
                &[(0.95, 0.36), (1.35, 0.36)],
            );
            for (x, fore) in [(-1.0, ForeL), (1.0, ForeR)] {
                m.spike(
                    tile::BONE,
                    fore,
                    xyz(x * 0.45, 0.95, -0.3),
                    xyz(x * 0.2, 1.45, -0.55),
                    0.035,
                );
            }
        }
        S::Lamplighter => {
            rod(
                m,
                tile::PLATE,
                ForeR,
                xyz(0.5, 0.3, -0.3),
                xyz(0.6, 2.4, -0.4),
                0.03,
            );
            stack(
                m,
                tile::EMBER,
                ForeR,
                0.6,
                -0.4,
                &[(2.4, 0.06), (2.6, 0.2), (2.8, 0.04)],
            );
        }
        S::Puppeteer => {
            m.block(tile::BONE, Head, xyz(0.0, 2.55, -0.1), xyz(1.3, 0.08, 0.08));
            for x in [-0.6, -0.3, 0.3, 0.6] {
                m.block(tile::MEAT, Head, xyz(x, 1.95, -0.12), xyz(0.02, 1.2, 0.02));
            }
        }
        S::Kilnback => {
            m.block(tile::TRIM, Chest, xyz(0.0, 2.55, 0.6), xyz(1.2, 1.0, 0.75));
            m.block(
                tile::EMBER,
                Chest,
                xyz(0.0, 2.45, 1.0),
                xyz(0.7, 0.55, 0.04),
            );
        }
        S::Slab => {
            m.block(
                tile::PLATE,
                Chest,
                xyz(0.0, 2.05, -0.55),
                xyz(1.5, 1.0, 0.18),
            );
            for x in [-0.95, 0.95] {
                m.block(tile::PLATE, Chest, xyz(x, 2.55, 0.0), xyz(0.6, 0.55, 0.8));
            }
            m.block(tile::TRIM, Head, xyz(0.0, 2.25, -0.75), xyz(0.6, 0.18, 0.2));
        }
    }
}

/// Rings of the given radii at the given heights, on one bone.
fn stack(m: &mut Model, tile: u8, bone: Bone, x: f32, z: f32, rings: &[(f32, f32)]) {
    let rings: Vec<_> = rings
        .iter()
        .map(|&(y, r)| (bone, xyz(x, y, z), wide(r, r)))
        .collect();
    m.tube(tile, 8, &rings);
}

/// A straight round bar between two points.
fn rod(m: &mut Model, tile: u8, bone: Bone, from: Vec3, to: Vec3, radius: f32) {
    m.tube(
        tile,
        5,
        &[
            (bone, from, wide(radius, radius)),
            (bone, to, wide(radius, radius)),
        ],
    );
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

/// A beating stone on a stalk, which props a ruler up.
fn keystone() -> Model {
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
    stack(
        &mut m,
        tile::TRIM,
        Chest,
        0.0,
        0.0,
        &[(0.0, 0.34), (0.12, 0.16), (0.3, 0.1)],
    );
    sore(&mut m, xyz(0.0, 0.58, 0.0), 0.56);
    for i in 0..4 {
        let turn = i as f32 * std::f32::consts::FRAC_PI_2;
        let out = xyz(turn.cos(), 0.0, turn.sin());
        rod(
            &mut m,
            tile::BONE,
            Chest,
            out * 0.3 + xyz(0.0, 0.1, 0.0),
            out * 0.16 + xyz(0.0, 0.92, 0.0),
            0.04,
        );
    }
    m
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
