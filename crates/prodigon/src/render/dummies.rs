//! The straw figures on the firing range. The simulation counts them as
//! enemies, so that every weapon works on them; this is what they look like.

use bevy::prelude::*;
use prodigon_sim::{
    base::Dummy,
    enemy::{Body, Enemy},
};

use super::{
    CameraSet, RetroMaterial, RetroParams,
    model::{BONES, Bone, Model, Pose},
    textures::image,
    vanguards::{self, cell},
};

/// Height the figure is built at, and the width of its foot.
const TALL: f32 = 1.8;
const WIDE: f32 = 0.9;

#[derive(Component)]
struct Figure {
    source: Entity,
    health: f32,
    /// Rocking left over from the last hit, and how long ago it was.
    rock: f32,
    since: f32,
}

#[derive(Resource)]
struct Cut {
    mesh: Handle<Mesh>,
    material: Handle<RetroMaterial>,
}

/// A post on a plank foot carrying a sack body, a sack head, a cross bar and a
/// painted target.
fn figure() -> Model {
    let v = Vec3::new;
    let mut m = Model::new([Vec3::ZERO; BONES]);
    let ring = |y: f32, wide: f32, deep: f32| (Bone::Hips, v(0.0, y, 0.0), Vec2::new(wide, deep));
    // Foot and post.
    m.block(
        cell::LEATHER,
        Bone::Hips,
        v(0.0, 0.05, 0.0),
        v(WIDE, 0.1, 0.18),
    );
    m.block(
        cell::LEATHER,
        Bone::Hips,
        v(0.0, 0.05, 0.0),
        v(0.18, 0.1, WIDE),
    );
    m.block(
        cell::LEATHER,
        Bone::Hips,
        v(0.0, 0.5, 0.0),
        v(0.12, 0.9, 0.12),
    );
    // Sacking stuffed round it, tied at the waist and neck.
    m.tube(
        cell::CLOTH,
        8,
        &[
            ring(0.78, 0.17, 0.13),
            ring(1.05, 0.25, 0.19),
            ring(1.35, 0.27, 0.2),
            ring(1.46, 0.1, 0.09),
        ],
    );
    m.tube(
        cell::CLOTH,
        8,
        &[
            ring(1.46, 0.08, 0.08),
            ring(1.6, 0.16, 0.15),
            ring(1.76, 0.14, 0.13),
            ring(TALL, 0.05, 0.05),
        ],
    );
    for y in [0.84, 1.46] {
        let band = [ring(y - 0.02, 0.19, 0.15), ring(y + 0.02, 0.19, 0.15)];
        m.tube(cell::METAL, 8, &band);
    }
    m.block(
        cell::LEATHER,
        Bone::Hips,
        v(0.0, 1.34, 0.0),
        v(1.0, 0.09, 0.09),
    );
    // The target, on both faces: a red ring round a pale one round a red eye.
    for face in [-1.0, 1.0] {
        let rings = [(cell::TRIM, 0.3), (cell::SKIN, 0.19), (cell::TRIM, 0.08)];
        for (i, (tile, size)) in rings.into_iter().enumerate() {
            let depth = face * (0.2 + 0.008 * i as f32);
            m.block(tile, Bone::Hips, v(0.0, 1.16, depth), v(size, size, 0.02));
        }
    }
    m
}

fn prepare(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
) {
    let atlas = images.add(image(vanguards::SIZE, vanguards::SIZE, vanguards::paint(0)));
    commands.insert_resource(Cut {
        mesh: meshes.add(figure().mesh(&Pose::default(), Vec3::ONE)),
        material: materials.add(RetroMaterial {
            params: RetroParams::default(),
            texture: atlas,
        }),
    });
}

/// Stands a figure where each new dummy is and takes away those whose dummy
/// has gone.
fn place(
    mut commands: Commands,
    cut: Res<Cut>,
    dummies: Query<(Entity, &Enemy, &Body), With<Dummy>>,
    figures: Query<(Entity, &Figure)>,
) {
    for (entity, figure) in &figures {
        if dummies.get(figure.source).is_err() {
            commands.entity(entity).despawn();
        }
    }
    for (source, enemy, body) in &dummies {
        if figures.iter().any(|(_, f)| f.source == source) {
            continue;
        }
        let across = body.radius * 2.0 / WIDE;
        commands.spawn((
            Figure {
                source,
                health: enemy.health,
                rock: 0.0,
                since: 0.0,
            },
            Mesh3d(cut.mesh.clone()),
            MeshMaterial3d(cut.material.clone()),
            Transform::from_translation(body.pos).with_scale(Vec3::new(
                across,
                body.height / TALL,
                across,
            )),
        ));
    }
}

/// A struck figure rocks on its foot and settles.
fn rock(
    time: Res<Time>,
    dummies: Query<(&Enemy, &Body), With<Dummy>>,
    mut figures: Query<(&mut Figure, &mut Transform)>,
) {
    for (mut figure, mut transform) in &mut figures {
        let Ok((enemy, body)) = dummies.get(figure.source) else {
            continue;
        };
        if enemy.health < figure.health {
            figure.rock = (figure.rock + (figure.health - enemy.health) / 120.0).min(0.45);
            figure.since = 0.0;
        }
        figure.health = enemy.health;
        figure.since += time.delta_secs();
        figure.rock *= (-2.5 * time.delta_secs()).exp();
        // Stepped, like everything else that moves here.
        let t = (figure.since * 12.0).floor() / 12.0;
        transform.translation = body.pos;
        transform.rotation = Quat::from_rotation_x(figure.rock * (t * 11.0).cos());
    }
}

/// Draws the range's dummies.
pub struct DummyPlugin;

impl Plugin for DummyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, prepare)
            .add_systems(Update, (place, rock).chain().after(CameraSet));
    }
}
