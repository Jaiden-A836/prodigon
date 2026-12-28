//! The arena module with lighting baked into its vertices.

mod fixtures;
mod level;
mod scenery;
mod theme;

use bevy::{platform::collections::HashMap, prelude::*};
use prodigon_sim::boss::Ground;
use prodigon_sim::mission::Mission;
use prodigon_sim::world::Condition;
use prodigon_sim::{
    arena::{Arena, BlockKind},
    director::{Director, Mutator},
    player::Player,
};

use super::{
    Mood, RetroMaterial, RetroParams,
    geometry::{Color4, Face, MeshBuilder, cube_shade, ring, unit_cube},
    textures::{Tex, Textures},
};
use crate::{flow::Screen, palette};

const CEILING: f32 = 7.5;
/// The size of a dust mote, and how near the eye one may come.
const MOTE: f32 = 0.012;
const MOTE_NEAR: f32 = 2.5;

/// Everything built for the current module, replaced as a whole.
#[derive(Component)]
struct ArenaRoot;

/// The Core Relay terminal screen.
#[derive(Component)]
struct TerminalScreen;

/// One segment of the power conduit, numbered from the terminal.
#[derive(Component)]
struct Conduit(u32);

#[derive(Component)]
struct Dust(Vec3);

/// Builds and animates the level.
pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    /// Registers level construction and animation.
    fn build(&self, app: &mut App) {
        app.init_resource::<LevelLights>()
            .add_systems(Startup, dust)
            .add_systems(
                Update,
                (
                    (rebuild, (fixtures::furnish, scenery::hang))
                        .chain()
                        .run_if(resource_exists_and_changed::<Arena>),
                    fixtures::animate.run_if(resource_exists::<Arena>),
                    scenery::work.run_if(resource_exists::<Arena>),
                    animate_relay,
                    drift,
                    light_mood,
                ),
            );
    }
}

#[derive(Clone, Copy)]
struct Light {
    pos: Vec3,
    color: Vec3,
    range: f32,
}

/// The lamps of the level as it was built, tinted as the mission has them, for
/// lighting what moves about in it.
#[derive(Resource, Default)]
pub struct LevelLights {
    id: u64,
    lights: Vec<Light>,
}

impl LevelLights {
    /// Which layout these lamps hang in.
    pub fn id(&self) -> u64 {
        self.id
    }
}

fn linear(color: palette::Rgb) -> Vec3 {
    LinearRgba::from(Color::srgb_u8(color[0], color[1], color[2])).to_vec3()
}

/// The light sources baked into a level.
fn lights(arena: &Arena) -> Vec<Light> {
    let theme = theme::of(arena.name);
    let range = if arena.rooms.is_empty() { 17.0 } else { 15.0 };
    let mut lights: Vec<Light> = arena
        .lights
        .iter()
        .map(|l| Light {
            pos: l.pos,
            color: if l.warm { theme.warm } else { theme.cold } * 1.5,
            range,
        })
        .collect();
    lights.push(Light {
        pos: arena.terminal + Vec3::new(0.0, 2.0, 1.2),
        color: linear(palette::SULFUR) * 2.2,
        range: 9.0,
    });
    lights.extend(arena.vents.iter().map(|&v| Light {
        pos: v + Vec3::Y * 0.6,
        color: linear(palette::COPPER) * 1.3,
        range: 6.0,
    }));
    lights
}

/// Approximate light falling on a body standing at a point.
pub fn light_at(level: &LevelLights, arena: &Arena, point: Vec3) -> Vec3 {
    let from = point + Vec3::Y;
    let mut total = Vec3::splat(0.4);
    for light in &level.lights {
        let falloff = (1.0 - from.distance(light.pos) / light.range).max(0.0);
        if falloff > 0.0 && arena.line_of_sight(from, light.pos) {
            total += light.color * falloff * falloff * 0.9;
        }
    }
    total.min(Vec3::splat(1.5))
}

/// How strongly the wall torches reach a surface, for the flickering channel.
fn torchlight(arena: &Arena, from: Vec3, normal: Vec3) -> f32 {
    let mut total = 0.0;
    for torch in &arena.torches {
        let delta = torch.pos + Vec3::Y * 0.2 - from;
        let distance = delta.length();
        let facing = normal.dot(delta / distance.max(0.001));
        let falloff = (1.0 - distance / 7.0).max(0.0);
        if facing > 0.0 {
            total += falloff * falloff * (0.3 + 0.7 * facing);
        }
    }
    f32::min(total, 1.3)
}

/// Static light, hard shadows and short range occlusion for one vertex.
fn bake(arena: &Arena, lights: &[Light], point: Vec3, normal: Vec3) -> Color4 {
    let from = point + normal * 0.06;
    let mut total = Vec3::new(0.11, 0.12, 0.15);
    for light in lights {
        let delta = light.pos - from;
        let distance = delta.length();
        let facing = normal.dot(delta / distance.max(0.001));
        let falloff = (1.0 - distance / light.range).max(0.0);
        if facing <= 0.0 || falloff <= 0.0 {
            continue;
        }
        let visible = if arena.line_of_sight(from, light.pos) {
            1.0
        } else {
            0.15
        };
        total += light.color * (falloff * falloff * (0.35 + 0.65 * facing) * visible);
    }
    let (right, up) = normal.any_orthonormal_pair();
    let blocked = [right, -right, up, -up]
        .into_iter()
        .filter(|&side| {
            Dir3::new(normal + side).is_ok_and(|dir| arena.raycast(from, dir, 1.3).is_some())
        })
        .count();
    total *= 1.0 - 0.13 * blocked as f32;
    [total.x, total.y, total.z, torchlight(arena, from, normal)]
}

/// Boxes placed by their transforms, built into one mesh for each material so
/// that a level's lanterns are a couple of draws and not a thousand.
fn joined(boxes: Vec<(Handle<RetroMaterial>, Transform)>) -> Vec<(Handle<RetroMaterial>, Mesh)> {
    let mut built: Vec<(Handle<RetroMaterial>, MeshBuilder)> = Vec::new();
    for (material, transform) in boxes {
        let i = built
            .iter()
            .position(|b| b.0 == material)
            .unwrap_or_else(|| {
                built.push((material, MeshBuilder::default()));
                built.len() - 1
            });
        let half = transform.scale / 2.0;
        let (low, high) = (transform.translation - half, transform.translation + half);
        built[i].1.cuboid(low, high, 1.0, 1.0, |_, n| cube_shade(n));
    }
    built
        .into_iter()
        .map(|(material, mesh)| (material, mesh.build()))
        .collect()
}

/// Caged lanterns, each hung from the ceiling by an iron chain.
fn lamps(
    lights: &[prodigon_sim::arena::Light],
    ceiling: impl Fn(Vec3) -> f32,
    (pane, iron): &(Handle<RetroMaterial>, Handle<RetroMaterial>),
) -> Vec<(Handle<RetroMaterial>, Transform)> {
    let part = |material: &Handle<RetroMaterial>, at: Vec3, size: Vec3| {
        (
            material.clone(),
            Transform::from_translation(at).with_scale(size),
        )
    };
    lights
        .iter()
        .flat_map(|light| {
            let at = light.pos + Vec3::Y * 0.5;
            let top = ceiling(light.pos);
            // A broad iron hood and foot: what tells a lamp from a spark at
            // the other end of a hall.
            let mut pieces = vec![
                part(pane, at, Vec3::new(0.3, 0.36, 0.3)),
                part(iron, at + Vec3::Y * 0.25, Vec3::new(0.9, 0.14, 0.9)),
                part(iron, at + Vec3::Y * 0.37, Vec3::new(0.56, 0.12, 0.56)),
                part(iron, at - Vec3::Y * 0.25, Vec3::new(0.56, 0.14, 0.56)),
            ];
            for x in [-0.21, 0.21] {
                for z in [-0.21, 0.21] {
                    let post = at + Vec3::new(x, 0.0, z);
                    pieces.push(part(iron, post, Vec3::new(0.1, 0.5, 0.1)));
                }
            }
            // Links turned a quarter to each other read as a chain.
            let mut y = at.y + 0.43;
            let mut turned = false;
            while y < top {
                let size = if turned {
                    Vec3::new(0.12, 0.26, 0.26)
                } else {
                    Vec3::new(0.26, 0.26, 0.12)
                };
                pieces.push(part(iron, Vec3::new(at.x, y + 0.11, at.z), size));
                turned = !turned;
                y += 0.22;
            }
            pieces
        })
        .collect()
}

/// Replaces the level geometry when the layout changes.
fn rebuild(
    mut commands: Commands,
    arena: Res<Arena>,
    textures: Res<Textures>,
    old: Query<Entity, With<ArenaRoot>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
    mut built: Local<Option<u64>>,
    mission: Option<Res<Mission>>,
    mut level_lights: ResMut<LevelLights>,
) {
    // A restart reinserts the same module; keep its baked mesh.
    if *built == Some(arena.id) && !old.is_empty() {
        return;
    }
    *built = Some(arena.id);
    for entity in &old {
        commands.entity(entity).despawn();
    }

    // A sulfur flame behind the bars, not a white block.
    let flame = materials.add(RetroMaterial {
        params: RetroParams {
            tint: Vec4::new(0.9, 0.52, 0.16, 1.0),
            ..default()
        },
        texture: textures.get(Tex::Flat),
    });
    let mut lights = lights(&arena);
    // The state of the region colours every lamp in it.
    let ruler = mission.as_ref().and_then(|m| m.config.ruler);
    let condition = mission.map(|m| m.config.condition).unwrap_or_default();
    let cast = match condition {
        Condition::Blackout => Vec3::splat(0.4),
        Condition::Fog => Vec3::splat(0.75),
        Condition::Ashfall | Condition::Burning => Vec3::new(1.2, 0.8, 0.6),
        Condition::Frozen => Vec3::new(0.7, 0.95, 1.3),
        Condition::Flooded => Vec3::new(0.7, 1.05, 1.0),
        Condition::Gas => Vec3::new(0.8, 1.15, 0.55),
        Condition::Quiet | Condition::Overrun => Vec3::ONE,
    };
    // Some rulers wait with the lamps turned low.
    let gloom = match ruler {
        Some(r) if r.ground == Ground::Dark => 0.45,
        _ => 1.0,
    };
    for light in &mut lights {
        light.color *= cast * gloom;
    }
    *level_lights = LevelLights {
        id: arena.id,
        lights: lights.clone(),
    };
    let lit = |p: Vec3, n: Vec3| bake(&arena, &lights, p, n);
    let molten = materials.add(RetroMaterial {
        params: RetroParams {
            warp: 1.0,
            ..default()
        },
        texture: textures.get(theme::of(arena.name).liquid),
    });
    let watery = materials.add(RetroMaterial {
        params: RetroParams {
            tint: Vec4::new(1.0, 1.25, 1.3, 0.62),
            warp: 1.0,
            ..default()
        },
        texture: textures.get(Tex::Water),
    });
    let rim = materials.add(RetroMaterial {
        params: RetroParams {
            torch: Vec4::W,
            ..default()
        },
        texture: textures.get(Tex::Hazard),
    });
    // Lamp iron is nearly black, to stand out from rust and stone alike.
    let iron = materials.add(RetroMaterial {
        params: RetroParams {
            tint: Vec4::new(0.35, 0.33, 0.32, 1.0),
            ..default()
        },
        texture: textures.get(Tex::Plate),
    });
    // Level geometry takes the flickering torchlight; props do not.
    // One material to each look: pieces that match share it.
    let plain = |tex: Tex, baked: bool| RetroMaterial {
        params: RetroParams {
            torch: Vec4::W * f32::from(u8::from(baked)),
            ..default()
        },
        texture: textures.get(tex),
    };
    let mut made: HashMap<(Tex, bool), Handle<RetroMaterial>> = HashMap::default();
    let mut surface = |tex: Tex, baked: bool| {
        made.entry((tex, baked))
            .or_insert_with(|| materials.add(plain(tex, baked)))
            .clone()
    };

    let root = commands
        .spawn((ArenaRoot, Transform::default(), Visibility::default()))
        .id();
    let mut add = |commands: &mut Commands,
                   mesh: Mesh,
                   material: Handle<RetroMaterial>,
                   transform: Transform| {
        commands
            .spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material),
                transform,
                ChildOf(root),
            ))
            .id()
    };

    // Torch brackets; the flames themselves are particles. They are too small
    // to be worth tracing, so they are lit flat.
    let mut brackets = MeshBuilder::default();
    for torch in &arena.torches {
        let (at, inward) = (torch.pos, torch.normal);
        let wall = at - inward * 0.22;
        for (from, to, half) in [
            (wall - Vec3::Y * 0.35, at - Vec3::Y * 0.1, 0.05),
            (at - Vec3::Y * 0.1, at + Vec3::Y * 0.06, 0.13),
        ] {
            let pad = Vec3::splat(half);
            brackets.cuboid(from.min(to) - pad, from.max(to) + pad, 0.5, 0.5, |_, _| {
                [0.45, 0.38, 0.3, 0.0]
            });
        }
    }
    add(
        &mut commands,
        brackets.build(),
        surface(Tex::Grime, true),
        default(),
    );

    // Pools of molten slag inside a low iron rim.
    for &(centre, half) in &arena.pools {
        let half = Vec3::new(half.x, 0.0, half.y);
        let (low, high) = (centre - half, centre + half);
        let mut pool = MeshBuilder::default();
        pool.face(
            low - Vec3::Y,
            high + Vec3::Y * 0.015,
            Face::Up,
            2.5,
            2.0,
            |_, _| [1.45, 1.35, 1.2, 0.0],
        );
        add(&mut commands, pool.build(), molten.clone(), default());
        let mut edge = MeshBuilder::default();
        for (from, to) in [
            (Vec2::new(low.x, low.z), Vec2::new(high.x, low.z)),
            (Vec2::new(low.x, high.z), Vec2::new(high.x, high.z)),
            (Vec2::new(low.x, low.z), Vec2::new(low.x, high.z)),
            (Vec2::new(high.x, low.z), Vec2::new(high.x, high.z)),
        ] {
            edge.cuboid(
                Vec3::new(from.x - 0.14, centre.y, from.y - 0.14),
                Vec3::new(to.x + 0.14, centre.y + 0.07, to.y + 0.14),
                1.0,
                2.0,
                |_, _| [0.7, 0.6, 0.5, 0.0],
            );
        }
        add(&mut commands, edge.build(), rim.clone(), default());
    }

    let fittings = (flame.clone(), iron);
    let cube = unit_cube();
    if !arena.rooms.is_empty() {
        for piece in level::build(&arena, &lights) {
            let material = if piece.water {
                watery.clone()
            } else {
                surface(piece.texture, true)
            };
            add(&mut commands, piece.mesh, material, default());
        }
        let ceiling = |at| arena.tile(at).ceil;
        for (material, mesh) in joined(lamps(&arena.lights, ceiling, &fittings)) {
            add(&mut commands, mesh, material, default());
        }
        return;
    }

    let (min, max) = (arena.min, arena.max);
    let (low, high) = (Vec3::new(min.x, -1.0, min.y), Vec3::new(max.x, 0.0, max.y));
    let mut floor = MeshBuilder::default();
    floor.face(low, high, Face::Up, 1.0, 3.0, lit);
    add(
        &mut commands,
        floor.build(),
        surface(Tex::Concrete, true),
        default(),
    );

    let mut ceiling = MeshBuilder::default();
    ceiling.face(
        Vec3::new(min.x, CEILING, min.y),
        Vec3::new(max.x, CEILING + 1.0, max.y),
        Face::Down,
        2.0,
        4.0,
        |p, n| {
            let [r, g, b, torch] = lit(p, n);
            [r * 0.45, g * 0.45, b * 0.45, torch * 0.45]
        },
    );
    add(
        &mut commands,
        ceiling.build(),
        surface(Tex::Plate, true),
        default(),
    );

    for kind in [
        BlockKind::Wall,
        BlockKind::Pillar,
        BlockKind::Crate,
        BlockKind::Platform,
    ] {
        let mut mesh = MeshBuilder::default();
        for block in arena.blocks.iter().filter(|b| b.kind == kind) {
            for face in Face::ALL {
                if face != Face::Down {
                    mesh.face(block.min, block.max, face, 1.0, 2.0, lit);
                }
            }
        }
        add(
            &mut commands,
            mesh.build(),
            surface(theme::of(arena.name).texture(kind), true),
            default(),
        );
    }

    // Overhead beams and lamp housings.
    let mut beams = MeshBuilder::default();
    for x in [-12.0, -4.0, 4.0, 12.0] {
        beams.cuboid(
            Vec3::new(x - 0.3, CEILING - 0.7, min.y),
            Vec3::new(x + 0.3, CEILING, max.y),
            2.0,
            2.0,
            lit,
        );
    }
    add(
        &mut commands,
        beams.build(),
        surface(Tex::Rust, true),
        default(),
    );
    for (material, mesh) in joined(lamps(&arena.lights, |_| CEILING, &fittings)) {
        add(&mut commands, mesh, material, default());
    }

    // Vent grates.
    let grate = surface(Tex::Grate, false);
    for &vent in &arena.vents {
        add(
            &mut commands,
            ring(0.0),
            grate.clone(),
            Transform::from_translation(vent + Vec3::Y * 0.02).with_scale(Vec3::splat(3.0)),
        );
    }

    // Iron skirting and a rusted cornice break up every wall.
    let mut trim = MeshBuilder::default();
    let mut cornice = MeshBuilder::default();
    for block in arena.blocks.iter().filter(|b| b.kind == BlockKind::Wall) {
        let lip = Vec3::new(0.06, 0.0, 0.06);
        let (low, high) = (block.min - lip, block.max + lip);
        for face in Face::ALL {
            if face != Face::Down {
                let base = Vec3::new(high.x, block.min.y + 0.45, high.z);
                trim.face(low, base, face, 1.0, 2.0, lit);
                if face != Face::Up && block.max.y > 2.5 {
                    let under = Vec3::new(low.x, block.max.y - 0.35, low.z);
                    cornice.face(under, high - Vec3::Y * 0.01, face, 1.0, 2.0, lit);
                }
            }
        }
    }
    add(
        &mut commands,
        trim.build(),
        surface(Tex::Plate, true),
        default(),
    );
    add(
        &mut commands,
        cornice.build(),
        surface(Tex::Rust, true),
        default(),
    );

    // The Core Relay console against the north wall.
    // Home has its slipgate where an arena has its relay.
    if arena.name == prodigon_sim::base::NAME {
        return;
    }
    let relay = arena.terminal;
    let mut console = MeshBuilder::default();
    console.cuboid(
        relay + Vec3::new(-1.3, 0.0, -0.6),
        relay + Vec3::new(1.3, 1.1, 0.2),
        0.5,
        1.0,
        lit,
    );
    console.cuboid(
        relay + Vec3::new(-1.0, 1.1, -0.6),
        relay + Vec3::new(1.0, 2.6, -0.3),
        0.5,
        1.0,
        lit,
    );
    add(
        &mut commands,
        console.build(),
        surface(Tex::Plate, true),
        default(),
    );
    let screen = add(
        &mut commands,
        cube.clone(),
        surface(Tex::Console, false),
        Transform::from_translation(relay + Vec3::new(0.0, 1.85, -0.27))
            .with_scale(Vec3::new(1.6, 1.1, 0.05)),
    );
    commands.entity(screen).insert(TerminalScreen);

    for i in 0..16 {
        let segment = add(
            &mut commands,
            cube.clone(),
            // Each segment lights on its own, so none is shared.
            materials.add(plain(Tex::Grime, false)),
            Transform::from_translation(relay + Vec3::new(0.0, 0.04, 0.9 + i as f32 * 1.1))
                .with_scale(Vec3::new(0.22, 0.08, 0.95)),
        );
        commands.entity(segment).insert(Conduit(i));
    }
}

fn glow(color: palette::Rgb, strength: f32) -> Vec4 {
    (linear(color) * strength).extend(0.0)
}

/// The terminal and conduit light up when the sector is clear.
fn animate_relay(
    time: Res<Time>,
    state: Res<State<Screen>>,
    director: Res<Director>,
    screens: Query<&MeshMaterial3d<RetroMaterial>, With<TerminalScreen>>,
    conduit: Query<(&Conduit, &MeshMaterial3d<RetroMaterial>)>,
    mut materials: ResMut<Assets<RetroMaterial>>,
) {
    let t = time.elapsed_secs();
    let (on, pulse_from) = match state.get() {
        Screen::InGame | Screen::Paused => (director.cleared, director.cleared.then_some(t)),
        _ => (false, None),
    };
    let blink = if (t * 3.0).fract() < 0.6 { 1.0 } else { 0.3 };
    let mut set = |handle: &Handle<RetroMaterial>, tint: f32, value: Vec4| {
        let changed = materials
            .get(handle)
            .is_some_and(|m| m.params.glow != value || m.params.tint.x != tint);
        if changed && let Some(mut material) = materials.get_mut(handle) {
            material.params.glow = value;
            material.params.tint = Vec3::splat(tint).extend(1.0);
        }
    };
    for material in &screens {
        if on {
            set(&material.0, 1.4, glow(palette::SULFUR, 0.45 * blink));
        } else {
            set(&material.0, 0.12, Vec4::ZERO);
        }
    }
    for (segment, material) in &conduit {
        let lit = pulse_from.is_some_and(|start| {
            // A pulse travelling away from the terminal.
            let head = (start * 9.0).rem_euclid(22.0);
            start >= 0.0 && (head - segment.0 as f32).abs() < 1.5
        });
        let value = if lit {
            glow(palette::COPPER, 0.8)
        } else {
            Vec4::ZERO
        };
        set(&material.0, 0.16, value);
    }
}

/// Scatters motes of dust through the room.
fn dust(
    mut commands: Commands,
    textures: Res<Textures>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
) {
    let mesh = meshes.add(unit_cube());
    let material = materials.add(RetroMaterial {
        params: RetroParams {
            tint: Vec4::new(0.22, 0.2, 0.17, 1.0),
            ..default()
        },
        texture: textures.get(Tex::Flat),
    });
    // A golden-ratio scatter is even without needing a random source.
    let scatter = |i: f32, k: f32| (i * k).fract();
    for i in 0..220 {
        let i = i as f32;
        let home = Vec3::new(
            scatter(i, 0.618_034) * 24.0 - 12.0,
            scatter(i, 0.754_878) * 5.0 + 0.4,
            scatter(i, 0.569_84) * 24.0 - 18.0,
        );
        commands.spawn((
            Dust(home),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(home).with_scale(Vec3::splat(MOTE)),
        ));
    }
}

/// Keeps the dust moving, carried along with the player.
fn drift(time: Res<Time>, player: Res<Player>, mut dust: Query<(&Dust, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (mote, mut transform) in &mut dust {
        let phase = mote.0.x * 1.7 + mote.0.z;
        let sway = Vec3::new(
            (t * 0.13 + phase).sin() * 0.8,
            (t * 0.09 + phase * 2.0).sin() * 0.4,
            (t * 0.11 + phase).cos() * 0.8,
        );
        // Each mote wraps round the box of air about the player.
        let wrap = |home: f32, at: f32| at + (home - at + 12.0).rem_euclid(24.0) - 12.0;
        transform.translation = Vec3::new(
            wrap(mote.0.x, player.pos.x),
            mote.0.y,
            wrap(mote.0.z, player.pos.z),
        ) + sway;
        // Close to the eye a mote is no longer dust but a floating block.
        let near = transform.translation.distance(player.eye()) < MOTE_NEAR;
        transform.scale = Vec3::splat(if near { 0.0 } else { MOTE });
    }
}

/// The blackout mutator and the death desaturation.
fn light_mood(
    time: Res<Time>,
    state: Res<State<Screen>>,
    director: Res<Director>,
    mut mood: ResMut<Mood>,
) {
    let blackout = director.mutator == Some(Mutator::Blackout) && !director.cleared;
    let (brightness, desaturate) = match state.get() {
        Screen::Intro => (1.0, 0.0),
        Screen::InGame => (if blackout { 0.45 } else { 1.0 }, 0.0),
        Screen::Paused => (if blackout { 0.3 } else { 0.55 }, 0.85),
        Screen::GameOver => (0.6, 1.0),
        Screen::MainMenu => (0.9, 0.0),
        Screen::Station | Screen::Debrief => (0.7, 0.0),
        // Settings keeps the look of whatever opened it.
        Screen::Settings | Screen::Saves => (mood.brightness, mood.desaturate),
    };
    let ease = (time.delta_secs() * 10.0).min(1.0);
    let step = |from: f32, to: f32| {
        if (to - from).abs() < 0.01 {
            to
        } else {
            from + (to - from) * ease
        }
    };
    let next = (
        step(mood.brightness, brightness),
        step(mood.desaturate, desaturate),
    );
    if next != (mood.brightness, mood.desaturate) {
        mood.brightness = next.0;
        mood.desaturate = next.1;
    }
}
