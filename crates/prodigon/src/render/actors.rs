//! Enemies, projectiles, hazards and effects, all built from one cube and rings.

use bevy::prelude::*;
use prodigon_sim::{
    enemy::{AiState, Attack, Body, Enemy, Role},
    events::SimEvent,
    hazards::{Bolt, Grenade, Hazard, HazardKind, Wave},
    player::Player,
};

use super::{
    RetroMaterial, RetroParams,
    geometry::{band, ring, unit_cube},
    textures::{Tex, Textures},
};
use crate::{flow::Screen, palette};

/// Shared meshes and the glow materials used by short lived things.
#[derive(Resource)]
pub struct Kit {
    pub cube: Handle<Mesh>,
    ring: Handle<Mesh>,
    disc: Handle<Mesh>,
    band: Handle<Mesh>,
    pub sulfur: Handle<RetroMaterial>,
    pub copper: Handle<RetroMaterial>,
    pub bone: Handle<RetroMaterial>,
    pub rust: Handle<RetroMaterial>,
    pub iron: Handle<RetroMaterial>,
    pub slate: Handle<RetroMaterial>,
}

/// A palette colour in the linear space vertices use.
pub fn linear(color: palette::Rgb) -> Vec3 {
    LinearRgba::from(Color::srgb_u8(color[0], color[1], color[2])).to_vec3()
}

/// A flat coloured material; `glow` adds unlit emission of the same hue.
pub fn solid(textures: &Textures, color: palette::Rgb, glow: f32) -> RetroMaterial {
    let c = linear(color);
    RetroMaterial {
        params: RetroParams {
            tint: c.extend(1.0),
            glow: (c * glow).extend(0.0),
            ..default()
        },
        texture: textures.get(if glow > 0.0 { Tex::Flat } else { Tex::Grime }),
    }
}

/// Prepares the shared meshes and materials.
fn build_kit(
    mut commands: Commands,
    textures: Res<Textures>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
) {
    let mut add = |color, glow| materials.add(solid(&textures, color, glow));
    commands.insert_resource(Kit {
        cube: meshes.add(unit_cube()),
        ring: meshes.add(ring(0.94)),
        disc: meshes.add(ring(0.0)),
        band: meshes.add(band()),
        sulfur: add(palette::SULFUR, 0.9),
        copper: add(palette::COPPER, 0.7),
        bone: add(palette::BONE, 0.5),
        rust: add(palette::RUST, 0.0),
        iron: add(palette::IRON, 0.0),
        slate: add(palette::SLATE, 0.0),
    });
}

#[derive(Clone, Copy)]
enum Slot {
    Body,
    Trim,
    Accent,
}

/// (slot, centre, size) with the body facing -Z and its feet at the origin.
type Part = (Slot, Vec3, Vec3);

const fn part(slot: Slot, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32) -> Part {
    (slot, Vec3::new(x, y, z), Vec3::new(w, h, d))
}

use Slot::{Accent, Body as Hull, Trim};

const FODDER: &[Part] = &[
    part(Hull, 0.0, 0.55, 0.05, 0.62, 0.44, 0.78),
    part(Trim, 0.0, 0.8, -0.38, 0.36, 0.3, 0.36),
    part(Accent, 0.0, 0.88, -0.57, 0.24, 0.06, 0.03),
    part(Accent, 0.0, 0.7, -0.57, 0.3, 0.07, 0.06),
    part(Trim, -0.34, 0.22, -0.26, 0.12, 0.44, 0.14),
    part(Trim, 0.34, 0.22, -0.26, 0.12, 0.44, 0.14),
    part(Trim, -0.34, 0.22, 0.32, 0.12, 0.44, 0.14),
    part(Trim, 0.34, 0.22, 0.32, 0.12, 0.44, 0.14),
];

/// The ranged Fodder's spitting sac.
const SAC: Part = part(Accent, 0.0, 0.98, 0.22, 0.34, 0.3, 0.34);

const DUELIST: &[Part] = &[
    part(Trim, -0.18, 0.5, 0.0, 0.16, 1.0, 0.2),
    part(Trim, 0.18, 0.5, 0.0, 0.16, 1.0, 0.2),
    part(Hull, 0.0, 1.36, 0.0, 0.62, 0.76, 0.34),
    part(Hull, 0.0, 1.93, 0.0, 0.3, 0.32, 0.3),
    part(Accent, 0.0, 1.95, -0.16, 0.26, 0.07, 0.02),
    part(Trim, 0.44, 1.38, -0.34, 0.16, 0.18, 1.05),
    part(Accent, 0.44, 1.38, -0.89, 0.08, 0.08, 0.05),
    part(Trim, -0.44, 1.2, -0.2, 0.07, 0.55, 0.42),
];

const ANCHOR: &[Part] = &[
    part(Trim, 0.0, 0.45, 0.0, 1.9, 0.9, 1.6),
    part(Hull, 0.0, 1.5, 0.0, 1.5, 1.22, 1.2),
    part(Hull, 0.0, 2.34, -0.2, 0.52, 0.42, 0.52),
    part(Accent, 0.0, 1.55, -0.62, 0.46, 0.46, 0.06),
    part(Accent, 0.0, 2.36, -0.47, 0.36, 0.06, 0.03),
    part(Trim, -1.02, 2.0, -0.2, 0.46, 0.48, 1.3),
    part(Trim, 1.02, 2.0, -0.2, 0.46, 0.48, 1.3),
];

#[derive(Component)]
struct EnemyVisual {
    rig: Entity,
    materials: [Handle<RetroMaterial>; 3],
    tints: [Vec3; 3],
}

/// Ground ring or aim line shown during a wind-up.
#[derive(Component)]
struct Telegraph(Entity);

/// Gives each new enemy its visible body.
fn dress_enemies(
    mut commands: Commands,
    textures: Res<Textures>,
    kit: Res<Kit>,
    enemies: Query<(Entity, &Enemy, &Body), Added<Enemy>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
) {
    for (entity, enemy, body) in &enemies {
        let (parts, colors) = match enemy.role {
            Role::Fodder => (
                FODDER,
                [palette::RUST, palette::SLATE_DARK, palette::SULFUR],
            ),
            Role::Duelist => (DUELIST, [palette::SLATE, palette::IRON, palette::COPPER]),
            Role::Anchor => (
                ANCHOR,
                [palette::OCHRE, palette::SLATE_DARK, palette::SULFUR],
            ),
        };
        let tints = colors.map(linear);
        let handles = [0, 1, 2].map(|i| {
            let glow = if i == 2 { 0.4 } else { 0.06 };
            materials.add(solid(&textures, colors[i], glow))
        });
        let rig = commands
            .spawn((Transform::default(), Visibility::default(), ChildOf(entity)))
            .id();
        let extra = (enemy.ranged).then_some(&SAC);
        for &(slot, centre, size) in parts.iter().chain(extra) {
            commands.spawn((
                Mesh3d(kit.cube.clone()),
                MeshMaterial3d(handles[slot as usize].clone()),
                Transform::from_translation(centre).with_scale(size),
                ChildOf(rig),
            ));
        }
        commands.entity(entity).insert((
            Transform::from_translation(body.pos),
            Visibility::default(),
            EnemyVisual {
                rig,
                materials: handles,
                tints,
            },
        ));
    }
}

/// Moves and poses enemies to show what they are doing.
fn pose_enemies(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    state: Res<State<Screen>>,
    mut enemies: Query<(&Enemy, &Body, &EnemyVisual, &mut Transform)>,
    mut rigs: Query<&mut Transform, Without<EnemyVisual>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
) {
    if *state.get() != Screen::InGame {
        return;
    }
    let t = time.elapsed_secs();
    for (enemy, body, visual, mut transform) in &mut enemies {
        transform.translation = body.previous_pos.lerp(body.pos, fixed.overstep_fraction());
        transform.rotation = Quat::from_rotation_y(body.yaw);
        let p = enemy.progress();
        let moving = body.velocity.xz().length_squared() > 0.1;
        let bob = if moving {
            (t * 14.0).sin().abs() * 0.06
        } else {
            0.0
        };
        // Pose and glow make each phase readable from across the room.
        let (tilt, squash, glow, shade) = match enemy.state {
            AiState::Approach if enemy.windup > 0.0 => {
                let pulse = 0.55 + 0.45 * (t * 28.0).sin();
                (0.3 * p, 1.0 + 0.12 * p, p * pulse, 1.0)
            }
            AiState::Execution => (-0.35, 1.0, 1.0, 1.25),
            AiState::Recovery => (-0.55, 0.82, 0.0, 0.45),
            AiState::Cooldown => (-0.55 * (1.0 - p), 0.82 + 0.18 * p, 0.0, 0.45 + 0.55 * p),
            _ => (0.0, 1.0, 0.0, 1.0),
        };
        if let Ok(mut rig) = rigs.get_mut(visual.rig) {
            rig.translation.y = bob;
            rig.rotation = Quat::from_rotation_x(tilt);
            rig.scale = Vec3::new(1.0, squash, 1.0);
        }
        let signal = linear(if enemy.attack == Attack::Spit {
            palette::COPPER
        } else {
            palette::SULFUR
        });
        for (i, handle) in visual.materials.iter().enumerate() {
            let base = visual.tints[i];
            let idle = if i == 2 { 0.4 } else { 0.06 };
            let next_glow = (base * idle * shade + signal * glow * 0.7).extend(0.0);
            let next_tint = (base * shade).extend(1.0);
            let changed = materials
                .get(handle)
                .is_some_and(|m| m.params.glow != next_glow || m.params.tint != next_tint);
            if changed && let Some(mut material) = materials.get_mut(handle) {
                material.params.glow = next_glow;
                material.params.tint = next_tint;
            }
        }
    }
}

/// Shows where a winding-up attack will land.
fn telegraphs(
    mut commands: Commands,
    kit: Res<Kit>,
    player: Res<Player>,
    enemies: Query<(Entity, &Enemy, &Body, Option<&Telegraph>)>,
    mut shapes: Query<&mut Transform, Without<Body>>,
) {
    for (entity, enemy, body, telegraph) in &enemies {
        let winding = enemy.state == AiState::Approach && enemy.windup > 0.0;
        let shape = match enemy.attack {
            Attack::Shockwave if winding => {
                let radius = enemy.attack.spec().commit_range + 1.0;
                Some((
                    kit.ring.clone(),
                    kit.copper.clone(),
                    Transform::from_translation(body.pos + Vec3::Y * 0.05)
                        .with_scale(Vec3::new(radius, 1.0, radius)),
                ))
            }
            Attack::Barrage if winding => Some((
                kit.ring.clone(),
                kit.sulfur.clone(),
                Transform::from_translation(player.pos * Vec3::new(1.0, 0.0, 1.0) + Vec3::Y * 0.05)
                    .with_scale(Vec3::splat(2.0 * (1.6 - enemy.progress() * 0.6))),
            )),
            // A sighting line that thickens until the shot commits.
            Attack::Bolt if winding => {
                let from = body.center();
                let delta = player.center() - from;
                let width = 0.008 + 0.022 * enemy.progress();
                Some((
                    kit.cube.clone(),
                    kit.sulfur.clone(),
                    Transform::from_translation(from + delta * 0.5)
                        .looking_to(delta.normalize_or(Vec3::Z), Vec3::Y)
                        .with_scale(Vec3::new(width, width, delta.length() * 0.9)),
                ))
            }
            _ => None,
        };
        match (shape, telegraph) {
            (Some((mesh, material, transform)), None) => {
                let child = commands
                    .spawn((Mesh3d(mesh), MeshMaterial3d(material), transform))
                    .id();
                commands.entity(entity).insert(Telegraph(child));
            }
            (Some((_, _, transform)), Some(Telegraph(child))) => {
                if let Ok(mut current) = shapes.get_mut(*child) {
                    *current = transform;
                }
            }
            (None, Some(Telegraph(child))) => {
                commands.entity(*child).despawn();
                commands.entity(entity).remove::<Telegraph>();
            }
            (None, None) => {}
        }
    }
}

/// Removes the telegraph of an enemy that died mid wind-up.
fn drop_telegraph(
    removed: On<Remove<Telegraph>>,
    telegraphs: Query<&Telegraph>,
    mut commands: Commands,
) {
    if let Ok(Telegraph(child)) = telegraphs.get(removed.entity) {
        commands.entity(*child).try_despawn();
    }
}

/// Visual companion of a ground hazard or shockwave.
#[derive(Component)]
struct AreaMesh;

/// Gives new projectiles and hazards their visuals.
fn dress_projectiles(
    mut commands: Commands,
    kit: Res<Kit>,
    bolts: Query<(Entity, &Bolt), Added<Bolt>>,
    grenades: Query<(Entity, &Grenade), Added<Grenade>>,
    hazards: Query<(Entity, &Hazard), Added<Hazard>>,
    waves: Query<(Entity, &Wave), Added<Wave>>,
) {
    let mut add = |entity, mesh: &Handle<Mesh>, material: &Handle<RetroMaterial>, transform| {
        commands.entity(entity).insert((
            AreaMesh,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            transform,
        ));
    };
    for (entity, bolt) in &bolts {
        let (material, size) = if bolt.attack == Attack::Spit {
            (&kit.copper, 0.14)
        } else {
            (&kit.sulfur, 0.26)
        };
        add(
            entity,
            &kit.cube,
            material,
            Transform::from_translation(bolt.pos).with_scale(Vec3::splat(size)),
        );
    }
    for (entity, grenade) in &grenades {
        add(
            entity,
            &kit.cube,
            &kit.slate,
            Transform::from_translation(grenade.pos).with_scale(Vec3::splat(0.18)),
        );
    }
    for (entity, hazard) in &hazards {
        let material = match hazard.kind {
            HazardKind::Sulfur => &kit.sulfur,
            HazardKind::Vent => &kit.copper,
        };
        add(
            entity,
            &kit.ring,
            material,
            Transform::from_translation(hazard.pos + Vec3::Y * 0.04),
        );
    }
    for (entity, wave) in &waves {
        add(
            entity,
            &kit.band,
            &kit.copper,
            Transform::from_translation(wave.center),
        );
    }
}

/// Keeps projectile and hazard visuals in step with the simulation.
fn move_projectiles(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    kit: Res<Kit>,
    mut bolts: Query<(&Bolt, &mut Transform), With<AreaMesh>>,
    mut grenades: Query<(&Grenade, &mut Transform), (With<AreaMesh>, Without<Bolt>)>,
    mut hazards: Query<
        (&Hazard, &mut Transform, &mut Mesh3d),
        (With<AreaMesh>, Without<Bolt>, Without<Grenade>),
    >,
    mut waves: Query<
        (&Wave, &mut Transform),
        (
            With<AreaMesh>,
            Without<Bolt>,
            Without<Grenade>,
            Without<Hazard>,
        ),
    >,
) {
    for (bolt, mut transform) in &mut bolts {
        transform.translation = bolt.previous_pos.lerp(bolt.pos, fixed.overstep_fraction());
        transform.rotate_local_z(time.delta_secs() * 9.0);
    }
    for (grenade, mut transform) in &mut grenades {
        transform.translation = grenade.pos;
        transform.rotate_local_x(time.delta_secs() * 8.0);
    }
    for (hazard, mut transform, mut mesh) in &mut hazards {
        transform.scale = Vec3::new(hazard.radius, 1.0, hazard.radius);
        // Outline while arming, filled once it hurts.
        let wanted = if hazard.arming > 0.0 {
            &kit.ring
        } else {
            &kit.disc
        };
        if mesh.0 != *wanted {
            mesh.0 = wanted.clone();
        }
    }
    for (wave, mut transform) in &mut waves {
        transform.scale = Vec3::new(wave.radius, 0.35, wave.radius);
    }
}

/// A short lived cube: debris, spark, tracer or blast.
#[derive(Component)]
struct Fx {
    life: f32,
    total: f32,
    velocity: Vec3,
    gravity: f32,
    size: Vec3,
    grow: f32,
}

/// Spawns one short-lived effect.
fn spawn_fx(
    commands: &mut Commands,
    kit: &Kit,
    material: &Handle<RetroMaterial>,
    transform: Transform,
    fx: Fx,
) {
    commands.spawn((
        Mesh3d(kit.cube.clone()),
        MeshMaterial3d(material.clone()),
        transform,
        fx,
    ));
}

/// Deterministic-looking scatter directions for particles.
fn spray(i: usize) -> Vec3 {
    let k = i as f32 * 2.399_963;
    let y = (i as f32 * 0.618_034).fract() * 1.4 - 0.4;
    Vec3::new(k.cos(), y, k.sin()).normalize()
}

/// Throws a spray of sparks from a point.
fn burst(
    commands: &mut Commands,
    kit: &Kit,
    material: &Handle<RetroMaterial>,
    pos: Vec3,
    count: usize,
    speed: f32,
    size: f32,
    life: f32,
) {
    for i in 0..count {
        let pace = 0.5 + (i as f32 * 0.37).fract();
        spawn_fx(
            commands,
            kit,
            material,
            Transform::from_translation(pos),
            Fx {
                life,
                total: life,
                velocity: spray(i) * speed * pace,
                gravity: 12.0,
                size: Vec3::splat(size),
                grow: 0.0,
            },
        );
    }
}

/// Spawns the effect that goes with each simulation event.
fn event_effects(mut commands: Commands, kit: Res<Kit>, mut events: MessageReader<SimEvent>) {
    for event in events.read() {
        match *event {
            SimEvent::Shot { from, to, .. } => {
                let delta = to - from;
                let Ok(dir) = Dir3::new(delta) else {
                    continue;
                };
                // Start the tracer at the muzzle, low and to the right.
                let right = dir.cross(Vec3::Y).normalize_or_zero();
                let muzzle = from + *dir * 0.9 + right * 0.18 - Vec3::Y * 0.14;
                let line = to - muzzle;
                spawn_fx(
                    &mut commands,
                    &kit,
                    &kit.bone,
                    Transform::from_translation(muzzle + line * 0.5)
                        .looking_to(line.normalize_or(*dir), Vec3::Y),
                    Fx {
                        life: 0.05,
                        total: 0.05,
                        velocity: Vec3::ZERO,
                        gravity: 0.0,
                        size: Vec3::new(0.012, 0.012, line.length()),
                        grow: 0.0,
                    },
                );
                burst(
                    &mut commands,
                    &kit,
                    &kit.bone,
                    to - *dir * 0.05,
                    3,
                    2.5,
                    0.03,
                    0.18,
                );
            }
            SimEvent::EnemyHit { pos } => {
                burst(&mut commands, &kit, &kit.sulfur, pos, 5, 3.0, 0.05, 0.25);
            }
            SimEvent::EnemyKilled { role, pos } => {
                let (count, size) = match role {
                    Role::Fodder => (14, 0.12),
                    Role::Duelist => (20, 0.16),
                    Role::Anchor => (36, 0.26),
                };
                burst(&mut commands, &kit, &kit.rust, pos, count, 5.0, size, 0.7);
                burst(
                    &mut commands,
                    &kit,
                    &kit.iron,
                    pos,
                    count / 2,
                    3.5,
                    size,
                    0.9,
                );
            }
            SimEvent::Explosion { pos } => {
                burst(&mut commands, &kit, &kit.sulfur, pos, 24, 11.0, 0.14, 0.45);
                burst(&mut commands, &kit, &kit.iron, pos, 24, 6.0, 0.24, 0.9);
                spawn_fx(
                    &mut commands,
                    &kit,
                    &kit.bone,
                    Transform::from_translation(pos),
                    Fx {
                        life: 0.12,
                        total: 0.12,
                        velocity: Vec3::ZERO,
                        gravity: 0.0,
                        size: Vec3::splat(0.6),
                        grow: 22.0,
                    },
                );
            }
            _ => {}
        }
    }
}

/// Moves effects and removes finished ones.
fn animate_fx(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<State<Screen>>,
    mut effects: Query<(Entity, &mut Fx, &mut Transform)>,
) {
    // Effects hang in place while the fight is frozen.
    let dt = if *state.get() == Screen::InGame {
        time.delta_secs()
    } else {
        0.0
    };
    let reset = matches!(state.get(), Screen::MainMenu | Screen::Intro);
    for (entity, mut fx, mut transform) in &mut effects {
        fx.life -= dt;
        if fx.life <= 0.0 || reset {
            commands.entity(entity).despawn();
            continue;
        }
        fx.velocity.y -= fx.gravity * dt;
        transform.translation += fx.velocity * dt;
        if transform.translation.y < 0.03 && fx.gravity > 0.0 {
            transform.translation.y = 0.03;
            fx.velocity = Vec3::ZERO;
        }
        let age = 1.0 - fx.life / fx.total;
        let shrink = if fx.grow > 0.0 {
            1.0 + fx.grow * age * fx.size.x
        } else {
            1.0 - age * 0.6
        };
        transform.scale = if fx.size.z > 1.0 {
            fx.size
        } else {
            fx.size * shrink
        };
    }
}

/// Draws enemies, projectiles and effects.
pub struct ActorPlugin;

impl Plugin for ActorPlugin {
    /// Registers the actor visuals.
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build_kit)
            .add_observer(drop_telegraph)
            .add_systems(
                Update,
                (
                    dress_enemies,
                    dress_projectiles,
                    pose_enemies,
                    telegraphs,
                    move_projectiles,
                    event_effects,
                    animate_fx,
                ),
            );
    }
}
