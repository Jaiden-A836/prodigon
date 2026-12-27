//! The things in a mission that move or change: doors, generators and the lift.

use bevy::prelude::*;
use prodigon_sim::{
    arena::Arena,
    base::{Base, Station},
    mission::Mission,
};

use super::ArenaRoot;
use crate::{
    palette,
    render::{
        RetroMaterial, RetroParams,
        geometry::{MeshBuilder, ring, unit_cube},
        textures::{Tex, Textures},
    },
};

#[derive(Component)]
pub struct DoorSlab(usize);

/// A lamp on a door that shows it is locked.
#[derive(Component)]
pub struct DoorLamp(usize);

/// The glowing core of one generator.
#[derive(Component)]
pub struct Core(usize);

#[derive(Component)]
pub struct LiftRing;

/// The key to the locked way, until it is taken.
#[derive(Component)]
pub struct IronKey;

/// The core to be carried out, while it is not in hand.
#[derive(Component)]
pub struct Prize;

/// The bit of the drill, which turns while it works.
#[derive(Component)]
pub struct Bit;

fn shade(_: Vec3, n: Vec3) -> [f32; 4] {
    let k = 0.45 + 0.35 * n.y.abs() + 0.2 * n.z.abs();
    [k, k * 0.95, k * 0.9, 0.0]
}

/// Puts the movable things of a mission into a newly built level.
pub fn furnish(
    mut commands: Commands,
    roots: Query<Entity, Added<ArenaRoot>>,
    arena: Res<Arena>,
    mission: Option<Res<Mission>>,
    base: Option<Res<Base>>,
    textures: Res<Textures>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
) {
    let Ok(root) = roots.single() else { return };
    let lamp = materials.add(RetroMaterial {
        params: RetroParams {
            glow: glow(palette::SULFUR, 0.7),
            ..default()
        },
        texture: textures.get(Tex::Flat),
    });
    // Gold, lit from within so it reads in a dark room.
    let brass = materials.add(RetroMaterial {
        params: RetroParams {
            tint: (super::linear(palette::GOLD) * 1.2).extend(1.0),
            glow: glow(palette::GOLD, 0.25),
            ..default()
        },
        texture: textures.get(Tex::Plate),
    });
    let mut material = |tex: Tex| {
        materials.add(RetroMaterial {
            params: RetroParams::default(),
            texture: textures.get(tex),
        })
    };
    let cube = meshes.add(unit_cube());
    for (index, door) in arena.doors.iter().enumerate() {
        let size = door.block.max - door.block.min;
        let centre = (door.block.min + door.block.max) / 2.0;
        let along_x = size.x > size.z;
        // A slab thinner than its tile, banded with iron.
        let thin = if along_x {
            Vec3::new(size.x, size.y, 0.5)
        } else {
            Vec3::new(0.5, size.y, size.z)
        };
        let mut slab = MeshBuilder::default();
        slab.cuboid(-thin / 2.0, thin / 2.0, 1.0, 2.0, shade);
        let mut bands = MeshBuilder::default();
        let tall = door.block.max.y - door.block.min.y;
        for y in [-0.36 * tall, -0.08 * tall, 0.23 * tall] {
            let half = (thin / 2.0 + Vec3::splat(0.06)).with_y(0.16);
            bands.cuboid(Vec3::Y * y - half, Vec3::Y * y + half, 1.0, 1.0, shade);
        }
        let tall = door.block.max.y - door.block.min.y;
        let sunk = tall * door.lift;
        let entity = commands
            .spawn((
                DoorSlab(index),
                Mesh3d(meshes.add(slab.build())),
                MeshMaterial3d(material(Tex::Plate)),
                Transform::from_translation(centre - Vec3::Y * sunk),
                ChildOf(root),
            ))
            .id();
        commands.spawn((
            Mesh3d(meshes.add(bands.build())),
            MeshMaterial3d(material(Tex::Rust)),
            Transform::default(),
            ChildOf(entity),
        ));
        let lamp = if along_x {
            Vec3::new(0.7, 0.18, 0.62)
        } else {
            Vec3::new(0.62, 0.18, 0.7)
        };
        commands.spawn((
            DoorLamp(index),
            Mesh3d(cube.clone()),
            MeshMaterial3d(material(Tex::Flat)),
            Transform::from_xyz(0.0, -1.6, 0.0).with_scale(lamp),
            ChildOf(entity),
        ));
    }

    if base.is_some() {
        for station in Station::ALL {
            let at = station.pos();
            for (tex, centre, size) in station_parts(station) {
                let mut part = MeshBuilder::default();
                part.cuboid(centre - size / 2.0, centre + size / 2.0, 1.0, 1.2, shade);
                commands.spawn((
                    Mesh3d(meshes.add(part.build())),
                    MeshMaterial3d(material(tex)),
                    Transform::from_translation(at),
                    ChildOf(root),
                ));
            }
            // A lamp over each, so that they can be found across the hall.
            commands.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(lamp.clone()),
                Transform::from_translation(at + Vec3::Y * 3.3).with_scale(Vec3::splat(0.22)),
                ChildOf(root),
            ));
        }
        return;
    }

    let Some(mission) = mission else { return };
    for (index, generator) in mission.generators.iter().enumerate() {
        let at = generator.pos;
        let mut body = MeshBuilder::default();
        for (low, high) in [
            (Vec3::new(-0.8, 0.0, -0.8), Vec3::new(0.8, 0.4, 0.8)),
            (Vec3::new(-0.45, 0.4, -0.45), Vec3::new(0.45, 1.1, 0.45)),
            (Vec3::new(-0.75, 1.9, -0.75), Vec3::new(0.75, 2.2, 0.75)),
            (Vec3::new(-0.7, 0.4, -0.7), Vec3::new(-0.55, 1.9, -0.55)),
            (Vec3::new(0.55, 0.4, 0.55), Vec3::new(0.7, 1.9, 0.7)),
            (Vec3::new(0.55, 0.4, -0.7), Vec3::new(0.7, 1.9, -0.55)),
            (Vec3::new(-0.7, 0.4, 0.55), Vec3::new(-0.55, 1.9, 0.7)),
        ] {
            body.cuboid(low, high, 0.5, 1.0, shade);
        }
        commands.spawn((
            Mesh3d(meshes.add(body.build())),
            MeshMaterial3d(material(Tex::Rust)),
            Transform::from_translation(at),
            ChildOf(root),
        ));
        commands.spawn((
            Core(index),
            Mesh3d(cube.clone()),
            MeshMaterial3d(material(Tex::Grime)),
            Transform::from_translation(at + Vec3::Y * 1.5).with_scale(Vec3::splat(0.55)),
            ChildOf(root),
        ));
    }

    if mission.key.is_some() {
        // A bow, a shaft and two teeth, large enough to be seen across a hall.
        let mut key = MeshBuilder::default();
        for (low, high) in [
            (Vec3::new(-0.3, 0.55, -0.14), Vec3::new(0.3, 0.7, 0.14)),
            (Vec3::new(-0.3, 0.15, -0.14), Vec3::new(0.3, 0.3, 0.14)),
            (Vec3::new(-0.3, 0.3, -0.14), Vec3::new(-0.15, 0.55, 0.14)),
            (Vec3::new(0.15, 0.3, -0.14), Vec3::new(0.3, 0.55, 0.14)),
            (Vec3::new(-0.07, -0.7, -0.14), Vec3::new(0.07, 0.15, 0.14)),
            (Vec3::new(0.07, -0.7, -0.14), Vec3::new(0.32, -0.54, 0.14)),
            (Vec3::new(0.07, -0.42, -0.14), Vec3::new(0.24, -0.28, 0.14)),
        ] {
            key.cuboid(low, high, 0.5, 1.0, shade);
        }
        commands.spawn((
            IronKey,
            Mesh3d(meshes.add(key.build())),
            MeshMaterial3d(brass.clone()),
            Transform::default(),
            ChildOf(root),
        ));
    }

    if mission.core.is_some() {
        commands.spawn((
            Prize,
            Mesh3d(cube.clone()),
            MeshMaterial3d(lamp.clone()),
            Transform::default(),
            ChildOf(root),
        ));
    }
    if let Some(drill) = mission.drill {
        let mut frame = MeshBuilder::default();
        for x in [-1.1, 1.1] {
            for z in [-1.1, 1.1] {
                let foot = Vec3::new(x, 0.0, z);
                let half = Vec3::new(0.14, 0.0, 0.14);
                frame.cuboid(foot - half, foot + half + Vec3::Y * 3.0, 0.5, 1.0, shade);
            }
        }
        frame.cuboid(
            Vec3::new(-1.3, 2.7, -1.3),
            Vec3::new(1.3, 3.1, 1.3),
            1.0,
            1.2,
            shade,
        );
        commands.spawn((
            Mesh3d(meshes.add(frame.build())),
            MeshMaterial3d(material(Tex::Rust)),
            Transform::from_translation(drill.pos),
            ChildOf(root),
        ));
        let mut bit = MeshBuilder::default();
        for (half, low, high) in [(0.5, 1.6, 2.7), (0.32, 0.9, 1.6), (0.14, 0.0, 0.9)] {
            bit.cuboid(
                Vec3::new(-half, low, -half),
                Vec3::new(half, high, half),
                0.5,
                1.0,
                shade,
            );
        }
        commands.spawn((
            Bit,
            Mesh3d(meshes.add(bit.build())),
            MeshMaterial3d(material(Tex::Plate)),
            Transform::from_translation(drill.pos),
            ChildOf(root),
        ));
    }

    // The way out: an iron plate with a ring that wakes when the work is done.
    let lift = arena.terminal;
    let mut plate = MeshBuilder::default();
    plate.cuboid(
        Vec3::new(-2.0, 0.0, -2.0),
        Vec3::new(2.0, 0.08, 2.0),
        1.0,
        2.0,
        shade,
    );
    for x in [-2.0, 2.0] {
        for z in [-2.0, 2.0] {
            plate.cuboid(
                Vec3::new(x - 0.12, 0.0, z - 0.12),
                Vec3::new(x + 0.12, 3.2, z + 0.12),
                0.5,
                1.0,
                shade,
            );
        }
    }
    commands.spawn((
        Mesh3d(meshes.add(plate.build())),
        MeshMaterial3d(material(Tex::Grate)),
        Transform::from_translation(lift),
        ChildOf(root),
    ));
    commands.spawn((
        LiftRing,
        Mesh3d(meshes.add(ring(0.78))),
        MeshMaterial3d(material(Tex::Flat)),
        Transform::from_translation(lift + Vec3::Y * 0.1).with_scale(Vec3::splat(1.8)),
        ChildOf(root),
    ));
}

/// The boxes a station is built from, around its floor spot.
fn station_parts(station: Station) -> Vec<(Tex, Vec3, Vec3)> {
    let part = |tex, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32| {
        (tex, Vec3::new(x, y, z), Vec3::new(w, h, d))
    };
    use Tex::{Crate, Grate, Grime, Plate, Rust, Slag};
    match station {
        Station::Table => vec![
            part(Rust, 0.0, 0.4, 0.0, 0.5, 0.8, 0.5),
            part(Plate, 0.0, 0.88, 0.0, 2.6, 0.16, 1.6),
            part(Grate, 0.0, 0.98, 0.0, 2.2, 0.04, 1.2),
            part(Slag, 0.5, 1.03, 0.2, 0.2, 0.06, 0.2),
            part(Slag, -0.7, 1.03, -0.25, 0.2, 0.06, 0.2),
        ],
        // The racks against the west wall; the guns hang on them.
        Station::Armory => vec![
            part(Plate, -2.6, 1.8, 0.0, 0.2, 3.4, 9.0),
            part(Rust, -2.45, 0.9, 0.0, 0.3, 0.12, 9.0),
            part(Rust, -2.45, 1.8, 0.0, 0.3, 0.12, 9.0),
            part(Rust, -2.45, 2.7, 0.0, 0.3, 0.12, 9.0),
        ],
        Station::Workbench => vec![
            part(Crate, -1.4, 0.45, 0.0, 1.0, 0.9, 2.6),
            part(Plate, -1.4, 0.98, 0.0, 1.2, 0.16, 2.8),
            part(Rust, -1.5, 1.25, -0.7, 0.5, 0.4, 0.8),
            part(Grime, -1.3, 1.15, 0.6, 0.2, 0.2, 0.7),
        ],
        Station::Quartermaster => vec![
            part(Crate, 0.0, 0.55, 1.4, 3.2, 1.1, 0.8),
            part(Crate, -1.9, 0.6, 1.8, 0.9, 1.2, 0.9),
            part(Crate, 1.9, 0.45, 1.8, 0.9, 0.9, 0.9),
            part(Plate, 0.0, 1.14, 1.4, 3.4, 0.08, 1.0),
        ],
        Station::Range => vec![
            part(Rust, -2.0, 0.55, -3.0, 0.2, 1.1, 0.2),
            part(Rust, -2.0, 0.55, 0.0, 0.2, 1.1, 0.2),
            part(Rust, -2.0, 0.55, -6.0, 0.2, 1.1, 0.2),
            part(Plate, -2.0, 1.1, -3.0, 0.16, 0.16, 6.2),
            part(Grime, 0.0, 0.5, 0.0, 0.8, 1.0, 0.8),
        ],
        Station::Pit => vec![
            part(Grate, 0.0, 0.05, 0.0, 3.0, 0.1, 3.0),
            part(Rust, -1.6, 0.25, 0.0, 0.2, 0.5, 3.4),
            part(Rust, 1.6, 0.25, 0.0, 0.2, 0.5, 3.4),
            part(Rust, 0.0, 0.25, -1.6, 3.4, 0.5, 0.2),
            part(Rust, 0.0, 0.25, 1.6, 3.4, 0.5, 0.2),
        ],
        Station::Lift => vec![
            part(Grate, 0.0, 0.04, 0.0, 4.0, 0.08, 4.0),
            part(Rust, -2.0, 1.6, -2.0, 0.24, 3.2, 0.24),
            part(Rust, 2.0, 1.6, -2.0, 0.24, 3.2, 0.24),
            part(Rust, -2.0, 1.6, 2.0, 0.24, 3.2, 0.24),
            part(Rust, 2.0, 1.6, 2.0, 0.24, 3.2, 0.24),
            part(Plate, 0.0, 3.3, -2.0, 4.3, 0.2, 0.24),
        ],
        Station::Trophies => vec![
            part(Plate, -1.4, 0.6, -0.8, 0.9, 1.2, 0.9),
            part(Plate, 0.0, 0.8, -0.8, 0.9, 1.6, 0.9),
            part(Plate, 1.4, 0.6, -0.8, 0.9, 1.2, 0.9),
            part(Grime, -1.4, 1.5, -0.8, 0.5, 0.6, 0.5),
            part(Rust, 0.0, 1.9, -0.8, 0.6, 0.6, 0.6),
            part(Grime, 1.4, 1.5, -0.8, 0.4, 0.6, 0.4),
        ],
    }
}

fn glow(color: palette::Rgb, strength: f32) -> Vec4 {
    (super::linear(color) * strength).extend(0.0)
}

/// Slides doors, lights lamps and wakes generators and the lift.
#[allow(clippy::too_many_arguments)]
pub fn animate(
    time: Res<Time>,
    arena: Res<Arena>,
    mission: Option<Res<Mission>>,
    mut doors: Query<(&DoorSlab, &mut Transform)>,
    lamps: Query<(&DoorLamp, &MeshMaterial3d<RetroMaterial>)>,
    cores: Query<(&Core, &MeshMaterial3d<RetroMaterial>)>,
    lifts: Query<&MeshMaterial3d<RetroMaterial>, With<LiftRing>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
    mut prizes: Query<(&mut Transform, &mut Visibility), (With<Prize>, Without<DoorSlab>)>,
    mut bits: Query<&mut Transform, (With<Bit>, Without<DoorSlab>, Without<Prize>)>,
    mut keys: Query<
        (&mut Transform, &mut Visibility),
        (
            With<IronKey>,
            Without<DoorSlab>,
            Without<Prize>,
            Without<Bit>,
        ),
    >,
) {
    for (slab, mut transform) in &mut doors {
        let Some(door) = arena.doors.get(slab.0) else {
            continue;
        };
        // Drawn exactly where the simulation has it, so what looks solid is.
        let tall = door.block.max.y - door.block.min.y;
        transform.translation.y = door.block.min.y + tall * (0.5 - door.lift);
    }
    let t = time.elapsed_secs();
    let mut set = |handle: &Handle<RetroMaterial>, tint: f32, value: Vec4| {
        let changed = materials
            .get(handle)
            .is_some_and(|m| m.params.glow != value || m.params.tint.x != tint);
        if changed && let Some(mut material) = materials.get_mut(handle) {
            material.params.glow = value;
            material.params.tint = Vec3::splat(tint).extend(1.0);
        }
    };
    for (lamp, material) in &lamps {
        if arena.doors.get(lamp.0).is_some_and(|d| d.keyed) {
            set(&material.0, 0.1, glow(palette::GOLD, 0.6));
        } else if arena.doors.get(lamp.0).is_some_and(|d| d.locked) {
            set(&material.0, 1.0, glow(palette::BLOOD, 0.9));
        } else {
            set(&material.0, 0.3, glow(palette::COPPER, 0.15));
        }
    }
    let Some(mission) = mission else { return };
    for (mut transform, mut visibility) in &mut prizes {
        match mission.core {
            Some(at) => {
                *transform = Transform::from_translation(at + Vec3::Y * 0.9)
                    .with_rotation(Quat::from_rotation_y(t * 1.6))
                    .with_scale(Vec3::splat(0.4));
                *visibility = Visibility::Inherited;
            }
            None => *visibility = Visibility::Hidden,
        }
    }
    for (mut transform, mut visibility) in &mut keys {
        match mission.key {
            Some(at) => {
                let bob = (t * 2.4).sin() * 0.12;
                *transform = Transform::from_translation(at + Vec3::Y * (1.6 + bob))
                    .with_rotation(Quat::from_rotation_y(t * 2.0));
                *visibility = Visibility::Inherited;
            }
            None => *visibility = Visibility::Hidden,
        }
    }
    if mission.drill.is_some_and(|d| d.running && d.progress < 1.0) {
        for mut transform in &mut bits {
            transform.rotate_y(time.delta_secs() * 9.0);
        }
    }
    let blink = if (t * 2.5).fract() < 0.6 { 1.0 } else { 0.35 };
    for (core, material) in &cores {
        match mission.generators.get(core.0) {
            Some(g) if g.lit => set(&material.0, 1.3, glow(palette::SULFUR, 0.8)),
            Some(_) => set(&material.0, 0.3, glow(palette::COPPER, 0.35 * blink)),
            None => {}
        }
    }
    for material in &lifts {
        if mission.complete {
            set(&material.0, 1.2, glow(palette::SULFUR, 0.7 * blink));
        } else {
            set(&material.0, 0.25, Vec4::ZERO);
        }
    }
}
