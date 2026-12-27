//! What the player's weapons leave in the world: projectiles, slag and fuel
//! patches, arc rods and lightning.

use bevy::prelude::*;
use prodigon_sim::{
    base::{Base, Station},
    events::SimEvent,
    loot::Pickup,
    weapons::{Gun, Patch, PatchKind, Shot, ShotKind},
};

use super::{
    RetroMaterial, RetroParams,
    fx::{Particles, Ramp, Spray},
    guns,
    model::Pose,
    textures::image,
};
use crate::{campaign::Campaign, flow::world_moving};

const KINDS: [ShotKind; 8] = [
    ShotKind::Spike,
    ShotKind::Slag,
    ShotKind::Saw,
    ShotKind::Harpoon,
    ShotKind::Scrap,
    ShotKind::Limpet,
    ShotKind::Skull,
    ShotKind::Orb,
];

#[derive(Resource)]
struct Kit {
    material: Handle<RetroMaterial>,
    shots: Vec<Handle<Mesh>>,
    rod: Handle<Mesh>,
}

#[derive(Component)]
struct Drawn;

fn build(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
) {
    let material = materials.add(RetroMaterial {
        params: RetroParams::default(),
        texture: images.add(image(guns::SIZE, guns::SIZE, guns::paint())),
    });
    let rest = Pose::default();
    let light = Vec3::splat(1.5);
    let shots = KINDS
        .iter()
        .map(|&kind| meshes.add(guns::projectile(kind).mesh(&rest, light)))
        .collect();
    let rod = meshes.add(guns::rod().mesh(&rest, light));
    commands.insert_resource(Kit {
        material,
        shots,
        rod,
    });
}

/// Gives new projectiles and rods their meshes.
fn dress(
    mut commands: Commands,
    kit: Res<Kit>,
    shots: Query<(Entity, &Shot), Added<Shot>>,
    patches: Query<(Entity, &Patch), Added<Patch>>,
) {
    for (entity, shot) in &shots {
        let slot = KINDS.iter().position(|&k| k == shot.kind).unwrap_or(0);
        commands.entity(entity).insert((
            Drawn,
            Mesh3d(kit.shots[slot].clone()),
            MeshMaterial3d(kit.material.clone()),
            Transform::from_translation(shot.pos),
        ));
    }
    for (entity, patch) in &patches {
        if patch.kind == PatchKind::Rod {
            commands.entity(entity).insert((
                Drawn,
                Mesh3d(kit.rod.clone()),
                MeshMaterial3d(kit.material.clone()),
                Transform::from_translation(patch.pos),
            ));
        }
    }
}

fn animate(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    mut particles: ResMut<Particles>,
    mut shots: Query<(&Shot, &mut Transform), With<Drawn>>,
    patches: Query<&Patch>,
    mut budget: Local<f32>,
) {
    let alpha = fixed.overstep_fraction();
    let dt = time.delta_secs();
    let speck = |ramp, size, life, gravity, spread| Spray {
        ramp,
        count: 1,
        spread,
        size,
        life,
        gravity,
        drag: 2.0,
    };
    for (shot, mut transform) in &mut shots {
        transform.translation = shot.previous.lerp(shot.pos, alpha);
        match shot.kind {
            ShotKind::Saw => transform.rotate_y(dt * 26.0),
            ShotKind::Orb | ShotKind::Slag | ShotKind::Scrap => {
                transform.rotate_x(dt * 4.0);
                transform.rotate_y(dt * 3.0);
            }
            ShotKind::Limpet => {}
            _ => {
                if let Ok(dir) = Dir3::new(shot.velocity) {
                    transform.look_to(dir, Vec3::Y);
                }
            }
        }
        let trail = match shot.kind {
            ShotKind::Orb => Some(speck(Ramp::Flame, 0.3, 0.45, -1.0, 2.4)),
            ShotKind::Slag => Some(speck(Ramp::Slag, 0.08, 0.35, 6.0, 0.6)),
            ShotKind::Skull => Some(speck(Ramp::Teleport, 0.05, 0.3, -1.0, 0.4)),
            ShotKind::Spike | ShotKind::Harpoon => Some(speck(Ramp::Spark, 0.03, 0.15, 0.0, 0.2)),
            _ => None,
        };
        if let Some(spray) = trail.filter(|_| dt > 0.0 && shot.stuck.is_none()) {
            particles.spray(transform.translation, Vec3::ZERO, spray);
        }
    }

    *budget += dt * 30.0;
    while *budget >= 1.0 {
        *budget -= 1.0;
        for patch in &patches {
            let angle = fastrand::f32() * std::f32::consts::TAU;
            let out = fastrand::f32().sqrt() * patch.radius;
            let at = patch.pos + Vec3::new(angle.cos() * out, 0.05, angle.sin() * out);
            match patch.kind {
                PatchKind::Slag => {
                    particles.spray(at, Vec3::Y * 0.9, speck(Ramp::Flame, 0.09, 0.4, -2.0, 0.3));
                    particles.spray(at, Vec3::ZERO, speck(Ramp::Slag, 0.14, 0.3, 0.0, 0.05));
                }
                PatchKind::Fuel => {
                    particles.spray(at, Vec3::ZERO, speck(Ramp::Bile, 0.1, 0.5, 0.0, 0.05));
                }
                PatchKind::Rod => {
                    let tip = patch.pos + Vec3::Y * 1.46;
                    particles.spray(tip, Vec3::Y, speck(Ramp::Beam, 0.03, 0.15, 3.0, 2.5));
                }
            }
        }
    }
}

/// A weapon lying or hanging somewhere in the world.
#[derive(Component)]
struct Shown(Gun);

/// One of the weapons on the armory wall.
#[derive(Component)]
struct Racked;

/// How much larger than in the hand a weapon is shown.
const DISPLAY: f32 = 1.7;

fn spawn_model(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    material: &Handle<RetroMaterial>,
    parent: Entity,
    gun: Gun,
) {
    let rest = Pose::default();
    let light = Vec3::splat(1.5);
    let rig = guns::display(gun);
    for model in [rig.body, rig.moving] {
        commands.spawn((
            Mesh3d(meshes.add(model.mesh(&rest, light))),
            MeshMaterial3d(material.clone()),
            ChildOf(parent),
        ));
    }
}

/// Keeps weapons on the floor looking like what they hold, turning slowly.
fn pickups(
    time: Res<Time>,
    kit: Res<Kit>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut found: Query<(Entity, &Pickup, Option<&Shown>, Option<&mut Transform>)>,
) {
    let t = time.elapsed_secs();
    for (entity, pickup, shown, transform) in &mut found {
        let at = pickup.pos + Vec3::Y * (0.8 + (t * 2.0).sin() * 0.08);
        let place = Transform::from_translation(at)
            .with_rotation(Quat::from_rotation_y(t * 1.4))
            .with_scale(Vec3::splat(DISPLAY));
        match transform {
            Some(mut transform) => *transform = place,
            None => {
                commands
                    .entity(entity)
                    .insert((place, Visibility::default()));
            }
        }
        if shown.is_none_or(|s| s.0 != pickup.gun) {
            commands
                .entity(entity)
                .despawn_related::<Children>()
                .insert(Shown(pickup.gun));
            spawn_model(
                &mut commands,
                &mut meshes,
                &kit.material,
                entity,
                pickup.gun,
            );
        }
    }
}

/// Hangs the armory's weapons on the wall of the base.
fn racks(
    kit: Res<Kit>,
    base: Option<Res<Base>>,
    campaign: Res<Campaign>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    hung: Query<Entity, With<Racked>>,
    mut built: Local<Option<Vec<Gun>>>,
) {
    let wanted = base.map(|_| campaign.profile.armory.clone());
    if *built == wanted {
        return;
    }
    for entity in &hung {
        commands.entity(entity).despawn();
    }
    let wall = Station::Armory.pos() + Vec3::new(-2.2, 0.0, 0.0);
    for (i, &gun) in wanted.iter().flatten().enumerate() {
        // Six along, then the next shelf up.
        let (along, up) = ((i % 6) as f32, (i / 6 % 3) as f32);
        let at = wall + Vec3::new(0.0, 1.15 + up * 0.9, -3.6 + along * 1.45);
        let entity = commands
            .spawn((
                Racked,
                Transform::from_translation(at)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::PI))
                    .with_scale(Vec3::splat(DISPLAY)),
                Visibility::default(),
            ))
            .id();
        spawn_model(&mut commands, &mut meshes, &kit.material, entity, gun);
    }
    *built = wanted;
}

/// Draws lightning as a few crooked segments.
fn arcs(mut events: MessageReader<SimEvent>, mut particles: ResMut<Particles>) {
    for event in events.read() {
        let SimEvent::Arc { from, to } = *event else {
            continue;
        };
        let steps = (from.distance(to) / 0.8).ceil().max(2.0) as u32;
        let mut last = from;
        for i in 1..=steps {
            let mut next = from.lerp(to, i as f32 / steps as f32);
            if i < steps {
                let jitter = Vec3::new(fastrand::f32(), fastrand::f32(), fastrand::f32());
                next += (jitter - 0.5) * 0.5;
            }
            particles.streak(last, next, Ramp::Beam, 0.07, 0.025, 0.12);
            last = next;
        }
    }
}

/// Draws what the weapons put into the world.
pub struct ArmsPlugin;

impl Plugin for ArmsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build).add_systems(
            Update,
            (dress, animate.run_if(world_moving), arcs, pickups, racks).chain(),
        );
    }
}
