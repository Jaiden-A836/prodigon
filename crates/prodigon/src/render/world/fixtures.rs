//! The things in a mission that move or change: doors, generators and the lift.

use bevy::prelude::*;
use prodigon_sim::arena::{BlockKind, Lift};
use prodigon_sim::{
    arena::Arena,
    base::{self, Base, Station},
    mission::Mission,
    side::SideKind,
    surprise::SurpriseKind,
};

use super::ArenaRoot;
use crate::{
    palette,
    render::{
        RetroMaterial, RetroParams,
        geometry::{MeshBuilder, unit_cube},
        textures::{Tex, Textures},
    },
};

/// Something one of the optional jobs is done at.
#[derive(Component)]
pub struct SideThing {
    row: usize,
    spot: Vec3,
}

/// A dead Vanguard's cache.
#[derive(Component)]
pub struct CacheThing;

/// The moving plate of one of the arena's lifts.
#[derive(Component)]
pub struct LiftPlate(usize);

/// The centre of a lift's plate, which sits just under what is stood on.
fn lift_at(lift: &Lift) -> Vec3 {
    let c = (lift.block.min + lift.block.max) / 2.0;
    Vec3::new(c.x, lift.block.max.y - 0.15, c.z)
}

#[derive(Component)]
pub struct DoorSlab(usize);

/// A lamp on a door that shows it is locked.
#[derive(Component)]
pub struct DoorLamp(usize);

/// The glowing core of one generator.
#[derive(Component)]
pub struct Core(usize);

/// The sheet of light in a slipgate at a spot.
#[derive(Component)]
pub struct Portal(Vec3);

const PORTAL_WIDTH: f32 = 3.5;
const PORTAL_HEIGHT: f32 = 4.0;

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
    // The slipgate's sheet: molten light that will not hold still.
    let portal = materials.add(RetroMaterial {
        params: RetroParams {
            tint: Vec4::new(1.2, 0.9, 0.55, 1.0),
            warp: 2.5,
            glow: glow(palette::SULFUR, 0.35),
            ..default()
        },
        texture: textures.get(Tex::Slag),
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
    // Matching pieces share a material; what changes its look needs its own.
    let mut made: Vec<(Tex, Handle<RetroMaterial>)> = Vec::new();
    let mut material = |tex: Tex, own: bool| {
        let shared = made.iter().find(|m| m.0 == tex && !own);
        if let Some((_, handle)) = shared {
            return handle.clone();
        }
        let handle = materials.add(RetroMaterial {
            params: RetroParams::default(),
            texture: textures.get(tex),
        });
        if !own {
            made.push((tex, handle.clone()));
        }
        handle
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
        // A closet's front passes for wall until it moves.
        if door.closet.is_some() {
            commands.spawn((
                DoorSlab(index),
                Mesh3d(meshes.add(slab.build())),
                MeshMaterial3d(material(
                    super::theme::of(arena.name).texture(BlockKind::Wall),
                    false,
                )),
                Transform::from_translation(centre),
                ChildOf(root),
            ));
            continue;
        }
        let tall = door.block.max.y - door.block.min.y;
        let raised = tall * door.lift;
        let entity = commands
            .spawn((
                DoorSlab(index),
                Mesh3d(meshes.add(slab.build())),
                MeshMaterial3d(material(Tex::Plate, false)),
                Transform::from_translation(centre + Vec3::Y * raised),
                ChildOf(root),
            ))
            .id();
        commands.spawn((
            Mesh3d(meshes.add(bands.build())),
            MeshMaterial3d(material(Tex::Rust, false)),
            Transform::default(),
            ChildOf(entity),
        ));
        // Proud of the iron bands, so that no two faces share a plane.
        let lamp = if along_x {
            Vec3::new(0.7, 0.18, 0.72)
        } else {
            Vec3::new(0.72, 0.18, 0.7)
        };
        commands.spawn((
            DoorLamp(index),
            Mesh3d(cube.clone()),
            MeshMaterial3d(material(Tex::Flat, true)),
            Transform::from_xyz(0.0, -1.35, 0.0).with_scale(lamp),
            ChildOf(entity),
        ));
    }

    for (index, lift) in arena.lifts.iter().enumerate() {
        let size = lift.block.max - lift.block.min;
        let mut plate = MeshBuilder::default();
        let half = Vec3::new(size.x / 2.0, 0.15, size.z / 2.0);
        plate.cuboid(-half, half, 1.0, 1.0, shade);
        commands.spawn((
            LiftPlate(index),
            Mesh3d(meshes.add(plate.build())),
            MeshMaterial3d(material(Tex::Grate, false)),
            Transform::from_translation(lift_at(lift)),
            ChildOf(root),
        ));
    }
    for &pad in &arena.pads {
        for (tex, size, high) in [(Tex::Rust, 1.9, 0.08), (Tex::Slag, 1.1, 0.12)] {
            let mut plate = MeshBuilder::default();
            let half = Vec3::new(size / 2.0, high / 2.0, size / 2.0);
            plate.cuboid(-half, half, 1.0, 1.0, shade);
            commands.spawn((
                Mesh3d(meshes.add(plate.build())),
                MeshMaterial3d(material(tex, false)),
                Transform::from_translation(pad + Vec3::Y * high / 2.0),
                ChildOf(root),
            ));
        }
    }

    // The things the optional work is done at, kept in step with what is left.
    for (row, side) in mission.iter().flat_map(|m| m.sides.iter().enumerate()) {
        for &spot in &side.spots {
            let (size, tex) = match side.kind {
                SideKind::Rescue => (Vec3::new(1.2, 2.0, 1.2), Tex::Grate),
                SideKind::Relay => (Vec3::new(0.5, 2.6, 0.5), Tex::Console),
                SideKind::Vault => (Vec3::new(1.4, 1.6, 0.8), Tex::Plate),
                SideKind::LostGear => (Vec3::new(0.8, 0.45, 0.6), Tex::Crate),
                _ => (Vec3::new(0.3, 0.1, 0.45), Tex::Hazard),
            };
            let mut thing = MeshBuilder::default();
            thing.cuboid(-size / 2.0, size / 2.0, 1.0, 1.0, shade);
            commands.spawn((
                SideThing { row, spot },
                Mesh3d(meshes.add(thing.build())),
                MeshMaterial3d(material(tex, false)),
                Transform::from_translation(spot + Vec3::Y * size.y / 2.0),
                ChildOf(root),
            ));
        }
    }

    // A cache is gone once it is picked up.
    let cache = mission.as_ref().and_then(|m| m.surprise);
    if let Some(cache) = cache.filter(|s| s.kind == SurpriseKind::Cache) {
        let size = Vec3::new(0.9, 0.6, 0.7);
        let mut thing = MeshBuilder::default();
        thing.cuboid(-size / 2.0, size / 2.0, 1.0, 1.0, shade);
        commands.spawn((
            CacheThing,
            Mesh3d(meshes.add(thing.build())),
            MeshMaterial3d(material(Tex::Hazard, false)),
            Transform::from_translation(cache.spot + Vec3::Y * size.y / 2.0),
            ChildOf(root),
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
                    MeshMaterial3d(material(tex, false)),
                    Transform::from_translation(at),
                    ChildOf(root),
                ));
            }
        }
        for (mesh, texture) in gate_frame() {
            commands.spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material(texture, false)),
                Transform::from_translation(Station::Gate.pos()),
                ChildOf(root),
            ));
        }
        spawn_portal(&mut commands, root, &cube, portal, Station::Gate.pos());
        for (tex, centre, size) in vault_parts() {
            let mut part = MeshBuilder::default();
            part.cuboid(centre - size / 2.0, centre + size / 2.0, 1.0, 1.2, shade);
            commands.spawn((
                Mesh3d(meshes.add(part.build())),
                MeshMaterial3d(material(tex, false)),
                Transform::default(),
                ChildOf(root),
            ));
        }
        // What glows: the fluid in the tanks, the heart of the relay and the
        // arrows that lead a newcomer from the vault to the war table.
        let mut shine = |colour, strength| {
            materials.add(RetroMaterial {
                params: RetroParams {
                    tint: Vec4::new(0.25, 0.25, 0.25, 1.0),
                    glow: glow(colour, strength),
                    ..default()
                },
                texture: textures.get(Tex::Flat),
            })
        };
        let fluid = shine(palette::COPPER, 0.32);
        let heart = shine(palette::SULFUR, 0.45);
        let arrow = shine(palette::COPPER, 0.6);
        for &(x, z) in &base::PODS {
            commands.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(fluid.clone()),
                Transform::from_xyz(x, 1.55, z).with_scale(Vec3::new(1.0, 1.9, 1.0)),
                ChildOf(root),
            ));
        }
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(heart),
            Transform::from_xyz(base::RELAY.0, 2.4, base::RELAY.1)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4))
                .with_scale(Vec3::new(0.5, 0.8, 0.5)),
            ChildOf(root),
        ));
        // Chevrons pointing south, up the hall.
        for z in [-18.6, -16.8, -15.0, -13.2, -11.4, -6.6, -4.8, -3.0, -1.2] {
            for side in [-1.0, 1.0] {
                commands.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(arrow.clone()),
                    Transform::from_xyz(side * 0.24, 0.015, z)
                        .with_rotation(Quat::from_rotation_y(side * 0.65))
                        .with_scale(Vec3::new(0.68, 0.02, 0.16)),
                    ChildOf(root),
                ));
            }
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
            MeshMaterial3d(material(Tex::Rust, false)),
            Transform::from_translation(at),
            ChildOf(root),
        ));
        commands.spawn((
            Core(index),
            Mesh3d(cube.clone()),
            MeshMaterial3d(material(Tex::Grime, true)),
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
            MeshMaterial3d(material(Tex::Rust, false)),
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
            MeshMaterial3d(material(Tex::Plate, false)),
            Transform::from_translation(drill.pos),
            ChildOf(root),
        ));
    }

    for (mesh, texture) in gate_frame() {
        commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material(texture, false)),
            Transform::from_translation(arena.terminal),
            ChildOf(root),
        ));
    }
    spawn_portal(&mut commands, root, &cube, portal, arena.terminal);
}

/// The arch of a slipgate, facing along Z: stone steps, two iron-shod
/// pillars, a heavy lintel and a pair of horns.
fn gate_frame() -> [(Mesh, Tex); 3] {
    let build = |boxes: &[(Vec3, Vec3)]| {
        let mut mesh = MeshBuilder::default();
        for &(centre, size) in boxes {
            mesh.cuboid(centre - size / 2.0, centre + size / 2.0, 1.0, 1.4, shade);
        }
        mesh.build()
    };
    let v = Vec3::new;
    let mut stone = vec![
        (v(0.0, 0.04, 0.0), v(4.4, 0.08, 2.6)),
        (v(0.0, 4.65, 0.0), v(5.8, 0.9, 1.3)),
    ];
    let mut iron = vec![(v(0.0, 5.25, 0.0), v(2.2, 0.3, 1.5))];
    let mut glow = vec![(v(0.0, 4.65, 0.0), v(0.5, 0.5, 1.36))];
    for side in [-1.0f32, 1.0] {
        stone.push((v(side * 2.35, 2.1, 0.0), v(1.0, 4.2, 1.1)));
        iron.push((v(side * 2.35, 0.3, 0.0), v(1.25, 0.6, 1.35)));
        iron.push((v(side * 2.35, 3.9, 0.0), v(1.2, 0.3, 1.3)));
        iron.push((v(side * 1.8, 2.1, 0.0), v(0.14, 4.0, 0.5)));
        iron.push((v(side * 2.9, 5.4, 0.0), v(0.35, 0.8, 0.35)));
        iron.push((v(side * 3.1, 5.95, 0.0), v(0.22, 0.5, 0.22)));
        glow.push((v(side * 2.35, 2.6, 0.58), v(0.2, 0.2, 0.06)));
        glow.push((v(side * 2.35, 2.6, -0.58), v(0.2, 0.2, 0.06)));
    }
    [
        (build(&stone), Tex::Grime),
        (build(&iron), Tex::Plate),
        (build(&glow), Tex::Slag),
    ]
}

/// The sheet of light in a gate, shown only while it is open.
fn spawn_portal(
    commands: &mut Commands,
    root: Entity,
    cube: &Handle<Mesh>,
    material: Handle<RetroMaterial>,
    at: Vec3,
) {
    commands.spawn((
        Portal(at),
        Mesh3d(cube.clone()),
        MeshMaterial3d(material),
        Transform::from_translation(at + Vec3::Y * PORTAL_HEIGHT / 2.0).with_scale(Vec3::new(
            PORTAL_WIDTH,
            PORTAL_HEIGHT,
            0.08,
        )),
        Visibility::Hidden,
        ChildOf(root),
    ));
}

/// The boxes a station is built from, around its floor spot.
/// The machines of the vault: the raising tanks, the relay and the cables
/// between them, each as a material, a centre and a size.
fn vault_parts() -> Vec<(Tex, Vec3, Vec3)> {
    use Tex::{Console, Grate, Grime, Plate, Rust};
    let mut parts = Vec::new();
    let mut part = |tex, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32| {
        parts.push((tex, Vec3::new(x, y, z), Vec3::new(w, h, d)));
    };
    for &(x, z) in &base::PODS {
        let inward = -x.signum();
        // Foot, hood, four bars round the glass and a console beside it.
        part(Plate, x, 0.3, z, 1.4, 0.6, 1.4);
        part(Plate, x, 2.65, z, 1.4, 0.3, 1.4);
        part(Rust, x, 2.95, z, 0.8, 0.3, 0.8);
        for (dx, dz) in [(-0.6, -0.6), (-0.6, 0.6), (0.6, -0.6), (0.6, 0.6)] {
            part(Rust, x + dx, 1.55, z + dz, 0.14, 1.9, 0.14);
        }
        part(Console, x + inward * 0.72, 0.85, z + 0.35, 0.06, 0.35, 0.45);
        // The shape of someone half made, hanging in the fluid.
        let front = x + inward * 0.51;
        part(Grime, front, 2.14, z, 0.03, 0.26, 0.24);
        part(Grime, front, 1.72, z, 0.03, 0.56, 0.46);
        part(Grime, front, 1.74, z - 0.3, 0.03, 0.5, 0.12);
        part(Grime, front, 1.74, z + 0.3, 0.03, 0.5, 0.12);
        for leg in [-0.12, 0.12] {
            part(Grime, front, 1.1, z + leg, 0.03, 0.7, 0.16);
        }
        // A feed overhead and one along the floor, both back to the relay.
        part(Rust, x * 0.5, 3.2, z, x.abs(), 0.12, 0.12);
        part(Grate, x * 0.5, 0.02, z, x.abs() - 1.4, 0.04, 0.3);
    }
    let (x, z) = base::RELAY;
    part(Plate, x, 0.5, z, 1.6, 1.0, 1.2);
    part(Console, x, 1.25, z + 0.55, 1.0, 0.45, 0.08);
    for side in [-0.65, 0.65] {
        part(Rust, x + side, 2.2, z, 0.22, 2.4, 0.22);
    }
    part(Plate, x, 3.45, z, 1.6, 0.3, 1.2);
    part(Rust, 0.0, 3.25, -20.3, 0.18, 0.18, 5.8);
    parts
}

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
            part(Crate, 0.0, 0.55, 0.4, 3.2, 1.1, 0.8),
            part(Crate, -1.9, 0.6, 0.8, 0.9, 1.2, 0.9),
            part(Crate, 1.9, 0.45, 0.8, 0.9, 0.9, 0.9),
            part(Plate, 0.0, 1.14, 0.4, 3.4, 0.08, 1.0),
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
        // The slipgate is built by [`gate`].
        Station::Gate => Vec::new(),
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
    base: Option<Res<Base>>,
    mut portals: Query<
        (&Portal, &mut Transform, &mut Visibility),
        (
            Without<DoorSlab>,
            Without<Prize>,
            Without<Bit>,
            Without<IronKey>,
        ),
    >,
    mut things: Query<
        (&SideThing, &mut Visibility),
        (
            Without<CacheThing>,
            Without<Portal>,
            Without<Prize>,
            Without<IronKey>,
        ),
    >,
    mut caches: Query<
        &mut Visibility,
        (
            With<CacheThing>,
            Without<SideThing>,
            Without<Portal>,
            Without<Prize>,
            Without<IronKey>,
        ),
    >,
    mut plates: Query<
        (&LiftPlate, &mut Transform),
        (
            Without<DoorSlab>,
            Without<Prize>,
            Without<Bit>,
            Without<Portal>,
        ),
    >,
    mut materials: ResMut<Assets<RetroMaterial>>,
    mut prizes: Query<(&mut Transform, &mut Visibility), (With<Prize>, Without<DoorSlab>)>,
    mut bits: Query<&mut Transform, (With<Bit>, Without<DoorSlab>, Without<Prize>)>,
    mut keys: Query<
        (&mut Transform, &mut Visibility),
        (
            With<IronKey>,
            Without<LiftPlate>,
            Without<DoorSlab>,
            Without<Prize>,
            Without<Bit>,
        ),
    >,
) {
    for (plate, mut transform) in &mut plates {
        if let Some(lift) = arena.lifts.get(plate.0) {
            transform.translation = lift_at(lift);
        }
    }
    let taken = mission
        .as_ref()
        .is_some_and(|m| m.surprise.is_some_and(|s| s.done));
    for mut visibility in &mut caches {
        if taken {
            *visibility = Visibility::Hidden;
        }
    }
    // What has been used or picked up is gone.
    for (thing, mut visibility) in &mut things {
        let left = mission.as_ref().is_some_and(|m| {
            m.sides
                .get(thing.row)
                .is_some_and(|s| s.spots.contains(&thing.spot))
        });
        *visibility = if left {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for (slab, mut transform) in &mut doors {
        let Some(door) = arena.doors.get(slab.0) else {
            continue;
        };
        // Drawn exactly where the simulation has it, so what looks solid is.
        let tall = door.block.max.y - door.block.min.y;
        // Doors rise into the rock above; a closet front drops into the floor.
        let way = if door.closet.is_some() { -1.0 } else { 1.0 };
        transform.translation.y = door.block.min.y + tall * (0.5 + way * door.lift);
    }
    let t = time.elapsed_secs();
    let open = base.is_some_and(|b| b.gate_open) || mission.as_ref().is_some_and(|m| m.complete);
    for (portal, mut transform, mut visibility) in &mut portals {
        // It shudders while it stands open.
        let swell = 1.0 + 0.02 * (t * 9.0).sin();
        transform.translation = portal.0 + Vec3::Y * PORTAL_HEIGHT / 2.0;
        transform.scale = Vec3::new(PORTAL_WIDTH * swell, PORTAL_HEIGHT, 0.08);
        *visibility = if open {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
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
            // Dark enough underneath to read as a lamp, not a blank grey box.
            set(&material.0, 0.1, glow(palette::COPPER, 0.45));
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
}
