//! Monsters and what is left of them, projectiles, barrels and attack warnings.

use bevy::{camera::visibility::NoFrustumCulling, prelude::*};
use prodigon_sim::{
    arena::{Arena, HALF},
    enemy::{AiState, Attack, Body, Enemy},
    events::SimEvent,
    hazards::{Barrel, Bolt, Grenade, Hazard, HazardKind, Wave},
    player::Player,
    tuning::barrel,
};

use super::{
    RetroMaterial, RetroParams,
    fx::{Decals, Mark, Particles, Ramp, Spray},
    geometry::{band, ring, unit_cube},
    model::{BONES, Bone, Model, Pose},
    monsters::{Anim, DEATH_FRAMES, Kind, model, pose, tile},
    skins,
    textures::{Tex, Textures, image},
    world,
};
use crate::{
    flow::{Screen, world_moving},
    palette,
};

/// Most bodies left lying around before the oldest is cleared.
const MAX_CORPSES: usize = 18;
/// Most severed pieces in the world.
const MAX_GIBS: usize = 70;

/// Shared meshes and the glow materials used by attack warnings.
#[derive(Resource)]
pub struct Kit {
    pub cube: Handle<Mesh>,
    ring: Handle<Mesh>,
    disc: Handle<Mesh>,
    band: Handle<Mesh>,
    sulfur: Handle<RetroMaterial>,
    copper: Handle<RetroMaterial>,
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

/// The models, skins and severed parts of every monster.
#[derive(Resource)]
struct Bestiary {
    bodies: Vec<(Model, Handle<Image>)>,
    heads: Vec<Handle<Mesh>>,
    limbs: Vec<Handle<Mesh>>,
    meat: Vec<Handle<RetroMaterial>>,
    chunks: Vec<Handle<Mesh>>,
}

type Prop = (Handle<Mesh>, Handle<RetroMaterial>);

/// The models of things that are not monsters.
#[derive(Resource)]
struct Props {
    bolt: Prop,
    spit: Prop,
    grenade: Prop,
    barrel: Prop,
}

/// An unjointed model.
fn prop() -> Model {
    Model::new([Vec3::ZERO; BONES])
}

/// A ragged lump of flesh, different for each seed.
fn chunk(seed: u64) -> Model {
    let mut rng = fastrand::Rng::with_seed(seed);
    let mut model = prop();
    let mut size = || Vec2::new(0.05 + rng.f32() * 0.09, 0.04 + rng.f32() * 0.08);
    let rings = [
        (Bone::Hips, Vec3::new(-0.05, -0.1, 0.02), size() * 0.6),
        (Bone::Hips, Vec3::new(0.03, 0.0, -0.02), size() * 1.3),
        (Bone::Hips, Vec3::new(-0.02, 0.1, 0.03), size() * 0.7),
    ];
    model.tube(tile::MEAT, 5, &rings);
    model.spike(
        tile::BONE,
        Bone::Hips,
        Vec3::ZERO,
        Vec3::new(0.16, 0.06, 0.04),
        0.03,
    );
    model
}

/// The bolt fired by a Warden.
fn bolt_model() -> Model {
    let mut model = prop();
    for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
        let rings = [
            (Bone::Hips, -axis * 0.2, Vec2::splat(0.005)),
            (Bone::Hips, Vec3::ZERO, Vec2::splat(0.075)),
            (Bone::Hips, axis * 0.2, Vec2::splat(0.005)),
        ];
        model.glow_tube(tile::EMBER, 4, &rings);
    }
    model
}

fn spit_model() -> Model {
    let mut model = prop();
    let rings = [
        (Bone::Hips, Vec3::Y * -0.1, Vec2::splat(0.04)),
        (Bone::Hips, Vec3::ZERO, Vec2::splat(0.11)),
        (Bone::Hips, Vec3::Y * 0.12, Vec2::splat(0.02)),
    ];
    model.glow_tube(tile::SORE, 5, &rings);
    model
}

/// The thrown grenade.
fn grenade_model() -> Model {
    let mut model = prop();
    let drum = |y: f32, r: f32| (Bone::Hips, Vec3::Y * y, Vec2::splat(r));
    model.tube(
        tile::PLATE,
        6,
        &[
            drum(-0.12, 0.06),
            drum(-0.09, 0.09),
            drum(0.09, 0.09),
            drum(0.12, 0.05),
        ],
    );
    model.glow_tube(tile::EMBER, 6, &[drum(-0.02, 0.095), drum(0.02, 0.095)]);
    model
}

/// The explosive barrel.
fn barrel_model() -> Model {
    let mut model = prop();
    let drum = |y: f32, r: f32| (Bone::Hips, Vec3::Y * y, Vec2::splat(r));
    let r = barrel::RADIUS;
    model.tube(
        tile::TRIM,
        8,
        &[
            drum(0.0, r * 0.86),
            drum(0.6, r),
            drum(barrel::HEIGHT, r * 0.86),
        ],
    );
    for y in [0.1, 0.6, 1.1] {
        let width = if y == 0.6 { r + 0.04 } else { r };
        model.tube(
            tile::PLATE,
            8,
            &[drum(y - 0.05, width), drum(y + 0.05, width)],
        );
    }
    model.glow_tube(
        tile::EMBER,
        6,
        &[
            drum(barrel::HEIGHT - 0.01, 0.16),
            drum(barrel::HEIGHT + 0.03, 0.13),
        ],
    );
    model
}

/// Prepares the shared meshes, models and materials.
fn build(
    mut commands: Commands,
    textures: Res<Textures>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
) {
    let mut glow = |color, strength| materials.add(solid(&textures, color, strength));
    let (sulfur, copper) = (glow(palette::SULFUR, 0.9), glow(palette::COPPER, 0.7));
    commands.insert_resource(Kit {
        cube: meshes.add(unit_cube()),
        ring: meshes.add(ring(0.94)),
        disc: meshes.add(ring(0.0)),
        band: meshes.add(band()),
        sulfur,
        copper,
    });

    let mut skin = |material: &mut Assets<RetroMaterial>, kind| {
        let texture = images.add(image(skins::SIZE, skins::SIZE, skins::paint(kind)));
        let handle = material.add(RetroMaterial {
            params: RetroParams::default(),
            texture: texture.clone(),
        });
        (texture, handle)
    };
    let rest = Pose::default();
    let mut bestiary = Bestiary {
        bodies: Vec::new(),
        heads: Vec::new(),
        limbs: Vec::new(),
        meat: Vec::new(),
        chunks: (0..3)
            .map(|i| meshes.add(chunk(i).mesh(&rest, Vec3::ONE)))
            .collect(),
    };
    for kind in Kind::ALL {
        let body = model(kind);
        let (texture, material) = skin(&mut materials, kind);
        let head = body
            .severed(&[Bone::Head, Bone::Jaw])
            .centred_on(Bone::Head);
        let limb = body.severed(&[Bone::ForeL]).centred_on(Bone::ForeL);
        bestiary.heads.push(meshes.add(head.mesh(&rest, Vec3::ONE)));
        bestiary.limbs.push(meshes.add(limb.mesh(&rest, Vec3::ONE)));
        bestiary.meat.push(material);
        bestiary.bodies.push((body, texture));
    }
    let mut make = |model: Model, kind: Kind| {
        (
            meshes.add(model.mesh(&rest, Vec3::ONE)),
            bestiary.meat[kind as usize].clone(),
        )
    };
    commands.insert_resource(Props {
        bolt: make(bolt_model(), Kind::Warden),
        spit: make(spit_model(), Kind::Retcher),
        grenade: make(grenade_model(), Kind::Warden),
        barrel: make(barrel_model(), Kind::Hulk),
    });
    commands.insert_resource(bestiary);
}

/// The visible body of an enemy. It outlives the enemy to fall and lie there.
#[derive(Component)]
struct Monster {
    /// The enemy being mirrored; none once it is a corpse.
    source: Option<Entity>,
    kind: Kind,
    anim: Anim,
    /// Seconds in the current animation.
    since: f32,
    /// Walk cycle position in frames.
    stride: f32,
    drawn: Option<(std::mem::Discriminant<Anim>, u32)>,
    flash: f32,
    mesh: Handle<Mesh>,
    material: Handle<RetroMaterial>,
    /// Skid left over from the killing blow.
    slide: Vec3,
}

/// A severed piece tumbling through the air.
#[derive(Component)]
struct Gib {
    velocity: Vec3,
    spin: Vec3,
    age: f32,
}

/// Gives each new enemy its body.
fn spawn_monsters(
    mut commands: Commands,
    bestiary: Res<Bestiary>,
    arena: Res<Arena>,
    added: Query<(Entity, &Enemy, &Body), Added<Enemy>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
) {
    for (source, enemy, body) in &added {
        let kind = Kind::of(enemy.role, enemy.ranged);
        let (model, texture) = &bestiary.bodies[kind as usize];
        let light = world::light_at(&arena, body.pos);
        let mesh = meshes.add(model.mesh(&pose(kind, Anim::Idle, 0), light));
        let material = materials.add(RetroMaterial {
            params: RetroParams::default(),
            texture: texture.clone(),
        });
        commands.spawn((
            Monster {
                source: Some(source),
                kind,
                anim: Anim::Idle,
                since: 0.0,
                stride: 0.0,
                drawn: None,
                flash: 0.0,
                mesh: mesh.clone(),
                material: material.clone(),
                slide: Vec3::ZERO,
            },
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::from_translation(body.pos).with_rotation(Quat::from_rotation_y(body.yaw)),
            NoFrustumCulling,
        ));
    }
}

/// Tears a monster into its head, limbs and meat.
fn scatter(commands: &mut Commands, bestiary: &Bestiary, kind: Kind, at: Vec3, dir: Vec3) {
    let (size, height) = match kind {
        Kind::Gnasher | Kind::Retcher => (0.9, 0.6),
        Kind::Warden => (1.2, 1.3),
        Kind::Hulk => (1.8, 1.6),
    };
    let i = kind as usize;
    let meat = &bestiary.meat[i];
    let pieces = std::iter::once(&bestiary.heads[i])
        .chain([&bestiary.limbs[i]; 2])
        .chain(bestiary.chunks.iter().cycle().take(7));
    let random = || fastrand::f32() * 2.0 - 1.0;
    let push = dir.with_y(0.0).normalize_or_zero();
    for mesh in pieces {
        let velocity = push * (1.0 + fastrand::f32() * 5.0)
            + Vec3::new(random() * 3.5, 3.0 + fastrand::f32() * 5.0, random() * 3.5);
        let offset = Vec3::new(random() * 0.2, height + random() * 0.3, random() * 0.2);
        commands.spawn((
            Gib {
                velocity,
                spin: Vec3::new(random(), random(), random()) * 11.0,
                age: 0.0,
            },
            Mesh3d(mesh.clone()),
            MeshMaterial3d(meat.clone()),
            Transform::from_translation(at + offset).with_scale(Vec3::splat(size)),
        ));
    }
}

/// Flashes, kills and gibs bodies as the simulation reports them.
fn monster_events(
    mut commands: Commands,
    mut events: MessageReader<SimEvent>,
    bestiary: Res<Bestiary>,
    mut monsters: Query<(Entity, &mut Monster, &Transform)>,
    gibs: Query<(Entity, &Gib)>,
) {
    for event in events.read() {
        match *event {
            SimEvent::EnemyHit { entity, .. } => {
                for (_, mut monster, _) in &mut monsters {
                    if monster.source == Some(entity) {
                        monster.flash = 0.09;
                    }
                }
            }
            SimEvent::EnemyKilled {
                entity,
                pos,
                dir,
                gib,
                ..
            } => {
                for (visual, mut monster, transform) in &mut monsters {
                    if monster.source != Some(entity) {
                        continue;
                    }
                    if gib {
                        commands.entity(visual).despawn();
                        scatter(&mut commands, &bestiary, monster.kind, pos, dir);
                        continue;
                    }
                    let facing = *transform.forward();
                    let along = dir.dot(facing);
                    let variant = if along < -0.4 {
                        0
                    } else if along > 0.4 {
                        1
                    } else {
                        2
                    };
                    monster.source = None;
                    monster.anim = Anim::Death(variant);
                    monster.since = 0.0;
                    monster.drawn = None;
                    monster.slide = dir.with_y(0.0).normalize_or_zero() * 3.5;
                }
                let mut corpses: Vec<(Entity, f32)> = monsters
                    .iter()
                    .filter(|(_, m, _)| m.source.is_none())
                    .map(|(e, m, _)| (e, m.since))
                    .collect();
                if corpses.len() > MAX_CORPSES {
                    corpses.sort_by(|a, b| b.1.total_cmp(&a.1));
                    for &(corpse, _) in corpses.iter().take(corpses.len() - MAX_CORPSES) {
                        commands.entity(corpse).try_despawn();
                    }
                }
                let mut pieces: Vec<(Entity, f32)> = gibs.iter().map(|(e, g)| (e, g.age)).collect();
                if pieces.len() > MAX_GIBS {
                    pieces.sort_by(|a, b| b.1.total_cmp(&a.1));
                    for &(piece, _) in pieces.iter().take(pieces.len() - MAX_GIBS) {
                        commands.entity(piece).try_despawn();
                    }
                }
            }
            SimEvent::SectorStarted { .. } => {
                for (visual, monster, _) in &monsters {
                    if monster.source.is_none() {
                        commands.entity(visual).try_despawn();
                    }
                }
                for (piece, _) in &gibs {
                    commands.entity(piece).try_despawn();
                }
            }
            _ => {}
        }
    }
}

/// What a living enemy's body should be doing.
fn anim_of(enemy: &Enemy, speed: f32) -> Anim {
    match enemy.state {
        AiState::Execution => Anim::Strike(enemy.attack),
        AiState::Recovery => Anim::Recover,
        _ if enemy.flinch > 0.0 => Anim::Pain,
        AiState::Approach if enemy.windup > 0.0 => Anim::Windup(enemy.attack, enemy.progress()),
        _ if speed > 0.6 => Anim::Walk,
        _ => Anim::Idle,
    }
}

/// The walking speed each gait was drawn for.
fn gait(kind: Kind) -> f32 {
    match kind {
        Kind::Gnasher | Kind::Retcher => 6.0,
        Kind::Warden => 4.5,
        Kind::Hulk => 1.6,
    }
}

/// Moves bodies with their enemies and steps their poses ten times a second.
fn animate_monsters(
    mut commands: Commands,
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    bestiary: Res<Bestiary>,
    arena: Res<Arena>,
    enemies: Query<(&Enemy, &Body)>,
    mut monsters: Query<(Entity, &mut Monster, &mut Transform)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
) {
    let dt = time.delta_secs();
    for (entity, mut monster, mut transform) in &mut monsters {
        monster.flash = (monster.flash - dt).max(0.0);
        let mut speed = 0.0;
        let anim = match monster.source {
            Some(source) => {
                let Ok((enemy, body)) = enemies.get(source) else {
                    // Gone without dying: the run was restarted.
                    commands.entity(entity).despawn();
                    continue;
                };
                transform.translation = body.previous_pos.lerp(body.pos, fixed.overstep_fraction());
                transform.rotation = Quat::from_rotation_y(body.yaw);
                speed = body.velocity.xz().length();
                anim_of(enemy, speed)
            }
            None => {
                transform.translation += monster.slide * dt;
                monster.slide *= (1.0 - 6.0 * dt).max(0.0);
                monster.anim
            }
        };
        if std::mem::discriminant(&anim) == std::mem::discriminant(&monster.anim) {
            monster.since += dt;
        } else {
            monster.since = 0.0;
        }
        monster.anim = anim;
        if anim == Anim::Walk {
            monster.stride += dt * 10.0 * (speed / gait(monster.kind)).clamp(0.5, 1.6);
        }
        let step = (monster.since * 10.0) as u32;
        let frame = match anim {
            Anim::Walk => monster.stride as u32,
            Anim::Death(_) => step.min(DEATH_FRAMES),
            // Offset by identity so a crowd does not breathe in unison.
            Anim::Idle => step + entity.index_u32() % 17,
            _ => step,
        };
        let key = (std::mem::discriminant(&anim), frame);
        if monster.drawn != Some(key) {
            monster.drawn = Some(key);
            let mut light = world::light_at(&arena, transform.translation);
            if monster.source.is_none() {
                light *= 0.75;
            }
            if let Some(mut mesh) = meshes.get_mut(&monster.mesh) {
                let posed = pose(monster.kind, anim, frame);
                bestiary.bodies[monster.kind as usize]
                    .0
                    .repose(&mut mesh, &posed, light);
            }
        }
        let glow = if monster.flash > 0.0 {
            Vec4::new(0.3, 0.2, 0.14, 0.0)
        } else {
            Vec4::ZERO
        };
        if materials
            .get(&monster.material)
            .is_some_and(|m| m.params.glow != glow)
            && let Some(mut material) = materials.get_mut(&monster.material)
        {
            material.params.glow = glow;
        }
    }
}

/// Whether a point is inside something a gib would bounce off.
fn solid_at(arena: &Arena, at: Vec3) -> bool {
    at.x.abs() > HALF - 0.1
        || at.z.abs() > HALF - 0.1
        || arena
            .blocks
            .iter()
            .any(|b| at.cmpge(b.min).all() && at.cmple(b.max).all())
}

/// Flies, bounces and bleeds the severed pieces.
fn animate_gibs(
    mut commands: Commands,
    time: Res<Time>,
    arena: Res<Arena>,
    mut particles: ResMut<Particles>,
    mut decals: ResMut<Decals>,
    mut gibs: Query<(Entity, &mut Gib, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (entity, mut gib, mut transform) in &mut gibs {
        gib.age += dt;
        if gib.age > 25.0 {
            commands.entity(entity).despawn();
            continue;
        }
        if gib.velocity == Vec3::ZERO || dt == 0.0 {
            continue;
        }
        gib.velocity.y -= 18.0 * dt;
        let mut next = transform.translation + gib.velocity * dt;
        if solid_at(&arena, next.with_y(transform.translation.y)) {
            gib.velocity.x *= -0.4;
            gib.velocity.z *= -0.4;
            next = transform.translation;
        }
        let floor = 0.09 * transform.scale.y;
        if next.y < floor {
            next.y = floor;
            if gib.velocity.y < -3.5 {
                decals.add(Mark::Splat, next.with_y(0.0), Vec3::Y, 0.45, 0.85);
            }
            gib.velocity *= Vec3::new(0.6, -0.3, 0.6);
            gib.spin *= 0.55;
            if gib.velocity.length() < 1.2 {
                gib.velocity = Vec3::ZERO;
            }
        }
        transform.translation = next;
        transform.rotate(Quat::from_scaled_axis(gib.spin * dt));
        if gib.velocity.length() > 3.0 {
            particles.spray(
                next,
                Vec3::ZERO,
                Spray {
                    ramp: Ramp::Blood,
                    count: 1,
                    spread: 0.3,
                    size: 0.05,
                    life: 0.4,
                    gravity: 9.0,
                    drag: 1.0,
                },
            );
        }
    }
}

/// Removes every body and piece.
fn clear(mut commands: Commands, left: Query<Entity, Or<(With<Monster>, With<Gib>)>>) {
    for entity in &left {
        commands.entity(entity).despawn();
    }
}

/// Ground ring or aim line shown during a wind-up.
#[derive(Component)]
struct Telegraph(Entity);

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

/// Visual companion of a projectile, barrel, hazard or shockwave.
#[derive(Component)]
struct AreaMesh;

/// Gives new projectiles, barrels and hazards their visuals.
fn dress_projectiles(
    mut commands: Commands,
    kit: Res<Kit>,
    props: Res<Props>,
    bolts: Query<(Entity, &Bolt), Added<Bolt>>,
    grenades: Query<(Entity, &Grenade), Added<Grenade>>,
    barrels: Query<(Entity, &Barrel), Added<Barrel>>,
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
        let (mesh, material) = if bolt.attack == Attack::Spit {
            &props.spit
        } else {
            &props.bolt
        };
        add(
            entity,
            mesh,
            material,
            Transform::from_translation(bolt.pos),
        );
    }
    for (entity, grenade) in &grenades {
        let (mesh, material) = &props.grenade;
        add(
            entity,
            mesh,
            material,
            Transform::from_translation(grenade.pos),
        );
    }
    for (entity, drum) in &barrels {
        let (mesh, material) = &props.barrel;
        add(
            entity,
            mesh,
            material,
            Transform::from_translation(drum.pos),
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

/// Keeps projectile, barrel and hazard visuals in step, with their trails.
fn move_projectiles(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    kit: Res<Kit>,
    mut particles: ResMut<Particles>,
    mut bolts: Query<(&Bolt, &mut Transform), With<AreaMesh>>,
    mut grenades: Query<(&Grenade, &mut Transform), (With<AreaMesh>, Without<Bolt>)>,
    mut barrels: Query<(&Barrel, &mut Transform), (Without<Bolt>, Without<Grenade>)>,
    mut hazards: Query<
        (&Hazard, &mut Transform, &mut Mesh3d),
        (Without<Bolt>, Without<Grenade>, Without<Barrel>),
    >,
    mut waves: Query<
        (&Wave, &mut Transform),
        (
            Without<Bolt>,
            Without<Grenade>,
            Without<Barrel>,
            Without<Hazard>,
        ),
    >,
) {
    let dt = time.delta_secs();
    let alpha = fixed.overstep_fraction();
    let trail = |ramp, size, life, gravity| Spray {
        ramp,
        count: 1,
        spread: 0.35,
        size,
        life,
        gravity,
        drag: 2.0,
    };
    for (bolt, mut transform) in &mut bolts {
        transform.translation = bolt.previous_pos.lerp(bolt.pos, alpha);
        transform.rotate_local_z(dt * 9.0);
        transform.rotate_local_x(dt * 7.0);
        if dt > 0.0 {
            let spray = if bolt.attack == Attack::Spit {
                trail(Ramp::Bile, 0.06, 0.3, 5.0)
            } else {
                trail(Ramp::Spark, 0.05, 0.25, 0.0)
            };
            particles.spray(transform.translation, Vec3::ZERO, spray);
        }
    }
    for (grenade, mut transform) in &mut grenades {
        transform.translation = grenade.pos;
        transform.rotate_local_x(dt * 8.0);
        if dt > 0.0 {
            let spray = trail(Ramp::Smoke, 0.07, 0.5, -1.0);
            particles.spray(grenade.pos, Vec3::ZERO, spray);
        }
    }
    for (drum, mut transform) in &mut barrels {
        transform.translation = drum.previous_pos.lerp(drum.pos, alpha);
        if drum.velocity.length_squared() > 1.0 && dt > 0.0 {
            transform.rotate_y(dt * 11.0);
            let spray = trail(Ramp::Spark, 0.035, 0.3, 9.0);
            particles.spray(transform.translation + Vec3::Y * 0.05, Vec3::Y, spray);
        }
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
        if hazard.arming <= 0.0 && dt > 0.0 {
            let angle = fastrand::f32() * std::f32::consts::TAU;
            let out = fastrand::f32().sqrt() * hazard.radius;
            let at = hazard.pos + Vec3::new(angle.cos() * out, 0.1, angle.sin() * out);
            let ramp = match hazard.kind {
                HazardKind::Sulfur => Ramp::Fire,
                HazardKind::Vent => Ramp::Dust,
            };
            particles.spray(at, Vec3::Y * 2.0, trail(ramp, 0.1, 0.5, -2.0));
        }
    }
    for (wave, mut transform) in &mut waves {
        transform.scale = Vec3::new(wave.radius, 0.35, wave.radius);
        if dt > 0.0 {
            for _ in 0..4 {
                let angle = fastrand::f32() * std::f32::consts::TAU;
                let out = Vec3::new(angle.cos(), 0.0, angle.sin());
                let spray = trail(Ramp::Dust, 0.09, 0.45, 4.0);
                particles.spray(wave.center + out * wave.radius, Vec3::Y * 2.0, spray);
            }
        }
    }
}

/// Draws everything that moves in the arena.
pub struct ActorPlugin;

impl Plugin for ActorPlugin {
    /// Registers model construction and actor systems.
    fn build(&self, app: &mut App) {
        app.add_observer(drop_telegraph)
            .add_systems(Startup, build)
            .add_systems(
                Update,
                (
                    (
                        spawn_monsters,
                        monster_events,
                        animate_monsters.run_if(world_moving),
                        animate_gibs.run_if(world_moving),
                    )
                        .chain(),
                    dress_projectiles,
                    telegraphs.run_if(world_moving),
                    move_projectiles.run_if(world_moving),
                ),
            )
            // A new arena starts clean, whether by restart or by moving on.
            .add_systems(
                Update,
                clear
                    .run_if(resource_exists_and_changed::<Arena>)
                    .before(spawn_monsters),
            )
            .add_systems(OnEnter(Screen::MainMenu), clear)
            .add_systems(OnExit(Screen::GameOver), clear);
    }
}
