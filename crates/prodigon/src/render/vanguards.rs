//! The garrison and the people in from outside: jointed human figures in
//! armour or rags, with faces, that go about their business.

use bevy::{camera::visibility::NoFrustumCulling, prelude::*};
use prodigon_sim::{
    arena::Arena,
    garrison::{Duty, Vanguard},
    story::Speaker,
};

use super::{
    RetroMaterial, RetroParams,
    geometry::unit_cube,
    model::{BONES, Bone, Model, Pose, Ring},
    textures::{Tex, Textures, image},
    world,
};
use Bone::*;

/// Cells of the people's atlas.
pub(super) mod cell {
    pub const SKIN: u8 = 0;
    pub const FACE: u8 = 1;
    pub const HAIR: u8 = 2;
    pub const PLATE: u8 = 3;
    pub const LEATHER: u8 = 4;
    pub const CLOTH: u8 = 5;
    pub const METAL: u8 = 6;
    pub const TRIM: u8 = 7;
}

/// Skin and hair of each face there is to wear.
const LOOKS: [([u8; 3], [u8; 3]); 4] = [
    ([188, 138, 104], [70, 46, 28]),
    ([128, 88, 62], [30, 24, 20]),
    ([204, 160, 128], [150, 148, 142]),
    ([168, 118, 84], [128, 60, 26]),
];

/// Side of an atlas and of one of its cells, in pixels.
pub const SIZE: u32 = 128;
const CELL: u32 = 32;

/// A cheap repeatable grain in -1..1.
fn grain(x: u32, y: u32, seed: u32) -> f32 {
    let h = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ seed)
        .wrapping_mul(1_274_126_177);
    ((h >> 16) & 255) as f32 / 127.5 - 1.0
}

/// One pixel of a person's atlas.
fn texel(look: usize, tile: u8, x: u32, y: u32) -> [u8; 3] {
    let (skin, hair) = LOOKS[look];
    let fine = grain(x, y, 7);
    let broad = grain(x / 4, y / 4, 31);
    let tone = |c: [u8; 3], k: f32| c.map(|v| (f32::from(v) * k).clamp(0.0, 255.0) as u8);
    let worn = 1.0 + fine * 0.09 + broad * 0.14;
    match tile {
        cell::SKIN => tone(skin, 1.0 + fine * 0.05 + broad * 0.07),
        cell::FACE => {
            // Sockets, brows, eyes, the shadow of a nose, a set mouth and
            // stubble along the jaw.
            let across = x.abs_diff(16);
            let eye = (13..=15).contains(&y) && (4..=8).contains(&across);
            if eye && y == 14 && (5..=6).contains(&across) {
                [26, 18, 14]
            } else if eye && y == 14 {
                [214, 204, 190]
            } else if (11..=12).contains(&y) && (3..=10).contains(&across) {
                tone(hair, 0.7)
            } else if eye {
                tone(skin, 0.62)
            } else if (15..=20).contains(&y) && across == 2 {
                tone(skin, 0.68)
            } else if y == 21 && across <= 3 {
                tone(skin, 0.6)
            } else if (24..=25).contains(&y) && across <= 5 {
                tone(skin, if y == 24 { 0.45 } else { 0.85 })
            } else if y > 21 && fine > 0.2 {
                tone(skin, 0.66)
            } else {
                tone(skin, 1.04 - across as f32 * 0.018 + fine * 0.04)
            }
        }
        cell::HAIR => tone(hair, 1.0 + grain(x, y / 5, 3) * 0.35),
        cell::PLATE => {
            // Riveted steel gone brown at the edges.
            let edge = x.is_multiple_of(16) || y.is_multiple_of(16);
            let rivet = x % 16 == 3 && y % 16 == 3;
            let base = if broad > 0.45 {
                [104, 68, 42]
            } else {
                [96, 92, 76]
            };
            if rivet {
                [176, 170, 150]
            } else {
                tone(base, if edge { 0.6 } else { worn })
            }
        }
        cell::LEATHER => tone([92, 62, 40], worn),
        cell::CLOTH => tone([92, 84, 66], 1.0 + grain(x, y % 3, 11) * 0.12 + broad * 0.1),
        cell::METAL => tone([64, 58, 54], worn + f32::from(u8::from(x % 11 == 2)) * 0.6),
        _ => tone([138, 36, 26], worn),
    }
}

/// The pixels of the atlas for one look.
pub fn paint(look: usize) -> Vec<u8> {
    (0..SIZE * SIZE)
        .flat_map(|i| {
            let (x, y) = (i % SIZE, i / SIZE);
            let tile = (y / CELL * 4 + x / CELL) as u8;
            let [r, g, b] = texel(look, tile, x % CELL, y % CELL);
            [r, g, b, 255]
        })
        .collect()
}

/// Where the joints of a person are.
fn joints() -> [Vec3; BONES] {
    let v = Vec3::new;
    [
        v(0.0, 0.94, 0.0),
        v(0.0, 1.1, 0.0),
        v(0.0, 1.56, 0.0),
        v(0.0, 1.58, -0.04),
        v(-0.25, 1.44, 0.0),
        v(-0.31, 1.14, 0.0),
        v(0.25, 1.44, 0.0),
        v(0.31, 1.14, 0.0),
        v(-0.11, 0.92, 0.0),
        v(-0.12, 0.5, 0.0),
        v(0.11, 0.92, 0.0),
        v(0.12, 0.5, 0.0),
    ]
}

/// A cross section: bone, height, how far forward or back, and half widths.
fn ring(bone: Bone, x: f32, y: f32, z: f32, wide: f32, deep: f32) -> Ring {
    (bone, Vec3::new(x, y, z), Vec2::new(wide, deep))
}

/// How one person is turned out.
pub struct Kit {
    pub speaker: Speaker,
    pub armed: bool,
    pub helmet: bool,
    pub bearded: bool,
}

/// Builds a person facing -Z with their feet on the floor.
pub fn figure(kit: &Kit) -> Model {
    use cell::*;
    let v = Vec3::new;
    let mut m = Model::new(joints());
    let survivor = kit.speaker == Speaker::Survivor;
    let armoured = !survivor;
    let torso = if armoured { PLATE } else { CLOTH };
    let limb = if armoured { LEATHER } else { CLOTH };

    // Trunk: hips, waist, chest and shoulders.
    m.tube(
        limb,
        8,
        &[
            ring(Hips, 0.0, 0.86, 0.0, 0.14, 0.1),
            ring(Hips, 0.0, 0.97, 0.0, 0.17, 0.12),
            ring(Chest, 0.0, 1.11, 0.0, 0.14, 0.1),
        ],
    );
    m.tube(
        torso,
        8,
        &[
            ring(Chest, 0.0, 1.07, 0.0, 0.15, 0.11),
            ring(Chest, 0.0, 1.24, -0.01, 0.2, 0.14),
            ring(Chest, 0.0, 1.38, -0.01, 0.23, 0.14),
            ring(Chest, 0.0, 1.48, 0.0, 0.18, 0.11),
            ring(Chest, 0.0, 1.52, 0.0, 0.07, 0.07),
        ],
    );
    // Belt, buckle and pouches.
    m.tube(
        METAL,
        8,
        &[
            ring(Hips, 0.0, 0.98, 0.0, 0.18, 0.13),
            ring(Hips, 0.0, 1.04, 0.0, 0.175, 0.128),
        ],
    );
    m.block(TRIM, Hips, v(0.0, 1.01, -0.14), v(0.08, 0.06, 0.02));
    for side in [-1.0, 1.0] {
        m.block(
            LEATHER,
            Hips,
            v(side * 0.16, 0.94, -0.08),
            v(0.09, 0.11, 0.07),
        );
    }
    // Neck and head.
    m.tube(
        SKIN,
        7,
        &[
            ring(Chest, 0.0, 1.49, 0.0, 0.058, 0.058),
            ring(Head, 0.0, 1.57, 0.0, 0.058, 0.058),
        ],
    );
    m.tube(
        SKIN,
        8,
        &[
            ring(Head, 0.0, 1.545, -0.015, 0.06, 0.065),
            ring(Head, 0.0, 1.6, -0.01, 0.095, 0.1),
            ring(Head, 0.0, 1.69, 0.0, 0.102, 0.108),
            ring(Head, 0.0, 1.755, 0.005, 0.085, 0.092),
            ring(Head, 0.0, 1.785, 0.005, 0.04, 0.045),
        ],
    );
    m.card(
        FACE,
        Head,
        v(0.0, 1.66, -0.112),
        Vec2::new(0.165, 0.2),
        false,
    );
    m.spike(SKIN, Head, v(0.0, 1.66, -0.108), v(0.0, 1.635, -0.14), 0.02);
    for side in [-1.0, 1.0] {
        m.block(
            SKIN,
            Head,
            v(side * 0.103, 1.66, 0.01),
            v(0.02, 0.05, 0.035),
        );
    }
    if kit.helmet {
        // An open helm: the face stays bare under its brim.
        m.tube(
            PLATE,
            8,
            &[
                ring(Head, 0.0, 1.715, 0.005, 0.122, 0.128),
                ring(Head, 0.0, 1.78, 0.01, 0.11, 0.118),
                ring(Head, 0.0, 1.84, 0.01, 0.03, 0.035),
            ],
        );
        m.block(METAL, Head, v(0.0, 1.72, -0.125), v(0.21, 0.025, 0.02));
        for side in [-1.0, 1.0] {
            m.block(PLATE, Head, v(side * 0.11, 1.64, 0.01), v(0.03, 0.14, 0.1));
        }
    } else {
        let hood = if survivor { CLOTH } else { HAIR };
        m.tube(
            hood,
            8,
            &[
                ring(Head, 0.0, 1.66, 0.055, 0.108, 0.075),
                ring(Head, 0.0, 1.74, 0.022, 0.11, 0.11),
                ring(Head, 0.0, 1.8, 0.015, 0.075, 0.085),
                ring(Head, 0.0, 1.815, 0.015, 0.02, 0.02),
            ],
        );
    }
    if kit.bearded {
        m.tube(
            HAIR,
            7,
            &[
                ring(Head, 0.0, 1.5, -0.075, 0.03, 0.025),
                ring(Head, 0.0, 1.57, -0.07, 0.07, 0.045),
                ring(Head, 0.0, 1.6, -0.06, 0.092, 0.05),
            ],
        );
    }
    // Arms, hands, legs and boots.
    for (s, arm, fore, leg, shin) in [
        (-1.0f32, ArmL, ForeL, LegL, ShinL),
        (1.0, ArmR, ForeR, LegR, ShinR),
    ] {
        m.tube(
            limb,
            7,
            &[
                ring(arm, s * 0.23, 1.46, 0.0, 0.07, 0.07),
                ring(arm, s * 0.29, 1.3, 0.0, 0.062, 0.062),
                ring(arm, s * 0.31, 1.15, 0.0, 0.048, 0.048),
            ],
        );
        m.tube(
            if armoured { PLATE } else { CLOTH },
            7,
            &[
                ring(fore, s * 0.31, 1.15, 0.0, 0.052, 0.052),
                ring(fore, s * 0.325, 1.06, -0.005, 0.058, 0.058),
                ring(fore, s * 0.335, 0.92, -0.01, 0.036, 0.036),
            ],
        );
        m.block(SKIN, fore, v(s * 0.34, 0.865, -0.015), v(0.065, 0.1, 0.075));
        m.tube(
            limb,
            7,
            &[
                ring(leg, s * 0.11, 0.94, 0.0, 0.1, 0.1),
                ring(leg, s * 0.115, 0.72, -0.005, 0.082, 0.085),
                ring(leg, s * 0.12, 0.5, 0.0, 0.06, 0.062),
            ],
        );
        m.tube(
            if armoured { PLATE } else { CLOTH },
            7,
            &[
                ring(shin, s * 0.12, 0.5, 0.0, 0.062, 0.064),
                ring(shin, s * 0.12, 0.34, 0.012, 0.072, 0.078),
                ring(shin, s * 0.12, 0.1, 0.005, 0.048, 0.05),
            ],
        );
        m.tube(
            LEATHER,
            7,
            &[
                ring(shin, s * 0.12, 0.17, 0.005, 0.066, 0.072),
                ring(shin, s * 0.12, 0.02, -0.02, 0.07, 0.11),
            ],
        );
        m.block(LEATHER, shin, v(s * 0.12, 0.04, -0.12), v(0.11, 0.08, 0.1));
        if armoured {
            // Pauldron and knee cop.
            m.tube(
                PLATE,
                7,
                &[
                    ring(arm, s * 0.24, 1.53, 0.0, 0.05, 0.07),
                    ring(arm, s * 0.29, 1.47, 0.0, 0.108, 0.115),
                    ring(arm, s * 0.31, 1.37, 0.0, 0.09, 0.098),
                ],
            );
            m.spike(
                PLATE,
                shin,
                v(s * 0.12, 0.5, -0.04),
                v(s * 0.12, 0.5, -0.11),
                0.05,
            );
        }
    }
    match kit.speaker {
        Speaker::Marshal => {
            m.tube(
                TRIM,
                8,
                &[
                    ring(Chest, 0.0, 1.47, 0.13, 0.22, 0.03),
                    ring(Chest, 0.0, 1.15, 0.19, 0.25, 0.028),
                    ring(Hips, 0.0, 0.72, 0.21, 0.27, 0.025),
                    ring(Hips, 0.0, 0.36, 0.2, 0.29, 0.02),
                ],
            );
            m.block(TRIM, Chest, v(0.0, 1.33, -0.15), v(0.09, 0.2, 0.015));
        }
        Speaker::Armorer => {
            m.block(LEATHER, Hips, v(0.0, 0.76, -0.135), v(0.27, 0.46, 0.025));
            m.block(LEATHER, Chest, v(0.0, 1.22, -0.152), v(0.22, 0.34, 0.02));
            // A hammer hung from the belt.
            m.block(METAL, Hips, v(0.21, 0.82, 0.0), v(0.04, 0.3, 0.04));
            m.block(METAL, Hips, v(0.21, 0.68, 0.0), v(0.1, 0.08, 0.16));
        }
        Speaker::Gatekeeper => {
            m.block(LEATHER, ForeR, v(0.38, 1.15, -0.04), v(0.045, 2.2, 0.045));
            m.block(METAL, ForeR, v(0.38, 2.12, -0.13), v(0.03, 0.26, 0.2));
            m.spike(
                METAL,
                ForeR,
                v(0.38, 2.24, -0.04),
                v(0.38, 2.5, -0.04),
                0.04,
            );
        }
        Speaker::Survivor => {
            // A sagging coat and a satchel.
            m.tube(
                CLOTH,
                8,
                &[
                    ring(Chest, 0.0, 1.12, 0.0, 0.17, 0.13),
                    ring(Hips, 0.0, 0.9, 0.0, 0.2, 0.15),
                    ring(Hips, 0.0, 0.62, 0.0, 0.23, 0.17),
                ],
            );
            m.block(LEATHER, Hips, v(-0.23, 0.92, 0.04), v(0.09, 0.19, 0.2));
        }
        Speaker::Vanguard => {}
    }
    if kit.armed {
        // Hung below the hand, so that raising the arm levels it.
        match kit.speaker {
            Speaker::Marshal => {}
            // A civilian's tool is a pickaxe.
            Speaker::Survivor => {
                m.block(LEATHER, ForeR, v(0.335, 0.6, -0.015), v(0.05, 0.66, 0.05));
                m.block(METAL, ForeR, v(0.335, 0.28, -0.015), v(0.07, 0.08, 0.11));
                for side in [-1.0, 1.0] {
                    m.spike(
                        METAL,
                        ForeR,
                        v(0.335, 0.28, -0.015 + side * 0.04),
                        v(0.335, 0.33, -0.015 + side * 0.34),
                        0.045,
                    );
                }
            }
            _ => {
                m.block(METAL, ForeR, v(0.34, 0.66, -0.02), v(0.06, 0.42, 0.075));
                m.block(LEATHER, ForeR, v(0.34, 0.86, 0.06), v(0.05, 0.16, 0.08));
                m.block(METAL, ForeR, v(0.34, 0.42, -0.02), v(0.035, 0.1, 0.035));
            }
        }
    }
    m
}

/// Seconds one swing of a pickaxe takes.
pub const DIG_SECONDS: f32 = 1.2;
/// How far into a swing the pick lands.
pub const DIG_STRIKE: f32 = 0.85;

/// Someone swinging a pickaxe: a slow heave overhead, a fast blow, and a
/// moment bent over it before the next.
pub fn dig(t: f32) -> Pose {
    let beat = t.rem_euclid(DIG_SECONDS);
    // How high the pick is, from 0 buried to 1 overhead.
    let raised = if beat < DIG_STRIKE - 0.2 {
        (beat / (DIG_STRIKE - 0.2)).min(1.0)
    } else if beat < DIG_STRIKE {
        (DIG_STRIKE - beat) / 0.2
    } else {
        0.0
    };
    let arm = 0.75 + raised * 2.1;
    let elbow = 0.25 + raised * 0.7;
    let mut p = Pose::default();
    p.turn(ArmR, arm, 0.0, -0.3)
        .turn(ForeR, elbow, 0.0, 0.0)
        .turn(ArmL, arm - 0.1, 0.0, 0.5)
        .turn(ForeL, elbow + 0.15, 0.0, 0.0)
        // Arched back to heave, bent over the blow.
        .turn(Chest, -0.5 + raised * 0.65, 0.0, 0.0)
        .turn(Head, 0.25 - raised * 0.2, 0.0, 0.0)
        .turn(LegL, 0.45, 0.0, -0.06)
        .turn(ShinL, -0.55, 0.0, 0.0)
        .turn(LegR, -0.35, 0.0, 0.06)
        .turn(ShinR, -0.2, 0.0, 0.0);
    p.offset.y = -0.12 + raised * 0.08;
    p
}

/// The pose of someone about their duty at a moment.
pub fn stance(duty: Duty, speaker: Speaker, t: f32, odd: f32) -> Pose {
    let mut p = Pose::default();
    let breath = (t * 1.7 + odd).sin();
    p.turn(Chest, breath * 0.015, 0.0, 0.0)
        .turn(ArmL, 0.02 * breath, 0.0, -0.06)
        .turn(ArmR, 0.02 * breath, 0.0, 0.06)
        .turn(ForeL, 0.14, 0.0, 0.0)
        .turn(ForeR, 0.14, 0.0, 0.0);
    // Now and then they look about.
    let glance = (t * 0.31 + odd * 2.0).sin();
    p.turn(
        Head,
        0.0,
        if glance.abs() > 0.8 {
            glance * 0.5
        } else {
            0.0
        },
        0.0,
    );
    match duty {
        Duty::Walk => {
            let step = (t * 5.0).sin();
            p.turn(LegL, step * 0.5, 0.0, 0.0)
                .turn(LegR, -step * 0.5, 0.0, 0.0)
                .turn(ShinL, -(t * 5.0).cos().max(0.0) * 0.8, 0.0, 0.0)
                .turn(ShinR, -(-(t * 5.0).cos()).max(0.0) * 0.8, 0.0, 0.0)
                .turn(ArmL, -step * 0.3, 0.0, 0.0)
                .turn(ArmR, step * 0.3, 0.0, 0.0);
            p.offset.y = (t * 10.0).cos().abs() * 0.02;
        }
        Duty::Spar => {
            let swing = (t * 3.4 + odd).sin();
            let cut = swing.max(0.0);
            p.turn(ArmR, 1.1 + cut * 1.1, 0.0, 0.0)
                .turn(ForeR, 0.9 - cut * 0.6, 0.0, 0.0)
                .turn(ArmL, 0.9, 0.0, -0.2)
                .turn(ForeL, 1.3, 0.0, 0.0)
                .turn(Chest, swing * 0.1, swing * 0.3, 0.0)
                .turn(LegL, 0.35, 0.0, 0.0)
                .turn(ShinL, -0.4, 0.0, 0.0)
                .turn(LegR, -0.3, 0.0, 0.0);
            p.offset.y = -0.05;
        }
        Duty::Shoot => {
            // A kick every second or so.
            let kick = if t.rem_euclid(1.2) < 0.13 { 0.22 } else { 0.0 };
            p.turn(ArmR, 1.45 + kick, 0.0, -0.18)
                .turn(ForeR, -0.02, 0.0, 0.0)
                .turn(ArmL, 1.25 + kick, 0.0, 0.4)
                .turn(ForeL, 0.35, 0.0, 0.0)
                .turn(Chest, kick * 0.3, -0.15, 0.0)
                .turn(LegL, 0.25, 0.0, 0.0)
                .turn(ShinL, -0.25, 0.0, 0.0)
                .turn(LegR, -0.2, 0.0, 0.0);
        }
        Duty::Sit => {
            p.turn(LegL, 1.5, 0.0, -0.1)
                .turn(LegR, 1.5, 0.0, 0.1)
                .turn(ShinL, -1.5, 0.0, 0.0)
                .turn(ShinR, -1.5, 0.0, 0.0)
                .turn(Chest, -0.14, 0.0, 0.0)
                .turn(ArmL, 0.45, 0.0, 0.0)
                .turn(ArmR, 0.45, 0.0, 0.0)
                .turn(ForeL, 0.7, 0.0, 0.0)
                .turn(ForeR, 0.7, 0.0, 0.0);
            p.offset.y = -0.42;
        }
        Duty::Stand => {
            // The one with the pole stands square to it.
            if speaker == Speaker::Gatekeeper {
                p.turns[ForeR as usize] = Vec3::ZERO;
                p.turns[ArmR as usize] = Vec3::ZERO;
            }
        }
    }
    p
}

/// Adds the garrison's looks to the game.
pub struct VanguardPlugin;

impl Plugin for VanguardPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (dress, animate).chain());
    }
}

/// The drawn body of one person.
#[derive(Component)]
struct Suit {
    model: Model,
    mesh: Handle<Mesh>,
    /// The pose step last drawn.
    drawn: Option<u32>,
}

/// Builds a body for each person who has just come on the scene.
fn dress(
    mut commands: Commands,
    new: Query<(Entity, &Vanguard), Added<Vanguard>>,
    arena: Res<Arena>,
    level: Res<world::LevelLights>,
    textures: Option<Res<Textures>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
    mut skins: Local<Vec<Handle<RetroMaterial>>>,
    mut others: Local<Option<(Handle<Mesh>, Handle<RetroMaterial>)>>,
) {
    let Some(textures) = textures else { return };
    if new.is_empty() {
        return;
    }
    if skins.is_empty() {
        *skins = (0..LOOKS.len())
            .map(|look| {
                materials.add(RetroMaterial {
                    params: RetroParams::default(),
                    texture: images.add(image(SIZE, SIZE, paint(look))),
                })
            })
            .collect();
    }
    let (cube, wood) = others
        .get_or_insert_with(|| {
            let wood = materials.add(RetroMaterial {
                params: RetroParams::default(),
                texture: textures.get(Tex::Crate),
            });
            (meshes.add(unit_cube()), wood)
        })
        .clone();
    for (i, (entity, vanguard)) in new.iter().enumerate() {
        // The same person always turns out the same.
        let seed = (vanguard.pos.x * 7.0 + vanguard.pos.z * 13.0).abs() as usize + i;
        let speaker = vanguard.speaker;
        let look = match speaker {
            Speaker::Marshal => 2,
            Speaker::Armorer => 1,
            Speaker::Gatekeeper => 3,
            _ => seed % LOOKS.len(),
        };
        let kit = Kit {
            speaker,
            armed: matches!(vanguard.duty, Duty::Shoot | Duty::Spar),
            helmet: speaker == Speaker::Gatekeeper
                || (speaker == Speaker::Vanguard && !seed.is_multiple_of(3)),
            bearded: matches!(speaker, Speaker::Marshal | Speaker::Armorer)
                || seed.is_multiple_of(5),
        };
        let model = figure(&kit);
        let pose = stance(vanguard.duty, speaker, 0.0, 0.0);
        let light = world::light_at(&level, &arena, vanguard.pos);
        let mesh = meshes.add(model.mesh(&pose, light));
        let transform = Transform::from_translation(vanguard.pos)
            .with_rotation(Quat::from_rotation_y(vanguard.yaw));
        commands
            .entity(entity)
            .insert((transform, Visibility::default()));
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(skins[look].clone()),
            Transform::default(),
            NoFrustumCulling,
            ChildOf(entity),
        ));
        commands.entity(entity).insert(Suit {
            model,
            mesh,
            drawn: None,
        });
        if vanguard.duty == Duty::Sit {
            commands.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(wood.clone()),
                Transform::from_xyz(0.0, 0.22, 0.05).with_scale(Vec3::new(0.55, 0.44, 0.45)),
                ChildOf(entity),
            ));
        }
    }
}

/// Moves everyone to where they stand and steps their poses ten times a second.
fn animate(
    time: Res<Time>,
    arena: Res<Arena>,
    level: Res<world::LevelLights>,
    mut people: Query<(&Vanguard, &mut Transform, &mut Suit)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let step = (time.elapsed_secs() * 10.0) as u32;
    for (vanguard, mut transform, mut suit) in &mut people {
        transform.translation = vanguard.pos;
        transform.rotation = Quat::from_rotation_y(vanguard.yaw);
        if suit.drawn == Some(step) {
            continue;
        }
        suit.drawn = Some(step);
        let odd = vanguard.pos.x * 0.37;
        let pose = stance(vanguard.duty, vanguard.speaker, step as f32 / 10.0, odd);
        let light = world::light_at(&level, &arena, vanguard.pos);
        if let Some(mut mesh) = meshes.get_mut(&suit.mesh) {
            suit.model.repose(&mut mesh, &pose, light);
        }
    }
}
