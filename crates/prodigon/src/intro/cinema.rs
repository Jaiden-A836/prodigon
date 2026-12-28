//! The opening film: how the war came about, staged with the game's own
//! monsters, people and weapons on sets built far from the playing field.

use bevy::{camera::visibility::NoFrustumCulling, prelude::*};
use prodigon_sim::{enemy::Species, garrison::Duty, story::Speaker, weapons::Frame};

use super::IntroClock;
use crate::{
    audio::{Play, Sfx},
    render::{
        RetroMaterial, RetroParams, WorldCamera,
        fx::{Flashes, Particles},
        geometry::MeshBuilder,
        model::{Model, Pose},
        monsters::{self, Anim, Kind},
        skins,
        textures::{Tex, Textures, image},
        vanguards::{self, Kit},
    },
};

/// How long the film runs, in seconds.
pub const LENGTH: f32 = 90.0;

/// One shot of the film.
pub struct Scene {
    pub from: f32,
    pub to: f32,
    pub caption: &'static str,
    /// Where the camera starts and ends, relative to its set.
    eye: [Vec3; 2],
    /// Where it looks at the start and end.
    look: [Vec3; 2],
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

const fn scene(
    from: f32,
    to: f32,
    caption: &'static str,
    eye: [Vec3; 2],
    look: [Vec3; 2],
) -> Scene {
    Scene {
        from,
        to,
        caption,
        eye,
        look,
    }
}

/// The film, in order.
pub const SCENES: [Scene; 8] = [
    scene(
        0.0,
        11.0,
        "EARTH. THE YEAR THE DIGGERS WENT TOO DEEP.",
        [v(-5.0, 2.8, 4.5), v(2.0, 1.9, 2.6)],
        [v(0.0, 1.0, -3.5), v(0.0, 1.1, -3.5)],
    ),
    scene(
        11.0,
        23.0,
        "UNDER THE ROCK THEY FOUND PRODIGON, A MACHINE MADE TO RAISE THE DEAD.",
        [v(0.0, 1.2, 17.0), v(0.0, 4.5, 8.0)],
        [v(0.0, 3.0, 0.0), v(0.0, 5.5, -3.0)],
    ),
    scene(
        23.0,
        35.0,
        "THEY WOKE IT. IT HAS NEVER STOPPED.",
        [v(4.0, 0.7, 4.0), v(-2.0, 2.2, 5.0)],
        [v(0.0, 0.8, -2.0), v(0.0, 1.5, -3.0)],
    ),
    scene(
        35.0,
        48.0,
        "IN ONE WINTER THE CITIES FELL. EVERY BODY IT REACHED GOT UP AGAIN.",
        [v(2.5, 1.8, 9.0), v(1.0, 2.8, 13.0)],
        [v(0.0, 1.2, -5.0), v(0.0, 1.0, -1.0)],
    ),
    scene(
        48.0,
        61.0,
        "THE LAST OF US BUILT THE BASTION ON THE LID OF THE PIT.",
        [v(4.8, 3.4, 7.0), v(2.8, 2.6, 5.0)],
        [v(-0.5, 1.0, -3.0), v(-1.0, 1.1, -5.0)],
    ),
    scene(
        61.0,
        72.0,
        "AND IT FORGED THE VANGUARDS TO GO DOWN AND TAKE THE DARK BACK.",
        [v(-4.6, 2.2, 3.5), v(-1.6, 2.1, 4.0)],
        [v(0.5, 1.3, -5.0), v(0.0, 1.5, -7.0)],
    ),
    scene(
        72.0,
        82.0,
        "DOWN THERE, SOMETHING HAS LEARNED TO FIGHT THEM.",
        [v(1.2, 0.8, 6.5), v(-0.4, 1.1, 4.0)],
        [v(0.0, 2.2, -4.0), v(0.0, 2.6, -4.0)],
    ),
    scene(
        82.0,
        LENGTH,
        "TONIGHT THE GATE IS STIRRING. WAKE UP.",
        [v(0.0, 1.9, 7.5), v(0.0, 1.7, 3.0)],
        [v(0.0, 2.2, -4.0), v(0.0, 2.0, -4.0)],
    ),
];

/// The shot on screen at a moment.
pub fn at(t: f32) -> (usize, &'static Scene) {
    let index = SCENES
        .iter()
        .position(|s| t < s.to)
        .unwrap_or(SCENES.len() - 1);
    (index, &SCENES[index])
}

/// Where a shot's set stands. Far apart, so that none sees another.
fn set_origin(index: usize) -> Vec3 {
    v(1000.0 + index as f32 * 250.0, 0.0, 0.0)
}

/// What a player of the film does.
#[derive(Clone, Copy)]
enum Act {
    /// A digger swinging at the rock.
    Dig,
    /// The dead getting up after this long.
    Rise(f32),
    /// Shambling toward the camera at this pace, never up to it.
    March(f32),
    /// A person running at this pace.
    Flee(f32),
    /// A soldier firing down the set.
    Fire(f32),
    /// Charges, and is cut down at this depth at this time.
    Charge(f32, f32),
    /// Standing its ground, rearing to strike.
    Loom,
}

/// Anyone on a set.
#[derive(Component)]
struct Actor {
    scene: usize,
    act: Act,
    model: Model,
    mesh: Handle<Mesh>,
    /// The body's rig, for a monster.
    kind: Option<Kind>,
    home: Vec3,
    yaw: f32,
    drawn: Option<u32>,
}

/// How far into their own swing a digger is at a moment of the shot.
fn swing(home: Vec3, local: f32) -> f32 {
    local + home.x.rem_euclid(1.0) * vanguards::DIG_SECONDS
}

/// Where a digger's pick lands: the face of the rock ahead of them.
fn face(home: Vec3, yaw: f32) -> Vec3 {
    home + Quat::from_rotation_y(yaw) * v(0.25, 0.45, -0.95)
}

/// Where someone stands a while into their shot.
fn spot(act: Act, home: Vec3, local: f32) -> Vec3 {
    let mut at = home;
    match act {
        // The front of the crowd stops further forward than the back.
        Act::March(pace) => at.z = (home.z + pace * local).min(3.5 + home.z * 0.25),
        // Slow enough to still be ahead of the camera when the shot ends.
        Act::Flee(pace) => at.z += pace * local,
        Act::Charge(end, fall) => at.z += (end - home.z) * (local / fall).min(1.0),
        Act::Fire(_) | Act::Dig | Act::Rise(_) | Act::Loom => {}
    }
    at
}

/// What can still be shot at, relative to the set.
fn marks<'a>(actors: impl Iterator<Item = &'a Actor>, scene: usize, local: f32) -> Vec<Vec3> {
    actors
        .filter(|a| a.scene == scene && a.kind.is_some())
        .filter_map(|a| {
            let height = match a.act {
                Act::Charge(_, fall) if local < fall => 1.0,
                Act::Loom => 2.4,
                _ => return None,
            };
            Some(spot(a.act, a.home, local) + Vec3::Y * height)
        })
        .collect()
}

/// The mark nearest to a shooter.
fn nearest(marks: &[Vec3], from: Vec3) -> Option<Vec3> {
    marks
        .iter()
        .copied()
        .min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)))
}

/// A part of the machine that turns or strokes.
#[derive(Component)]
enum Motion {
    Spin(f32),
    Pump(f32, f32, f32),
}

/// Everything the film has built.
#[derive(Component)]
pub struct Set;

/// How far through its sound cues the film is.
#[derive(Resource, Default)]
pub struct Reel {
    cue: usize,
    /// The last tenth of a second in which staged effects were set off.
    beat: u32,
}

/// Flat lighting with a warm glow from one place.
fn lit(glow: Vec3, warm: Vec3) -> impl Fn(Vec3, Vec3) -> [f32; 4] {
    move |at, normal| {
        let base = 0.22 + normal.dot(v(0.3, 0.8, 0.5).normalize()).max(0.0) * 0.45;
        let near = (1.0 - at.distance(glow) / 18.0).max(0.0);
        let c = Vec3::splat(base) + warm * near * near;
        [c.x, c.y, c.z, 0.0]
    }
}

/// Builds the sets and casts them.
pub fn build(
    mut commands: Commands,
    textures: Res<Textures>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
    mut reel: ResMut<Reel>,
) {
    *reel = Reel::default();
    // The floor and rock, held well back so that the cast stands out.
    let ground = materials.add(RetroMaterial {
        params: RetroParams {
            tint: Vec4::new(0.42, 0.36, 0.32, 1.0),
            ..default()
        },
        texture: textures.get(Tex::Grime),
    });
    let mut material = |texture: Handle<Image>, glow: f32| {
        materials.add(RetroMaterial {
            params: RetroParams {
                glow: Vec4::new(glow, glow * 0.6, glow * 0.2, 0.0),
                ..default()
            },
            texture,
        })
    };
    let far = material(textures.get(Tex::Plate), -0.3);
    let sky = material(textures.get(Tex::Slag), 0.1);
    let iron = material(textures.get(Tex::Rust), 0.0);
    let plate = material(textures.get(Tex::Plate), 0.0);
    let slag = material(textures.get(Tex::Slag), 0.35);
    let crate_wood = material(textures.get(Tex::Crate), 0.0);

    // Fixed scenery: boxes by their centre and size.
    let boxed = |commands: &mut Commands,
                 meshes: &mut Assets<Mesh>,
                 scene: usize,
                 skin: &Handle<RetroMaterial>,
                 glow: Vec3,
                 parts: &[(Vec3, Vec3)]| {
        let mut builder = MeshBuilder::default();
        let light = lit(glow, v(0.9, 0.45, 0.15));
        for &(centre, size) in parts {
            builder.cuboid(centre - size / 2.0, centre + size / 2.0, 2.0, 2.0, &light);
        }
        commands.spawn((
            Set,
            Mesh3d(meshes.add(builder.build())),
            MeshMaterial3d(skin.clone()),
            Transform::from_translation(set_origin(scene)),
            NoFrustumCulling,
        ));
    };
    for (i, _) in SCENES.iter().enumerate() {
        let glow = match i {
            0..=2 => v(0.0, 0.0, -5.0),
            6 | 7 => v(0.0, 4.0, -7.0),
            _ => v(-3.0, 4.0, -2.0),
        };
        boxed(
            &mut commands,
            &mut meshes,
            i,
            &ground,
            glow,
            &[(v(0.0, -0.5, 0.0), v(110.0, 1.0, 110.0))],
        );
    }

    // A burning horizon, and what is left standing against it.
    let skyline: Vec<(Vec3, Vec3)> = (0..16)
        .map(|i| {
            let x = -37.5 + i as f32 * 5.0;
            let tall = 5.0 + ((i * 11) % 9) as f32 * 1.4;
            let z = -38.0 + ((i * 3) % 4) as f32;
            (
                v(x, tall / 2.0, z),
                v(2.0 + ((i * 7) % 3) as f32, tall, 1.0),
            )
        })
        .collect();
    for scene in [2, 3, 4, 5, 6, 7] {
        boxed(
            &mut commands,
            &mut meshes,
            scene,
            &far,
            Vec3::ZERO,
            &skyline,
        );
        let glow = [(v(0.0, 3.0, -41.0), v(90.0, 6.0, 0.5))];
        boxed(&mut commands, &mut meshes, scene, &sky, Vec3::ZERO, &glow);
    }

    let flanks: Vec<(Vec3, Vec3)> = (0..24)
        .map(|i| {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let tall = 6.0 + ((i * 7) % 9) as f32 * 1.6;
            let z = 26.0 - (i / 2) as f32 * 5.6;
            (v(side * 21.0, tall / 2.0, z), v(3.0, tall, 5.8))
        })
        .collect();
    // Rock underground, iron about the machine, dead towers above.
    for (i, _) in SCENES.iter().enumerate() {
        let skin = match i {
            0 => &ground,
            1 => &iron,
            _ => &far,
        };
        boxed(&mut commands, &mut meshes, i, skin, Vec3::ZERO, &flanks);
    }

    // The dig: walls of broken rock round a glowing crack.
    let cliffs: Vec<(Vec3, Vec3)> = (0..24)
        .map(|i| {
            let x = -16.0 + (i % 12) as f32 * 2.9;
            let tall = 4.0 + ((i * 7) % 5) as f32 * 1.6;
            let z = if i < 12 { -9.0 } else { -12.0 };
            (
                v(x, tall / 2.0, z),
                v(3.1, tall + f32::from(i >= 12) * 5.0, 2.6),
            )
        })
        .collect();
    boxed(
        &mut commands,
        &mut meshes,
        0,
        &ground,
        v(0.0, 1.0, -5.0),
        &cliffs,
    );
    boxed(
        &mut commands,
        &mut meshes,
        0,
        &slag,
        Vec3::ZERO,
        &[(v(0.0, 0.02, -5.5), v(9.0, 0.05, 1.6))],
    );
    boxed(
        &mut commands,
        &mut meshes,
        0,
        &crate_wood,
        v(0.0, 1.0, -5.0),
        &[
            (v(-5.0, 2.0, -3.0), v(0.25, 4.0, 0.25)),
            (v(5.0, 2.0, -3.0), v(0.25, 4.0, 0.25)),
            (v(0.0, 4.0, -3.0), v(10.4, 0.25, 0.25)),
            (v(6.5, 0.5, 1.0), v(1.0, 1.0, 1.0)),
            (v(7.4, 0.35, 2.0), v(0.7, 0.7, 0.7)),
        ],
    );

    // The machine: a heart of fire in a frame of iron.
    let heart = v(0.0, 5.0, -8.0);
    boxed(
        &mut commands,
        &mut meshes,
        1,
        &iron,
        heart,
        &[
            (v(-8.0, 6.0, -9.0), v(3.0, 12.0, 3.0)),
            (v(8.0, 6.0, -9.0), v(3.0, 12.0, 3.0)),
            (v(0.0, 12.0, -9.0), v(19.0, 2.0, 3.0)),
            (v(0.0, 1.0, -8.0), v(13.0, 2.0, 4.0)),
            (v(-13.0, 4.0, -12.0), v(4.0, 8.0, 2.0)),
            (v(13.0, 4.0, -12.0), v(4.0, 8.0, 2.0)),
        ],
    );
    boxed(
        &mut commands,
        &mut meshes,
        1,
        &slag,
        Vec3::ZERO,
        &[(heart, v(4.0, 4.0, 2.0))],
    );
    let cube = meshes.add(crate::render::geometry::unit_cube());
    // Gears turning round the heart, each a wheel of teeth.
    for (centre, radius, speed) in [
        (heart, 4.2, 0.5),
        (v(-6.5, 9.0, -7.0), 2.0, -1.1),
        (v(6.5, 9.0, -7.0), 2.0, -1.1),
        (v(-7.0, 3.0, -6.0), 1.6, 1.4),
        (v(7.0, 3.0, -6.0), 1.6, 1.4),
    ] {
        commands
            .spawn((
                Set,
                Motion::Spin(speed),
                Transform::from_translation(set_origin(1) + centre),
                Visibility::default(),
            ))
            .with_children(|wheel| {
                for tooth in 0..12u8 {
                    let turn =
                        Quat::from_rotation_z(f32::from(tooth) * std::f32::consts::TAU / 12.0);
                    wheel.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(plate.clone()),
                        Transform::from_translation(turn * Vec3::X * radius)
                            .with_rotation(turn)
                            .with_scale(v(radius * 0.32, radius * 0.42, 0.7)),
                    ));
                }
            });
    }
    for side in [-1.0f32, 1.0] {
        for i in 0..3 {
            commands.spawn((
                Set,
                Motion::Pump(3.0 + i as f32 * 0.7, 1.1, i as f32 * 2.1),
                Mesh3d(cube.clone()),
                MeshMaterial3d(plate.clone()),
                Transform::from_translation(
                    set_origin(1) + v(side * (10.0 + i as f32 * 1.4), 3.0, -8.0),
                )
                .with_scale(v(0.8, 5.0, 0.8)),
            ));
        }
    }

    // The first dead, under the machine's light.
    boxed(
        &mut commands,
        &mut meshes,
        2,
        &slag,
        Vec3::ZERO,
        &[(v(0.0, 1.2, -10.0), v(5.0, 2.4, 0.6))],
    );
    boxed(
        &mut commands,
        &mut meshes,
        2,
        &iron,
        v(0.0, 1.0, -9.0),
        &[
            (v(-6.0, 3.0, -10.0), v(5.0, 6.0, 1.5)),
            (v(6.0, 3.0, -10.0), v(5.0, 6.0, 1.5)),
            (v(0.0, 4.5, -10.5), v(7.0, 3.0, 1.0)),
        ],
    );

    // A street of broken towers, for the fall and again for the fight back.
    let street: Vec<(Vec3, Vec3)> = (0..14)
        .map(|i| {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let z = 8.0 - (i / 2) as f32 * 5.5;
            let tall = 4.0 + ((i * 5) % 7) as f32 * 1.3;
            (v(side * 9.0, tall / 2.0, z), v(5.0, tall, 4.4))
        })
        .collect();
    for scene in [3, 4, 5] {
        boxed(
            &mut commands,
            &mut meshes,
            scene,
            &iron,
            v(-3.0, 3.0, -8.0),
            &street,
        );
    }
    // The Bastion's barricade.
    let barricade: Vec<(Vec3, Vec3)> = (0..7)
        .map(|i| {
            let x = -6.0 + i as f32 * 2.0;
            let tall = 0.6 + (i % 3) as f32 * 0.2;
            (v(x, tall / 2.0, 0.6), v(1.7, tall, 0.8))
        })
        .collect();
    boxed(
        &mut commands,
        &mut meshes,
        4,
        &crate_wood,
        v(0.0, 2.0, 0.0),
        &barricade,
    );

    // The lair, and the gate.
    for scene in [6, 7] {
        boxed(
            &mut commands,
            &mut meshes,
            scene,
            &iron,
            v(0.0, 4.0, -7.0),
            &[
                (v(-5.0, 4.0, -8.0), v(2.4, 8.0, 2.4)),
                (v(5.0, 4.0, -8.0), v(2.4, 8.0, 2.4)),
                (v(0.0, 8.5, -8.0), v(12.4, 1.4, 2.4)),
            ],
        );
    }
    boxed(
        &mut commands,
        &mut meshes,
        7,
        &slag,
        Vec3::ZERO,
        &[(v(0.0, 3.9, -8.6), v(7.6, 7.8, 0.2))],
    );
    boxed(
        &mut commands,
        &mut meshes,
        6,
        &slag,
        Vec3::ZERO,
        &[(v(0.0, 0.03, -7.0), v(12.0, 0.05, 2.0))],
    );

    // The cast.
    let mut skins_made: Vec<(Species, Handle<RetroMaterial>)> = Vec::new();
    let mut looks: Vec<Handle<RetroMaterial>> = Vec::new();
    for look in 0..4 {
        let texture = images.add(image(
            vanguards::SIZE,
            vanguards::SIZE,
            vanguards::paint(look),
        ));
        looks.push(materials.add(RetroMaterial {
            params: RetroParams::default(),
            texture,
        }));
    }
    let cast = |commands: &mut Commands,
                meshes: &mut Assets<Mesh>,
                scene: usize,
                act: Act,
                model: Model,
                kind: Option<Kind>,
                skin: Handle<RetroMaterial>,
                home: Vec3,
                yaw: f32| {
        let mesh = meshes.add(model.mesh(&Pose::default(), Vec3::ONE));
        commands.spawn((
            Set,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(skin),
            Transform::from_translation(set_origin(scene) + home)
                .with_rotation(Quat::from_rotation_y(yaw)),
            NoFrustumCulling,
            Actor {
                scene,
                act,
                model,
                mesh,
                kind,
                home,
                yaw,
                drawn: None,
            },
        ));
    };
    let mut monster = |species: Species, materials: &mut Assets<RetroMaterial>| {
        let skin = match skins_made.iter().find(|(s, _)| *s == species) {
            Some((_, skin)) => skin.clone(),
            None => {
                let texture = images.add(image(skins::SIZE, skins::SIZE, skins::paint(species)));
                let skin = materials.add(RetroMaterial {
                    params: RetroParams::default(),
                    texture,
                });
                skins_made.push((species, skin.clone()));
                skin
            }
        };
        (monsters::body(species), Some(monsters::rig(species)), skin)
    };
    let person = |speaker, armed, helmet| {
        vanguards::figure(&Kit {
            speaker,
            armed,
            helmet,
            bearded: !helmet,
        })
    };
    // People face -Z as built; turned by PI they face the camera.
    let toward = std::f32::consts::PI;
    for (i, x) in [-3.2f32, -1.0, 1.4, 3.4].into_iter().enumerate() {
        let model = person(Speaker::Survivor, true, i % 2 == 0);
        // Side on to the camera, so that the swing reads.
        let yaw = if x < 0.0 { 1.15 } else { -1.15 };
        let home = v(x, 0.0, -2.5 - (i % 2) as f32 * 1.2);
        cast(
            &mut commands,
            &mut meshes,
            0,
            Act::Dig,
            model,
            None,
            looks[i].clone(),
            home,
            yaw,
        );
        // The rock being worked, and what has come off it.
        let rock = face(home, yaw);
        let ahead = Quat::from_rotation_y(yaw) * v(0.0, 0.0, -1.0);
        let side = Quat::from_rotation_y(yaw) * v(1.0, 0.0, 0.0);
        boxed(
            &mut commands,
            &mut meshes,
            0,
            &ground,
            v(0.0, 1.0, -5.0),
            &[
                ((rock + ahead * 0.35).with_y(0.3), v(0.75, 0.6, 0.75)),
                (
                    (rock + ahead * 0.6 + side * 0.3).with_y(0.55),
                    v(0.5, 1.1, 0.5),
                ),
                ((rock - side * 0.65).with_y(0.11), v(0.3, 0.22, 0.26)),
                (
                    (rock + side * 0.55 - ahead * 0.2).with_y(0.07),
                    v(0.2, 0.14, 0.2),
                ),
            ],
        );
    }
    use Species as S;
    for (i, (species, x, z)) in [
        (S::Warden, -1.5, -1.0),
        (S::Gnasher, 1.8, 0.8),
        (S::Retcher, -3.8, -3.0),
        (S::Warden, 3.6, -3.5),
        (S::Gnasher, 0.4, -4.5),
        (S::Hulk, -0.2, -7.0),
    ]
    .into_iter()
    .enumerate()
    {
        let (model, kind, skin) = monster(species, &mut materials);
        let rise = Act::Rise(1.0 + i as f32 * 1.1);
        cast(
            &mut commands,
            &mut meshes,
            2,
            rise,
            model,
            kind,
            skin,
            v(x, 0.0, z),
            toward,
        );
    }
    for i in 0..22 {
        let species = [S::Gnasher, S::Warden, S::Gnasher, S::Retcher, S::Skitter][i % 5];
        let (model, kind, skin) = monster(species, &mut materials);
        let home = v(((i * 7) % 11) as f32 - 5.0, 0.0, -3.0 - (i as f32 * 1.3));
        let pace = 0.9 + (i % 3) as f32 * 0.2;
        cast(
            &mut commands,
            &mut meshes,
            3,
            Act::March(pace),
            model,
            kind,
            skin,
            home,
            toward,
        );
    }
    for (i, look) in looks.iter().enumerate() {
        let model = person(Speaker::Survivor, false, i % 2 == 1);
        let home = v(-3.0 + i as f32 * 1.9, 0.0, -0.5 - (i % 2) as f32);
        cast(
            &mut commands,
            &mut meshes,
            3,
            Act::Flee(0.7),
            model,
            None,
            look.clone(),
            home,
            toward,
        );
    }
    for i in 0..5 {
        let model = person(Speaker::Vanguard, true, i != 2);
        let home = v(-4.0 + i as f32 * 2.0, 0.0, 1.8);
        let act = Act::Fire(i as f32 * 0.13);
        cast(
            &mut commands,
            &mut meshes,
            4,
            act,
            model,
            None,
            looks[i % 4].clone(),
            home,
            0.0,
        );
    }
    for i in 0..9 {
        let species = [S::Gnasher, S::Gnasher, S::Warden][i % 3];
        let (model, kind, skin) = monster(species, &mut materials);
        let home = v(((i * 5) % 9) as f32 - 4.0, 0.0, -10.0 - i as f32 * 0.9);
        let act = Act::Charge(-3.0 - (i % 3) as f32 * 1.4, 1.6 + i as f32 * 1.15);
        cast(
            &mut commands,
            &mut meshes,
            4,
            act,
            model,
            kind,
            skin,
            home,
            toward,
        );
    }
    for (i, x) in [-1.6f32, 0.8, 2.8].into_iter().enumerate() {
        let model = person(Speaker::Vanguard, true, i != 1);
        let act = Act::Fire(i as f32 * 0.21);
        cast(
            &mut commands,
            &mut meshes,
            5,
            act,
            model,
            None,
            looks[i].clone(),
            v(x, 0.0, -1.0 - i as f32),
            0.0,
        );
    }
    let marshal = person(Speaker::Marshal, false, false);
    cast(
        &mut commands,
        &mut meshes,
        5,
        Act::Loom,
        marshal,
        None,
        looks[2].clone(),
        v(-2.6, 0.0, -0.8),
        toward * 0.8,
    );
    for i in 0..6 {
        let species = [S::Warden, S::Gnasher, S::Hulk][i % 3];
        let (model, kind, skin) = monster(species, &mut materials);
        let home = v(((i * 4) % 7) as f32 - 3.0, 0.0, -11.0 - i as f32);
        let act = Act::Charge(-6.0 - (i % 2) as f32 * 1.6, 2.0 + i as f32 * 1.5);
        cast(
            &mut commands,
            &mut meshes,
            5,
            act,
            model,
            kind,
            skin,
            home,
            toward,
        );
    }
    let (model, kind, skin) = monster(S::FurnaceTitan, &mut materials);
    cast(
        &mut commands,
        &mut meshes,
        6,
        Act::Loom,
        model,
        kind,
        skin,
        v(0.0, 0.0, -4.5),
        toward,
    );
    for (i, x) in [-2.3f32, 2.3].into_iter().enumerate() {
        let model = person(Speaker::Vanguard, true, true);
        let act = Act::Fire(i as f32 * 0.3);
        cast(
            &mut commands,
            &mut meshes,
            6,
            act,
            model,
            None,
            looks[i].clone(),
            v(x, 0.0, -0.4),
            0.0,
        );
    }
    for (i, x) in [-2.0f32, 0.0, 2.0].into_iter().enumerate() {
        let (model, kind, skin) = monster(S::Gnasher, &mut materials);
        let home = v(x, 0.0, -7.6 - (i % 2) as f32 * 0.4);
        cast(
            &mut commands,
            &mut meshes,
            7,
            Act::March(0.35),
            model,
            kind,
            skin,
            home,
            toward,
        );
    }
    let keeper = person(Speaker::Gatekeeper, false, true);
    cast(
        &mut commands,
        &mut meshes,
        7,
        Act::Loom,
        keeper,
        None,
        looks[3].clone(),
        v(-3.4, 0.0, -3.0),
        0.0,
    );
}

/// Takes the sets down.
pub fn strike(mut commands: Commands, sets: Query<Entity, With<Set>>) {
    for set in &sets {
        commands.entity(set).despawn();
    }
}

/// Works the cast and the machine of the shot on screen.
fn perform(
    clock: Res<IntroClock>,
    mut actors: Query<(&mut Actor, &mut Transform), Without<Motion>>,
    mut machine: Query<(&Motion, &mut Transform), Without<Actor>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let t = clock.t;
    let (index, scene) = at(t);
    let local = t - scene.from;
    let step = (t * 10.0) as u32;
    for (motion, mut transform) in &mut machine {
        match *motion {
            Motion::Spin(speed) => {
                // Stepped, as the rest of the game is.
                transform.rotation = Quat::from_rotation_z((t * 10.0).floor() / 10.0 * speed);
            }
            Motion::Pump(rate, reach, phase) => {
                transform.translation.y = 3.5 + (t * rate + phase).sin() * reach;
            }
        }
    }
    let targets = marks(actors.iter().map(|(a, _)| a), index, local);
    for (mut actor, mut transform) in &mut actors {
        if actor.scene != index || actor.drawn == Some(step) {
            continue;
        }
        actor.drawn = Some(step);
        let origin = set_origin(index);
        let at = spot(actor.act, actor.home, local);
        let moving = spot(actor.act, actor.home, local + 0.1).distance(at) > 0.01;
        let mut yaw = actor.yaw;
        let odd = actor.home.x * 0.37;
        let clock_now = step as f32 / 10.0;
        let pose = match actor.kind {
            Some(kind) => {
                let frame = step + (actor.home.x.abs() * 3.0) as u32;
                let (anim, frame) = match actor.act {
                    Act::Rise(after) => {
                        // A death played backwards: the dead get up.
                        let done = ((local - after) * 8.0).max(0.0) as u32;
                        if done < monsters::DEATH_FRAMES {
                            (Anim::Death(0), monsters::DEATH_FRAMES - done)
                        } else {
                            (Anim::Idle, frame)
                        }
                    }
                    Act::March(_) => {
                        if moving {
                            (Anim::Walk, frame)
                        } else {
                            (Anim::Idle, frame)
                        }
                    }
                    Act::Charge(_, fall) => {
                        if local < fall {
                            (Anim::Walk, frame)
                        } else {
                            let done = ((local - fall) * 9.0) as u32;
                            (Anim::Death(0), done.min(monsters::DEATH_FRAMES))
                        }
                    }
                    _ => {
                        if (local % 3.0) < 1.2 {
                            (Anim::Pain, frame)
                        } else {
                            (Anim::Idle, frame)
                        }
                    }
                };
                monsters::pose(kind, anim, frame)
            }
            None if matches!(actor.act, Act::Dig) => {
                vanguards::dig(swing(actor.home, clock_now - scene.from))
            }
            None => {
                let duty = match actor.act {
                    Act::Flee(_) => Duty::Walk,
                    // Aims at what is there, and lowers the gun when nothing is.
                    Act::Fire(_) => match nearest(&targets, at) {
                        Some(mark) => {
                            let to = mark - at;
                            yaw = (-to.x).atan2(-to.z);
                            Duty::Shoot
                        }
                        None => Duty::Stand,
                    },
                    _ => Duty::Stand,
                };
                let speed = if matches!(actor.act, Act::Flee(_)) {
                    1.3
                } else {
                    1.0
                };
                vanguards::stance(duty, Speaker::Vanguard, clock_now * speed + odd, odd)
            }
        };
        transform.translation = origin + at;
        transform.rotation = Quat::from_rotation_y(yaw);
        if let Some(mut mesh) = meshes.get_mut(&actor.mesh) {
            actor.model.repose(&mut mesh, &pose, Vec3::ONE);
        }
    }
}

/// Sounds that belong to moments of the film.
const CUES: &[(f32, Sfx)] = &[
    (0.2, Sfx::Drip),
    (7.6, Sfx::Impact),
    (9.0, Sfx::Groan),
    (11.2, Sfx::Gate),
    (13.0, Sfx::Hiss),
    (15.5, Sfx::Clunk),
    (18.0, Sfx::Rise),
    (21.0, Sfx::Alarm),
    (23.5, Sfx::Groan),
    (25.0, Sfx::Rise),
    (27.0, Sfx::Sight(Kind::Gnasher)),
    (29.5, Sfx::Sight(Kind::Warden)),
    (32.0, Sfx::Sight(Kind::Hulk)),
    (35.2, Sfx::Alarm),
    (37.0, Sfx::Sight(Kind::Gnasher)),
    (40.0, Sfx::Explosion),
    (43.0, Sfx::Sight(Kind::Retcher)),
    (46.0, Sfx::Explosion),
    (71.4, Sfx::Explosion),
    (72.4, Sfx::Sight(Kind::Hulk)),
    (75.0, Sfx::Slam),
    (78.0, Sfx::Sight(Kind::Hulk)),
    (80.0, Sfx::Slam),
    (82.2, Sfx::Gate),
    (84.0, Sfx::Alarm),
    (86.5, Sfx::Sight(Kind::Gnasher)),
    (88.0, Sfx::Breath),
];

/// Sets off the sounds, gunfire, blood and blasts as their moments come.
fn effects(
    clock: Res<IntroClock>,
    mut reel: ResMut<Reel>,
    actors: Query<(&Actor, &Transform)>,
    mut particles: ResMut<Particles>,
    mut flashes: ResMut<Flashes>,
    mut play: MessageWriter<Play>,
) {
    let t = clock.t;
    while let Some(&(at, sfx)) = CUES.get(reel.cue)
        && t >= at
    {
        reel.cue += 1;
        play.write(Play(sfx));
    }
    let beat = (t * 10.0) as u32;
    if beat == reel.beat {
        return;
    }
    reel.beat = beat;
    let (index, scene) = self::at(t);
    let local = t - scene.from;
    let origin = set_origin(index);
    match index {
        0..=2 => particles.embers(origin + v(0.0, 0.3, -5.0), 5.0),
        6 | 7 => particles.embers(origin + v(0.0, 0.3, -7.0), 6.0),
        _ => particles.embers(origin + v(0.0, 0.3, -12.0), 9.0),
    }
    // Shells landing in the fights.
    let shells: &[(usize, f32, Vec3)] = &[
        (3, 5.0, v(-4.0, 0.5, -8.0)),
        (3, 11.0, v(4.0, 0.5, -3.0)),
        (4, 4.0, v(2.0, 0.5, -7.0)),
        (4, 8.5, v(-3.0, 0.5, -5.0)),
        (4, 11.5, v(0.0, 0.5, -4.0)),
        (5, 3.0, v(-2.0, 0.5, -7.0)),
        (5, 7.0, v(2.0, 0.5, -6.0)),
        (5, 10.4, v(0.0, 1.0, -5.0)),
        (6, 8.0, v(0.0, 3.0, -3.5)),
    ];
    for &(scene, when, spot) in shells {
        if scene == index && (local * 10.0) as u32 == (when * 10.0) as u32 {
            particles.blast(&mut flashes, origin + spot);
            play.write(Play(Sfx::Explosion));
        }
    }
    // Picks land, a tenth of a second wide so that no beat misses one.
    for (actor, _) in &actors {
        if actor.scene != index || !matches!(actor.act, Act::Dig) {
            continue;
        }
        let into = swing(actor.home, local).rem_euclid(vanguards::DIG_SECONDS);
        if (vanguards::DIG_STRIKE..vanguards::DIG_STRIKE + 0.1).contains(&into) {
            particles.chips(origin + face(actor.home, actor.yaw));
            play.write(Play(Sfx::Clunk));
        }
    }
    let targets: Vec<Vec3> = marks(actors.iter().map(|(a, _)| a), index, local)
        .into_iter()
        .map(|at| origin + at)
        .collect();
    for (actor, transform) in &actors {
        if actor.scene != index {
            continue;
        }
        if let Act::Charge(_, fall) = actor.act
            && local >= fall
            && ((local - fall) * 10.0) as u32 == 0
        {
            particles.wound(transform.translation + Vec3::Y, v(0.0, 2.0, -2.0));
            play.write(Play(Sfx::Gib));
        }
    }
    for (actor, transform) in &actors {
        let Act::Fire(offset) = actor.act else {
            continue;
        };
        if actor.scene != index || !(beat + (offset * 10.0) as u32).is_multiple_of(4) {
            continue;
        }
        let muzzle = transform.translation + transform.rotation * v(0.18, 1.45, -0.75);
        let Some(aim) = nearest(&targets, muzzle) else {
            continue;
        };
        particles.gunshot(&mut flashes, muzzle, aim);
        particles.wound(aim, v(0.0, 1.0, -1.0));
        if offset < 0.2 {
            play.write(Play(Sfx::Gun(Frame::Stub)));
        }
    }
}

/// Flies the camera through the shot.
fn camera(clock: Res<IntroClock>, mut camera: Single<&mut Transform, With<WorldCamera>>) {
    let t = clock.t;
    let (index, scene) = at(t);
    let done = ((t - scene.from) / (scene.to - scene.from)).clamp(0.0, 1.0);
    let eased = done * done * (3.0 - 2.0 * done);
    let origin = set_origin(index);
    // The ground jumps under the fighting.
    let shake = if (3..=6).contains(&index) {
        v((t * 31.0).sin(), (t * 47.0).sin(), 0.0) * 0.03
    } else {
        Vec3::ZERO
    };
    let eye = origin + scene.eye[0].lerp(scene.eye[1], eased) + shake;
    let look = origin + scene.look[0].lerp(scene.look[1], eased) + shake;
    **camera = Transform::from_translation(eye).looking_at(look, Vec3::Y);
}

/// The systems that run the film while it is on screen.
pub fn systems() -> bevy::ecs::schedule::ScheduleConfigs<bevy::ecs::system::ScheduleSystem> {
    (perform, effects, camera).chain()
}
