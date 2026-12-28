//! Monsters and what is left of them, projectiles, barrels and attack warnings.

use prodigon_sim::gear::Shrine;
use std::collections::{HashMap, HashSet};

use bevy::{camera::visibility::NoFrustumCulling, prelude::*};
use prodigon_sim::enemy::Strain;
use prodigon_sim::{
    arena::Arena,
    director::Director,
    enemy::{
        AiState, Attack, BURST_RADIUS, Body, Enemy, Nap, Rider, SNIPE_LOCK, Species, Trait,
        limbs::Part,
    },
    events::SimEvent,
    hazards::{Bolt, Grenade, Hazard, HazardKind, Wave},
    player::Player,
    props::{Prop, PropKind},
    tuning::player as pt,
};

use super::{
    RetroMaterial, RetroParams,
    fx::{Decals, Mark, Particles, Ramp, Spray},
    geometry::{band, ring, unit_cube},
    model::{BONES, Bone, Model, Pose},
    monsters::{Anim, DEATH_FRAMES, Kind, body as monster_body, mark, pose, rig, scale, tile},
    props, skins,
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
    /// One per elite trait.
    marks: Vec<Handle<Mesh>>,
    /// What each strain is crusted with.
    strains: Vec<Shape>,
    /// Each parasite, as it looks on a back.
    riders: Vec<Shape>,
}

type Shape = (Handle<Mesh>, Handle<RetroMaterial>);

/// The models of things that are not monsters.
#[derive(Resource)]
struct Shapes {
    bolt: Shape,
    spit: Shape,
    grenade: Shape,
    standing: Vec<Shape>,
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
        band: meshes.add(band()),
        sulfur,
        copper,
    });

    let mut skin = |material: &mut Assets<RetroMaterial>, species| {
        let texture = images.add(image(skins::SIZE, skins::SIZE, skins::paint(species)));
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
        marks: Vec::new(),
        strains: Vec::new(),
        riders: Vec::new(),
        chunks: (0..3)
            .map(|i| meshes.add(chunk(i).mesh(&rest, Vec3::ONE)))
            .collect(),
    };
    for species in Species::ALL {
        let body = monster_body(species);
        let (texture, material) = skin(&mut materials, species);
        let head = body
            .severed(&[Bone::Head, Bone::Jaw])
            .centred_on(Bone::Head);
        let limb = body.severed(&[Bone::ForeL]).centred_on(Bone::ForeL);
        bestiary.heads.push(meshes.add(head.mesh(&rest, Vec3::ONE)));
        bestiary.limbs.push(meshes.add(limb.mesh(&rest, Vec3::ONE)));
        bestiary.meat.push(material);
        bestiary.bodies.push((body, texture));
    }
    bestiary.strains = Strain::ALL
        .into_iter()
        .map(|strain| {
            let (color, glow) = match strain {
                Strain::Scorched => ([236, 112, 30], 0.7),
                Strain::Drowned => ([52, 150, 140], 0.25),
                Strain::Rimed => ([190, 220, 236], 0.35),
                Strain::Rotten => ([134, 168, 40], 0.3),
                Strain::Ironclad => ([120, 122, 130], 0.0),
                Strain::Frenzied => ([200, 30, 20], 0.6),
            };
            (
                meshes.add(crust(strain).mesh(&rest, Vec3::ONE)),
                materials.add(solid(&textures, color, glow)),
            )
        })
        .collect();
    bestiary.riders = [
        Species::Skullcap,
        Species::Spinegraft,
        Species::Swellworm,
        Species::Splitlouse,
    ]
    .into_iter()
    .map(|species| {
        let (_, material) = skin(&mut materials, species);
        (
            meshes.add(monster_body(species).mesh(&rest, Vec3::ONE)),
            material,
        )
    })
    .collect();
    bestiary.marks = Trait::ALL
        .into_iter()
        .map(|t| meshes.add(mark(t).mesh(&rest, Vec3::ONE)))
        .collect();
    let mut make = |model: Model, species: Species| {
        (
            meshes.add(model.mesh(&rest, Vec3::ONE)),
            bestiary.meat[species as usize].clone(),
        )
    };
    commands.insert_resource(Shapes {
        bolt: make(bolt_model(), Species::Warden),
        spit: make(spit_model(), Species::Retcher),
        grenade: make(grenade_model(), Species::Warden),
        standing: props::KINDS
            .iter()
            .map(|&kind| make(props::model(kind), Species::Hulk))
            .collect(),
    });
    commands.insert_resource(bestiary);
}

/// The visible body of an enemy. It outlives the enemy to fall and lie there.
#[derive(Component)]
struct Monster {
    /// The enemy being mirrored; none once it is a corpse.
    source: Option<Entity>,
    species: Species,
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
    /// A bit for every bone shot off it.
    gone: u16,
    /// Skid left over from the killing blow.
    slide: Vec3,
    /// How fast a corpse is dropping.
    fall: f32,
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
    level: Res<world::LevelLights>,
    // The range's dummies are drawn as straw figures, not as monsters.
    enemies: Query<(Entity, &Enemy, &Body), Without<prodigon_sim::base::Dummy>>,
    dressed: Query<&Monster>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
) {
    // By what is missing rather than what is new, so that an enemy whose body
    // was cleared away with the screen gets one again.
    let dressed: HashSet<Entity> = dressed.iter().filter_map(|m| m.source).collect();
    for (source, enemy, body) in &enemies {
        if dressed.contains(&source) {
            continue;
        }
        let species = enemy.species;
        let kind = rig(species);
        let (model, texture) = &bestiary.bodies[species as usize];
        let light = world::light_at(&level, &arena, body.pos);
        let mesh = meshes.add(model.mesh(&pose(kind, Anim::Idle, 0), light));
        let material = materials.add(RetroMaterial {
            params: RetroParams::default(),
            texture: texture.clone(),
        });
        // Marks ride on the body, stretched to its size.
        let size = body_scale(species, body.height, false);
        let fit = Vec3::new(body.radius * 2.0, body.height / 2.0, body.radius * 2.0) / size;
        let marks: Vec<_> = enemy
            .traits
            .iter()
            .map(|t| {
                (
                    Mark_(t),
                    Mesh3d(bestiary.marks[t as usize].clone()),
                    MeshMaterial3d(bestiary.meat[species as usize].clone()),
                    Transform::from_scale(fit),
                )
            })
            .collect();
        let mut spawned = commands.spawn((
            Monster {
                source: Some(source),
                species,
                kind,
                anim: Anim::Idle,
                since: 0.0,
                stride: 0.0,
                drawn: None,
                flash: 0.0,
                gone: 0,
                mesh: mesh.clone(),
                material: material.clone(),
                slide: Vec3::ZERO,
                fall: 0.0,
            },
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::from_translation(body.pos)
                .with_rotation(Quat::from_rotation_y(body.yaw))
                .with_scale(size),
            NoFrustumCulling,
            Visibility::default(),
        ));
        spawned.with_children(|parent| {
            for mark in marks {
                parent.spawn(mark);
            }
        });
    }
}

/// The sign of one elite trait.
#[derive(Component)]
struct Mark_(Trait);

/// The crust of a strain.
#[derive(Component)]
struct Crust;

/// The parasite seen riding a monster.
#[derive(Component)]
struct Rode {
    /// It leaves the body when its host drops.
    crawls: bool,
}

/// Shows the strain, the rider and any swelling of each monster.
fn show_state(
    mut commands: Commands,
    bestiary: Res<Bestiary>,
    enemies: Query<(&Enemy, &Body)>,
    monsters: Query<(Entity, &Monster, Option<&Children>)>,
    crusts: Query<(), With<Crust>>,
    mut riders: Query<&mut Rode>,
) {
    for (entity, monster, children) in &monsters {
        let Some(Ok((enemy, body))) = monster.source.map(|s| enemies.get(s)) else {
            continue;
        };
        let species = monster.species;
        let size = body_scale(species, body.height, false);
        let fit = Vec3::new(body.radius * 2.0, body.height / 2.0, body.radius * 2.0) / size;
        let kids: Vec<Entity> = children.map(|c| c.iter().collect()).unwrap_or_default();
        let crust = kids.iter().copied().find(|&c| crusts.contains(c));
        // Ice and plate fall away once broken.
        let shelled = enemy.strain.is_some_and(|s| s.shell() > 0.0) && enemy.shell <= 0.0;
        match (enemy.strain, crust) {
            (Some(_), Some(old)) if shelled => commands.entity(old).despawn(),
            (Some(strain), None) if !shelled => {
                let (mesh, material) = bestiary.strains[strain as usize].clone();
                commands.entity(entity).with_child((
                    Crust,
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                    Transform::from_scale(fit),
                ));
            }
            _ => {}
        }
        // A skullcap that has stood its host up lets go when the host falls.
        let crawls = enemy.rider == Some(Rider::Skullcap) && enemy.risen;
        for &kid in &kids {
            if let Ok(mut rode) = riders.get_mut(kid) {
                rode.crawls = crawls;
            }
        }
        if let Some(rider) = enemy.rider
            && !kids.iter().any(|&c| riders.contains(c))
            && let Some(parasite) = Species::ALL
                .into_iter()
                .find(|s| s.spec().rides == Some(rider))
        {
            let (mesh, material) = bestiary.riders[rider as usize].clone();
            let back = Vec3::new(0.0, body.height * 0.62, 0.22) / size;
            commands.entity(entity).with_child((
                Rode { crawls },
                Mesh3d(mesh),
                MeshMaterial3d(material),
                Transform::from_translation(back).with_scale(scale(parasite) / size),
            ));
        }
    }
}

/// The size of a living body, matching its hitbox; sleepers are slumped.
fn body_scale(species: Species, height: f32, slumped: bool) -> Vec3 {
    let mut size = scale(species) * (height / species.spec().height);
    if slumped {
        size.y *= 0.62;
    }
    size
}

/// Drops a corpse toward the floor, and says whether it has just landed.
fn drop_corpse(at: &mut Vec3, speed: &mut f32, floor: f32, dt: f32) -> bool {
    if at.y <= floor || dt == 0.0 {
        return false;
    }
    *speed += pt::GRAVITY * dt;
    at.y = (at.y - *speed * dt).max(floor);
    let landed = at.y == floor;
    if landed {
        *speed = 0.0;
    }
    landed
}

/// Spikes, shards or lumps built around a body one metre wide and two tall.
fn crust(strain: Strain) -> Model {
    let mut model = prop();
    let mut rng = fastrand::Rng::with_seed(strain as u64 + 71);
    let count = if strain == Strain::Ironclad { 7 } else { 11 };
    for _ in 0..count {
        let angle = rng.f32() * std::f32::consts::TAU;
        let at = Vec3::new(
            angle.cos() * 0.34,
            0.6 + rng.f32() * 1.15,
            angle.sin() * 0.34,
        );
        let out = Vec3::new(angle.cos(), 0.3, angle.sin());
        match strain {
            Strain::Ironclad => model.block(0, Bone::Hips, at, Vec3::splat(0.25)),
            Strain::Drowned | Strain::Rotten => model.block(0, Bone::Hips, at, Vec3::splat(0.13)),
            _ => model.spike(0, Bone::Hips, at, at + out * 0.3, 0.07),
        }
    }
    model
}

/// Tears a monster into its head, limbs and meat.
fn scatter(commands: &mut Commands, bestiary: &Bestiary, species: Species, at: Vec3, dir: Vec3) {
    let spec = species.spec();
    let (size, height) = (spec.height * 0.6 + 0.2, spec.height * 0.6);
    let i = species as usize;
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

/// The bones that leave with a part.
fn bones(part: Part) -> u16 {
    let pair = match part {
        Part::Head => [Bone::Head, Bone::Jaw],
        Part::ArmL => [Bone::ArmL, Bone::ForeL],
        Part::ArmR => [Bone::ArmR, Bone::ForeR],
        Part::LegL => [Bone::LegL, Bone::ShinL],
        Part::LegR => [Bone::LegR, Bone::ShinR],
    };
    pair.iter().fold(0, |mask, &bone| mask | 1 << bone as u16)
}

/// Sends a torn off part flying, with a spray of meat behind it.
fn sever(
    commands: &mut Commands,
    bestiary: &Bestiary,
    species: Species,
    part: Part,
    at: Vec3,
    dir: Vec3,
) {
    let spec = species.spec();
    let i = species as usize;
    let piece = match part {
        Part::Head => &bestiary.heads[i],
        _ => &bestiary.limbs[i],
    };
    let random = || fastrand::f32() * 2.0 - 1.0;
    let push = dir.with_y(0.0).normalize_or_zero();
    for (mesh, size) in std::iter::once((piece, spec.height * 0.6 + 0.2))
        .chain(bestiary.chunks.iter().map(|c| (c, 0.5)))
    {
        let velocity = push * (2.0 + fastrand::f32() * 4.0)
            + Vec3::new(random() * 2.5, 2.5 + fastrand::f32() * 3.0, random() * 2.5);
        commands.spawn((
            Gib {
                velocity,
                spin: Vec3::new(random(), random(), random()) * 11.0,
                age: 0.0,
            },
            Mesh3d(mesh.clone()),
            MeshMaterial3d(bestiary.meat[i].clone()),
            Transform::from_translation(at).with_scale(Vec3::splat(size)),
        ));
    }
}

/// Flashes, kills and gibs bodies as the simulation reports them.
fn monster_events(
    mut commands: Commands,
    mut events: MessageReader<SimEvent>,
    bestiary: Res<Bestiary>,
    mut monsters: Query<(Entity, &mut Monster, &mut Transform)>,
    gibs: Query<(Entity, &Gib)>,
    riders: Query<(Entity, &Rode, &ChildOf)>,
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
            SimEvent::PartLost {
                entity,
                species,
                part,
                pos,
                dir,
            } => {
                for (_, mut monster, _) in &mut monsters {
                    if monster.source == Some(entity) {
                        monster.gone |= bones(part);
                        monster.drawn = None;
                    }
                }
                sever(&mut commands, &bestiary, species, part, pos, dir);
            }
            SimEvent::CorpseGibbed { pos, species } => {
                // The body nearest that spot is the one that goes.
                let body = monsters
                    .iter()
                    .filter(|(_, m, _)| m.source.is_none() && m.species == species)
                    .map(|(e, _, t)| (e, t.translation.distance(pos)))
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((visual, distance)) = body
                    && distance < 2.0
                {
                    commands.entity(visual).despawn();
                    scatter(&mut commands, &bestiary, species, pos, Vec3::Y);
                }
            }
            SimEvent::Raised { pos, corpse: true } => {
                // Whoever got up is no longer lying there.
                let body = monsters
                    .iter()
                    .filter(|(_, m, _)| m.source.is_none())
                    .map(|(e, _, t)| (e, t.translation.distance(pos)))
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((visual, distance)) = body
                    && distance < 2.0
                {
                    commands.entity(visual).try_despawn();
                }
            }
            SimEvent::EnemyKilled {
                entity,
                pos,
                dir,
                gib,
                ..
            } => {
                for (visual, mut monster, mut transform) in &mut monsters {
                    if monster.source != Some(entity) {
                        continue;
                    }
                    if gib {
                        commands.entity(visual).despawn();
                        scatter(&mut commands, &bestiary, monster.species, pos, dir);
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
                    // Off the perch and upright again, to fall from there.
                    let yaw = transform.rotation.to_euler(EulerRot::YXZ).0;
                    transform.rotation = Quat::from_rotation_y(yaw);
                    transform.translation.y = pos.y;
                    for (rider, rode, host) in &riders {
                        if rode.crawls && host.parent() == visual {
                            commands.entity(rider).despawn();
                        }
                    }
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
            SimEvent::SectorStarted { .. } | SimEvent::Extracted => {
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
    level: Res<world::LevelLights>,
    // What light fell on each monster, and where it stood at the time.
    mut lit: Local<HashMap<Entity, (u64, Vec3, Vec3)>>,
    enemies: Query<(&Enemy, &Body)>,
    mut monsters: Query<(Entity, &mut Monster, &mut Transform, &ViewVisibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
) {
    let dt = time.delta_secs();
    for (entity, mut monster, mut transform, seen) in &mut monsters {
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
                if enemy.perched {
                    // Hanging upside down, feet to the ceiling.
                    transform.translation.y += body.height;
                    transform.rotate_local_z(std::f32::consts::PI);
                }
                // Sleepers are slumped where they are.
                let slumped = matches!(enemy.nap, Some(Nap::Asleep | Nap::Due(_)));
                transform.scale =
                    body_scale(monster.species, body.height, slumped && !enemy.perched);
                // Limbs can be mended as well as lost.
                let gone = Part::ALL
                    .into_iter()
                    .filter(|&part| enemy.limbs.lost(part))
                    .fold(0, |mask, part| mask | bones(part));
                if gone != monster.gone {
                    monster.gone = gone;
                    monster.drawn = None;
                }
                let lame = |part| enemy.limbs.lost(part);
                if lame(Part::LegL) || lame(Part::LegR) {
                    transform.translation.y -= 0.22;
                    let side = if lame(Part::LegL) { 0.3 } else { -0.3 };
                    transform.rotate_local_z(side);
                }
                speed = body.velocity.xz().length();
                anim_of(enemy, speed)
            }
            None => {
                transform.translation += monster.slide * dt;
                monster.slide *= (1.0 - 6.0 * dt).max(0.0);
                let floor = arena.floor_at(transform.translation);
                if drop_corpse(&mut transform.translation, &mut monster.fall, floor, dt) {
                    // Lit again for where it came to rest.
                    monster.drawn = None;
                }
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
        // A body nobody can see keeps its last pose, which saves rebuilding
        // and uploading a mesh for every monster in the level.
        if monster.drawn != Some(key) && (monster.drawn.is_none() || seen.get()) {
            monster.drawn = Some(key);
            let at = transform.translation;
            let mut light = match lit.get(&entity) {
                Some(&(id, from, light)) if id == level.id() && from.distance(at) < 0.5 => light,
                _ => {
                    let light = world::light_at(&level, &arena, at);
                    lit.insert(entity, (level.id(), at, light));
                    light
                }
            };
            if monster.source.is_none() {
                light *= 0.75;
            }
            if let Some(mut mesh) = meshes.get_mut(&monster.mesh) {
                let mut posed = pose(monster.kind, anim, frame);
                posed.gone = monster.gone;
                bestiary.bodies[monster.species as usize]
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
    let (low, high) = (arena.min + 0.1, arena.max - 0.1);
    at.xz().cmplt(low).any()
        || at.xz().cmpgt(high).any()
        || arena
            .solids(at.xz(), at.xz())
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
        let floor = arena.floor_at(transform.translation) + 0.09 * transform.scale.y;
        if next.y < floor {
            next.y = floor;
            if gib.velocity.y < -3.5 {
                let splat = next.with_y(arena.floor_at(transform.translation));
                decals.add(Mark::Splat, splat, Vec3::Y, 0.45, 0.85);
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

/// Ground rings and aim lines shown during a wind-up.
#[derive(Component)]
struct Telegraph(Vec<Entity>);

/// Where a line attack is pointed, from the body outwards.
fn fan(from: Vec3, toward: Vec3, turns: [f32; 3], length: f32) -> [Transform; 3] {
    let ahead = toward.with_y(0.0).normalize_or(Vec3::Z);
    turns.map(|turn| {
        let way = Quat::from_rotation_y(turn) * ahead;
        line(from, way * length, 0.012)
    })
}

/// A thin beam from a point.
fn line(from: Vec3, delta: Vec3, width: f32) -> Transform {
    Transform::from_translation(from + delta * 0.5)
        .looking_to(delta.normalize_or(Vec3::Z), Vec3::Y)
        .with_scale(Vec3::new(width, width, delta.length()))
}

/// Shows where a winding-up attack will land.
fn telegraphs(
    mut commands: Commands,
    kit: Res<Kit>,
    player: Res<Player>,
    arena: Res<Arena>,
    director: Res<Director>,
    enemies: Query<(Entity, &Enemy, &Body, Option<&Telegraph>)>,
    bodies: Query<&Body>,
    mut shapes: Query<&mut Transform, Without<Body>>,
) {
    let ring = |at: Vec3, radius: f32, material: &Handle<RetroMaterial>| {
        let at = at.with_y(arena.floor_at(at) + 0.05);
        let transform = Transform::from_translation(at).with_scale(Vec3::new(radius, 1.0, radius));
        (kit.ring.clone(), material.clone(), transform)
    };
    let beam = |transform: Transform, material: &Handle<RetroMaterial>| {
        (kit.cube.clone(), material.clone(), transform)
    };
    for (entity, enemy, body, telegraph) in &enemies {
        let winding = enemy.state == AiState::Approach && enemy.windup > 0.0;
        // Whoever it is after: another monster when provoked, else the player.
        let (feet, middle) = enemy
            .grudge
            .and_then(|(foe, _)| bodies.get(foe).ok())
            .map_or((player.pos, player.center()), |foe| (foe.pos, foe.center()));
        let from = body.center();
        let spec = enemy.attack.spec();
        let wanted: Vec<_> = match enemy.attack {
            _ if !winding => Vec::new(),
            Attack::Shockwave | Attack::Slam => {
                vec![ring(body.pos, spec.commit_range + 1.0, &kit.copper)]
            }
            Attack::Burst => {
                let radius = BURST_RADIUS * director.blast_scale() + pt::RADIUS;
                vec![ring(body.pos, radius, &kit.copper)]
            }
            // One ring for each patch of sulfur.
            Attack::Barrage => {
                let side = (middle - from).cross(Vec3::Y).normalize_or_zero() * 3.6;
                let radius = 2.0 * (1.6 - enemy.progress() * 0.6);
                [Vec3::ZERO, side, -side]
                    .map(|offset| ring(feet + offset, radius, &kit.sulfur))
                    .into()
            }
            Attack::Leap => vec![ring(feet, 2.0, &kit.copper)],
            Attack::Rain => vec![ring(feet, 7.8, &kit.copper)],
            Attack::Flood => vec![ring(body.pos, body.radius + 6.8, &kit.sulfur)],
            Attack::Spiral => vec![ring(body.pos, body.radius + 1.5, &kit.sulfur)],
            Attack::Summon => vec![ring(body.pos, body.radius + 1.5, &kit.copper)],
            Attack::Sweep => fan(from, middle - from, [-0.7, 0.0, 0.7], 8.0)
                .map(|t| beam(t, &kit.sulfur))
                .into(),
            Attack::Volley => fan(from, middle - from, [-0.56, 0.0, 0.56], 8.0)
                .map(|t| beam(t, &kit.sulfur))
                .into(),
            // A sighting line that thickens until the shot commits.
            Attack::Bolt | Attack::Snipe | Attack::Hook | Attack::Charge => {
                let mut width = 0.008 + 0.022 * enemy.progress();
                let mut material = &kit.sulfur;
                let mut delta = middle - from;
                if enemy.attack == Attack::Hook {
                    // The line only ever drags the player.
                    delta = player.center() - from;
                    material = &kit.copper;
                } else if enemy.attack == Attack::Snipe {
                    if let Ok(way) = Dir3::new(enemy.aim) {
                        delta = *way * delta.length();
                    }
                    if enemy.windup > spec.windup - SNIPE_LOCK {
                        // Locked: it will fire here whatever its mark does.
                        width = 0.05;
                        material = &kit.copper;
                    }
                }
                vec![beam(line(from, delta * 0.9, width), material)]
            }
            _ => Vec::new(),
        };
        if let Some(Telegraph(children)) = telegraph {
            if children.len() == wanted.len() {
                for (&child, (_, material, transform)) in children.iter().zip(wanted) {
                    if let Ok(mut current) = shapes.get_mut(child) {
                        *current = transform;
                        commands.entity(child).insert(MeshMaterial3d(material));
                    }
                }
                continue;
            }
            // Removing it takes the old shapes with it.
            commands.entity(entity).remove::<Telegraph>();
        }
        if wanted.is_empty() {
            continue;
        }
        let children = wanted
            .into_iter()
            .map(|(mesh, material, transform)| {
                commands
                    .spawn((Mesh3d(mesh), MeshMaterial3d(material), transform))
                    .id()
            })
            .collect();
        commands.entity(entity).insert(Telegraph(children));
    }
}

/// Removes the telegraph of an enemy that died mid wind-up.
fn drop_telegraph(
    removed: On<Remove<Telegraph>>,
    telegraphs: Query<&Telegraph>,
    mut commands: Commands,
) {
    if let Ok(Telegraph(children)) = telegraphs.get(removed.entity) {
        for &child in children {
            commands.entity(child).try_despawn();
        }
    }
}

/// Visual companion of a projectile, barrel, hazard or shockwave.
#[derive(Component)]
struct AreaMesh;

/// Gives new projectiles, barrels and hazards their visuals.
fn dress_projectiles(
    mut commands: Commands,
    kit: Res<Kit>,
    props: Res<Shapes>,
    bolts: Query<(Entity, &Bolt), Added<Bolt>>,
    grenades: Query<(Entity, &Grenade), Added<Grenade>>,
    barrels: Query<(Entity, &Prop), Added<Prop>>,
    hazards: Query<(Entity, &Hazard), Added<Hazard>>,
    waves: Query<(Entity, &Wave), Added<Wave>>,
    shrines: Query<(Entity, &Shrine), Added<Shrine>>,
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
        let (mesh, material) = if matches!(bolt.attack, Attack::Spit | Attack::Glob) {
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
    for (entity, shrine) in &shrines {
        let (mesh, material) = &props.bolt;
        add(
            entity,
            mesh,
            material,
            Transform::from_translation(shrine.pos + Vec3::Y * 0.9).with_scale(Vec3::splat(2.6)),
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
        let (mesh, material) = &props.standing[drum.kind as usize];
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
            HazardKind::Vent | HazardKind::Steam | HazardKind::Rain => &kit.copper,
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
    mut particles: ResMut<Particles>,
    mut bolts: Query<(&Bolt, &mut Transform), With<AreaMesh>>,
    mut grenades: Query<(&Grenade, &mut Transform), (With<AreaMesh>, Without<Bolt>)>,
    mut barrels: Query<(&Prop, &mut Transform), (Without<Bolt>, Without<Grenade>)>,
    mut hazards: Query<(&Hazard, &mut Transform), (Without<Bolt>, Without<Grenade>, Without<Prop>)>,
    mut waves: Query<
        (&Wave, &mut Transform),
        (
            Without<Bolt>,
            Without<Grenade>,
            Without<Prop>,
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
        match drum.kind {
            // Rises slowly and comes down all at once.
            PropKind::Crusher => {
                let up = (drum.stamp() * 1.6).min(1.0);
                let fall = ((drum.stamp() - 0.92) / 0.08).max(0.0);
                transform.translation.y += 3.2 * up * (1.0 - fall);
            }
            PropKind::Turret if drum.armed > 0.0 => transform.rotate_y(dt * 4.0),
            _ => {}
        }
        if drum.velocity.length_squared() > 1.0 && dt > 0.0 {
            transform.rotate_y(dt * 11.0);
            let spray = trail(Ramp::Spark, 0.035, 0.3, 9.0);
            particles.spray(transform.translation + Vec3::Y * 0.05, Vec3::Y, spray);
        }
    }
    for (hazard, mut transform) in &mut hazards {
        transform.scale = Vec3::new(hazard.radius, 1.0, hazard.radius);
        // A rim marks the ground; once it hurts, what rises from it fills it.
        if hazard.arming <= 0.0 && dt > 0.0 {
            let (ramp, size) = match hazard.kind {
                HazardKind::Sulfur => (Ramp::Fire, 0.13),
                HazardKind::Vent | HazardKind::Steam | HazardKind::Rain => (Ramp::Dust, 0.16),
            };
            for _ in 0..(hazard.radius * 3.0).ceil() as u32 {
                let angle = fastrand::f32() * std::f32::consts::TAU;
                let out = fastrand::f32().sqrt() * hazard.radius;
                let at = hazard.pos + Vec3::new(angle.cos() * out, 0.1, angle.sin() * out);
                particles.spray(at, Vec3::Y * 2.0, trail(ramp, size, 0.55, -2.0));
            }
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

/// Whether a different level has been loaded since the last check.
pub(super) fn new_level(arena: Res<Arena>, mut last: Local<Option<u64>>) -> bool {
    last.replace(arena.id) != Some(arena.id)
}

/// Takes the glowing ring off a monster whose ward has been broken.
fn shed_wards(
    mut commands: Commands,
    enemies: Query<&Enemy>,
    monsters: Query<&Monster>,
    marks: Query<(Entity, &Mark_, &ChildOf)>,
) {
    for (entity, mark, parent) in &marks {
        let Ok(source) = monsters.get(parent.parent()).map(|m| m.source) else {
            continue;
        };
        let warded = source
            .and_then(|s| enemies.get(s).ok())
            .is_some_and(|e| e.traits.has(Trait::Warded));
        if mark.0 == Trait::Warded && !warded {
            commands.entity(entity).despawn();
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
                        shed_wards,
                        show_state,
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
            .add_systems(Update, clear.run_if(new_level).before(spawn_monsters))
            .add_systems(OnEnter(Screen::MainMenu), clear)
            .add_systems(OnExit(Screen::GameOver), clear);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_keeps_its_hitbox_height_and_a_corpse_lands() {
        let species = Species::Bellkeeper;
        let height = species.spec().height;
        assert_eq!(body_scale(species, height, false), scale(species));
        assert_eq!(body_scale(species, height, true).y, scale(species).y * 0.62);

        let (mut at, mut speed) = (Vec3::Y * 3.0, 0.0);
        let landings = (0..120)
            .filter(|_| drop_corpse(&mut at, &mut speed, 0.0, 1.0 / 60.0))
            .count();
        assert_eq!((at.y, landings), (0.0, 1));
    }
}
