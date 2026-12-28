//! The machine a level is growing inside of: gears, pistons, chains, fans,
//! swelling walls and watching eyes, with the things people left behind. It
//! runs, quickens while its room is being fought over and goes still once the
//! room is taken.

use bevy::prelude::*;
use prodigon_sim::{
    arena::{
        Arena,
        tiles::{TILE, Tile},
    },
    mission::{FightState, Mission},
    player::Player,
    region::Region,
};

use super::ArenaRoot;
use crate::{
    palette,
    render::{
        RetroMaterial, RetroParams,
        geometry::MeshBuilder,
        textures::{Tex, Textures},
    },
};

/// One sort of moving or lifeless thing on a wall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Gear,
    Piston,
    Chain,
    Fan,
    /// A patch of wall that breathes.
    Bulge,
    /// Black Iron grown through the stone.
    Vein,
    /// A lens that follows whoever is near.
    Eye,
    /// A cot and the days scratched over it.
    Camp,
}

/// What each region's walls are made of, in the order they are hung.
fn kinds(region: Region) -> [Kind; 6] {
    use Kind::*;
    match region {
        Region::Foundry => [Gear, Piston, Vein, Chain, Eye, Camp],
        Region::Pumpworks => [Fan, Piston, Bulge, Gear, Vein, Camp],
        Region::ColdStore => [Chain, Fan, Chain, Vein, Eye, Camp],
        Region::Undercroft => [Bulge, Vein, Eye, Chain, Bulge, Camp],
        Region::Cathedral => [Chain, Eye, Camp, Vein, Chain, Eye],
        Region::AshFields => [Vein, Chain, Gear, Camp, Piston, Vein],
        Region::Hospital => [Camp, Bulge, Camp, Eye, Chain, Vein],
    }
}

/// Something on a wall of one room.
#[derive(Component)]
pub struct Scenery {
    kind: Kind,
    room: usize,
    /// Where it rests.
    base: Transform,
    /// Out from the wall.
    normal: Vec3,
    /// Its own running time, which stops with it.
    clock: f32,
}

/// Parts of one thing as boxes about its own middle, x across the wall and z
/// out from it.
fn parts(kind: Kind) -> Vec<(Tex, Vec3, Vec3)> {
    let v = Vec3::new;
    match kind {
        Kind::Gear => {
            let mut parts = vec![(Tex::Rust, v(0.0, 0.0, 0.1), v(1.1, 1.1, 0.16))];
            for (x, y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                parts.push((Tex::Rust, v(x * 0.68, y * 0.68, 0.1), v(0.3, 0.3, 0.14)));
            }
            parts.push((Tex::Plate, v(0.0, 0.0, 0.2), v(0.34, 0.34, 0.12)));
            parts
        }
        Kind::Piston => vec![
            (Tex::Plate, v(0.0, 0.0, 0.2), v(0.5, 1.2, 0.4)),
            (Tex::Grime, v(0.0, -0.85, 0.2), v(0.22, 0.7, 0.22)),
            (Tex::Rust, v(0.0, -1.3, 0.2), v(0.62, 0.22, 0.44)),
        ],
        Kind::Chain => (0..9)
            .map(|i| {
                let turned = i % 2 == 0;
                let size = if turned {
                    v(0.18, 0.28, 0.05)
                } else {
                    v(0.05, 0.28, 0.18)
                };
                (Tex::Rust, v(0.0, -(i as f32) * 0.24, 0.3), size)
            })
            .chain([(Tex::Grate, v(0.0, -2.35, 0.3), v(0.5, 0.45, 0.4))])
            .collect(),
        Kind::Fan => vec![
            (Tex::Rust, v(0.0, 0.0, 0.12), v(1.5, 0.22, 0.05)),
            (Tex::Rust, v(0.0, 0.0, 0.14), v(0.22, 1.5, 0.05)),
            (Tex::Plate, v(0.0, 0.0, 0.18), v(0.3, 0.3, 0.1)),
        ],
        Kind::Bulge => vec![
            (Tex::Moss, v(0.0, 0.0, 0.06), v(1.3, 1.5, 0.12)),
            (Tex::Moss, v(0.1, -0.1, 0.14), v(0.7, 0.8, 0.12)),
        ],
        Kind::Vein => vec![
            (Tex::Murk, v(0.0, 0.0, 0.04), v(0.16, 2.6, 0.08)),
            (Tex::Murk, v(0.3, 0.5, 0.04), v(0.6, 0.11, 0.07)),
            (Tex::Murk, v(-0.35, -0.2, 0.04), v(0.7, 0.09, 0.07)),
            (Tex::Murk, v(-0.66, 0.15, 0.04), v(0.09, 0.7, 0.06)),
            (Tex::Murk, v(0.58, 0.9, 0.04), v(0.08, 0.8, 0.06)),
        ],
        Kind::Eye => vec![
            (Tex::Plate, v(0.0, 0.0, 0.1), v(0.46, 0.46, 0.2)),
            (Tex::Flat, v(0.0, 0.0, 0.24), v(0.16, 0.16, 0.1)),
        ],
        Kind::Camp => vec![
            (Tex::Crate, v(0.0, -1.3, 0.45), v(1.7, 0.24, 0.8)),
            (Tex::Grime, v(-0.55, -1.12, 0.45), v(0.4, 0.14, 0.6)),
            (Tex::Flat, v(-0.3, 0.2, 0.02), v(0.04, 0.4, 0.02)),
            (Tex::Flat, v(-0.15, 0.2, 0.02), v(0.04, 0.4, 0.02)),
            (Tex::Flat, v(0.0, 0.2, 0.02), v(0.04, 0.4, 0.02)),
            (Tex::Flat, v(0.15, 0.2, 0.02), v(0.04, 0.4, 0.02)),
            (Tex::Flat, v(-0.07, 0.2, 0.03), v(0.6, 0.04, 0.02)),
        ],
    }
}

/// Bare stretches of a room's walls: a spot on the wall face and the way out.
fn faces(arena: &Arena, room: usize) -> Vec<(Vec3, Vec3)> {
    let placed = &arena.rooms[room];
    let full = |at: Vec3| {
        let low = arena.min - Vec2::splat(TILE);
        let cell = ((at.xz() - low) / TILE).floor();
        arena
            .map
            .get(cell.y as usize)
            .and_then(|row| row.get(cell.x as usize))
            .is_none_or(Tile::full)
    };
    let mut faces = Vec::new();
    let mut x = placed.min.x + TILE / 2.0;
    while x < placed.max.x {
        let mut z = placed.min.y + TILE / 2.0;
        while z < placed.max.y {
            let at = Vec3::new(x, placed.floor, z);
            if !full(at) {
                for side in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                    if full(at + side * TILE) {
                        faces.push((at + side * (TILE / 2.0), -side));
                    }
                }
            }
            z += TILE;
        }
        x += TILE;
    }
    faces
}

/// The one material for a surface, made the first time it is asked for.
fn skin(
    tex: Tex,
    made: &mut Vec<(Tex, Handle<RetroMaterial>)>,
    textures: &Textures,
    materials: &mut Assets<RetroMaterial>,
) -> Handle<RetroMaterial> {
    if let Some((_, handle)) = made.iter().find(|s| s.0 == tex) {
        return handle.clone();
    }
    let handle = materials.add(RetroMaterial {
        params: RetroParams::default(),
        texture: textures.get(tex),
    });
    made.push((tex, handle.clone()));
    handle
}

/// Hangs the walls of a newly built mission.
pub fn hang(
    mut commands: Commands,
    roots: Query<Entity, Added<ArenaRoot>>,
    arena: Res<Arena>,
    mission: Option<Res<Mission>>,
    textures: Res<Textures>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
) {
    let (Ok(root), Some(mission)) = (roots.single(), mission) else {
        return;
    };
    let shade = |_: Vec3, n: Vec3| {
        let k = 0.3 + 0.25 * n.y.abs() + 0.15 * n.z.abs();
        [k, k * 0.95, k * 0.9, 0.0]
    };
    let mut skins: Vec<(Tex, Handle<RetroMaterial>)> = Vec::new();
    // The eye's lens burns in the dark.
    let lens = materials.add(RetroMaterial {
        params: RetroParams {
            tint: (super::linear(palette::BLOOD) * 1.6).extend(1.0),
            glow: super::linear(palette::BLOOD).extend(0.8),
            ..default()
        },
        texture: textures.get(Tex::Flat),
    });
    let region = mission.config.region;
    let mut made: Vec<(Kind, Vec<(Tex, Handle<Mesh>)>)> = Vec::new();
    for (room, placed) in arena.rooms.iter().enumerate() {
        let mut spots = faces(&arena, room);
        // The same level is always hung the same way.
        let mut rng = fastrand::Rng::with_seed(mission.config.seed ^ room as u64);
        rng.shuffle(&mut spots);
        let tall = placed.ceil - placed.floor;
        let count = (spots.len() / 6).min(14);
        let mut taken: Vec<Vec3> = Vec::new();
        for (spot, normal) in spots {
            if taken.len() >= count {
                break;
            }
            if taken.iter().any(|t| t.distance(spot) < 5.0) {
                continue;
            }
            let kind = kinds(region)[taken.len() % 6];
            taken.push(spot);
            let high = match kind {
                Kind::Camp => 1.6,
                Kind::Piston | Kind::Chain => (tall - 0.4).min(3.8),
                Kind::Eye => 3.2,
                _ => (1.8 + rng.f32() * 2.5).min(tall - 1.6),
            };
            let base = Transform::from_translation(spot + Vec3::Y * high)
                .with_rotation(Quat::from_rotation_y(normal.x.atan2(normal.z)));
            let meshes_of = match made.iter().position(|m| m.0 == kind) {
                Some(i) => i,
                None => {
                    // One mesh to a texture: a thing moves as a whole, and
                    // every entity more is another draw.
                    let mut joined: Vec<(Tex, MeshBuilder)> = Vec::new();
                    for (tex, centre, size) in parts(kind) {
                        let i = joined.iter().position(|j| j.0 == tex).unwrap_or_else(|| {
                            joined.push((tex, MeshBuilder::default()));
                            joined.len() - 1
                        });
                        let (low, high) = (centre - size / 2.0, centre + size / 2.0);
                        joined[i].1.cuboid(low, high, 1.0, 1.0, shade);
                    }
                    let built = joined
                        .into_iter()
                        .map(|(tex, part)| (tex, meshes.add(part.build())))
                        .collect();
                    made.push((kind, built));
                    made.len() - 1
                }
            };
            let thing = commands
                .spawn((
                    Scenery {
                        kind,
                        room,
                        base,
                        normal,
                        clock: rng.f32() * 10.0,
                    },
                    base,
                    Visibility::default(),
                    ChildOf(root),
                ))
                .id();
            for (tex, mesh) in &made[meshes_of].1 {
                let material = if kind == Kind::Eye && *tex == Tex::Flat {
                    lens.clone()
                } else {
                    skin(*tex, &mut skins, &textures, &mut materials)
                };
                commands.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material),
                    Transform::default(),
                    ChildOf(thing),
                ));
            }
        }
    }
}

/// How far off wall pieces are still drawn, in metres. Past this they are
/// specks in the dark.
const SIGHT: f32 = 55.0;

/// Keeps the machine running, faster in a fight and not at all once it is won.
pub fn work(
    time: Res<Time>,
    mission: Option<Res<Mission>>,
    player: Res<Player>,
    mut things: Query<(&mut Scenery, &mut Transform, &mut Visibility)>,
) {
    let Some(mission) = mission else { return };
    for (mut thing, mut transform, mut visibility) in &mut things {
        let near = thing.base.translation.distance_squared(player.pos) < SIGHT * SIGHT;
        visibility.set_if_neq(if near {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !near {
            continue;
        }
        let pace = match mission.fight_in(thing.room) {
            Some(i) => match mission.encounters[i].state {
                FightState::Dormant => 1.0,
                FightState::Active => 2.6,
                FightState::Done => 0.0,
            },
            None => 1.0,
        };
        if pace == 0.0 {
            continue;
        }
        thing.clock += time.delta_secs() * pace;
        let t = thing.clock;
        let mut next = thing.base;
        match thing.kind {
            // Stepped, like everything else that moves here.
            Kind::Gear => next.rotate_local_z((t * 6.0).floor() / 6.0),
            Kind::Fan => next.rotate_local_z((t * 40.0).floor() / 5.0),
            Kind::Piston => {
                let stroke = (t * 1.3).fract();
                let drop = if stroke < 0.7 {
                    stroke
                } else {
                    2.33 * (1.0 - stroke)
                };
                next.translation.y -= drop * 0.7;
            }
            Kind::Chain => next.rotate_local_z((t * 1.1).sin() * 0.07),
            Kind::Bulge => {
                let breath = 1.0 + 0.5 * (t * 1.4).sin().max(0.0);
                next.scale = Vec3::new(1.0, 1.0, breath);
            }
            Kind::Eye => {
                let toward = player.pos + Vec3::Y * 1.6 - next.translation;
                if toward.length() < 16.0 && toward.dot(thing.normal) > 0.0 {
                    next.look_to(-toward.normalize_or_zero(), Vec3::Y);
                }
            }
            Kind::Vein | Kind::Camp => continue,
        }
        *transform = next;
    }
}
