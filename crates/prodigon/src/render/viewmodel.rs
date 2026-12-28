//! The held weapon, a child of the camera: recoil, pumping, sway and flash.

mod motions;

use crate::heft::Heft;
use bevy::prelude::*;
use prodigon_sim::weapons::Melee;
use prodigon_sim::{
    events::SimEvent,
    player::Player,
    weapons::{Frame, Gun, SLOTS},
};

use super::{
    CameraSet, RetroMaterial, RetroParams, WorldCamera, guns, model::Pose, textures::image,
    viewing_run,
};
use crate::flow::{Screen, SettingsOrigin};

/// Kept small and close so it never pokes through walls.
const SCALE: f32 = 0.33;
const REST: Vec3 = Vec3::new(0.07, -0.053, -0.285);
/// Seconds the muzzle flash stays.
const FLASH: f32 = 0.07;

#[derive(Component)]
struct Hand;

/// The model of the weapon in one slot.
#[derive(Component)]
struct Held(usize);

/// The part of a weapon that recoils, pumps or turns, about its middle.
#[derive(Component)]
struct Action(Frame, Vec3);

/// The melee weapon, shown only while it swings.
#[derive(Component)]
struct Blade;

/// What the models are drawn with, and which guns they were built from.
#[derive(Resource)]
struct Rigs {
    hand: Entity,
    atlas: Handle<RetroMaterial>,
    flash: Handle<Mesh>,
    built: [Option<Gun>; SLOTS],
    blade: Option<Melee>,
}

#[derive(Component)]
struct Flash(Vec3);

#[derive(Default)]
struct Motion {
    kick: f32,
    swing: f32,
    raise: f32,
    bob: f32,
    dip: f32,
    /// Seconds since the last shot.
    since: f32,
    flash: f32,
    /// Seconds since anything was last done with the weapon.
    idle: f32,
    /// Turns built up in running gear, and how fast it still goes.
    spun: f32,
    spin: f32,
    /// Blows struck, which picks the swing.
    blows: u32,
    /// How far the body's movement has been taken up.
    run: f32,
    strafe: f32,
    /// How far the weapon trails behind the view.
    drag: Vec2,
    looked: Vec2,
}

fn build(
    mut commands: Commands,
    camera: Single<Entity, With<WorldCamera>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
) {
    let atlas = materials.add(RetroMaterial {
        params: RetroParams::default(),
        texture: images.add(image(guns::SIZE, guns::SIZE, guns::paint())),
    });
    let hand = commands
        .spawn((
            Hand,
            Transform::from_translation(REST).with_scale(Vec3::splat(SCALE)),
            Visibility::Hidden,
            ChildOf(*camera),
        ))
        .id();
    let rest = Pose::default();
    let flash = meshes.add(guns::flash().mesh(&rest, Vec3::ONE));
    commands.insert_resource(Rigs {
        hand,
        atlas,
        flash,
        built: [None; SLOTS],
        blade: None,
    });
}

/// Rebuilds the models whenever what is carried changes.
fn arm(
    mut commands: Commands,
    player: Res<Player>,
    mut rigs: ResMut<Rigs>,
    held: Query<(Entity, &Held)>,
    blades: Query<(Entity, &Blade)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let carried = player.arsenal.guns;
    let blade = player.arsenal.blade;
    if rigs.blade != Some(blade) {
        for (entity, _) in &blades {
            commands.entity(entity).despawn();
        }
        if blade != Melee::Fists {
            let model = guns::melee(blade).mesh(&Pose::default(), Vec3::splat(1.6));
            commands.spawn((
                Blade,
                Mesh3d(meshes.add(model)),
                MeshMaterial3d(rigs.atlas.clone()),
                Transform::default(),
                Visibility::Hidden,
                ChildOf(rigs.hand),
            ));
        }
        rigs.blade = Some(blade);
    }
    if rigs.built == carried {
        return;
    }
    let rest = Pose::default();
    let light = Vec3::splat(1.6);
    for (slot, gun) in carried.into_iter().enumerate() {
        if rigs.built[slot] == gun {
            continue;
        }
        for (entity, _) in held.iter().filter(|(_, h)| h.0 == slot) {
            commands.entity(entity).despawn();
        }
        let Some(gun) = gun else { continue };
        let guns::Rig {
            frame,
            body,
            moving,
            muzzle,
        } = guns::model(gun);
        let model = commands
            .spawn((
                Held(slot),
                Transform::default(),
                Visibility::Hidden,
                ChildOf(rigs.hand),
            ))
            .id();
        commands.spawn((
            Mesh3d(meshes.add(body.mesh(&rest, light))),
            MeshMaterial3d(rigs.atlas.clone()),
            ChildOf(model),
        ));
        let mesh = moving.mesh(&rest, light);
        let points = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .unwrap_or_default();
        let (low, high) = points
            .iter()
            .fold((Vec3::MAX, Vec3::MIN), |(low, high), &p| {
                (low.min(p.into()), high.max(p.into()))
            });
        let middle = if points.is_empty() {
            Vec3::ZERO
        } else {
            (low + high) / 2.0
        };
        commands.spawn((
            Action(frame, middle),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(rigs.atlas.clone()),
            ChildOf(model),
        ));
        commands.spawn((
            Flash(muzzle),
            Mesh3d(rigs.flash.clone()),
            MeshMaterial3d(rigs.atlas.clone()),
            Transform::from_translation(muzzle),
            Visibility::Hidden,
            ChildOf(model),
        ));
    }
    rigs.built = carried;
}

/// How far the moving part has travelled back a time after a shot.
fn stroke(frame: Frame, since: f32) -> f32 {
    let arc = |from: f32, to: f32| {
        let u = ((since - from) / (to - from)).clamp(0.0, 1.0);
        (u * std::f32::consts::PI).sin()
    };
    match frame {
        Frame::Riveter | Frame::Spiker => 0.07 * arc(0.0, 0.1),
        Frame::Boiler => 0.13 * arc(0.3, 0.68),
        Frame::Lance => 0.09 * arc(0.0, 0.9),
        Frame::Stub => 0.05 * arc(0.0, 0.2),
        Frame::Ram => -0.22 * arc(0.0, 0.35),
        Frame::Harpoon => 0.2 * arc(0.0, 0.8),
        Frame::Toll => 0.06 * arc(0.0, 0.5),
        Frame::Mortar | Frame::Limpet | Frame::Choir => 0.06 * arc(0.0, 0.4),
        Frame::Ripsaw | Frame::Lodestone | Frame::Crucible => 0.1 * arc(0.0, 0.6),
        Frame::ArcCoil | Frame::Furnace => 0.02 * arc(0.0, 0.1),
        Frame::Twinspit | Frame::Punch | Frame::Flare => 0.05 * arc(0.0, 0.16),
        Frame::Thresher | Frame::Drill | Frame::Bellows | Frame::Prism => 0.03 * arc(0.0, 0.1),
        Frame::Coachlock | Frame::Arbalest => 0.14 * arc(0.4, 1.1),
        Frame::Doorknocker | Frame::Fan | Frame::Hopper => 0.12 * arc(0.15, 0.5),
        Frame::Longnail | Frame::Stovepipe | Frame::Anvil => 0.08 * arc(0.0, 0.8),
    }
}

/// Moves the held weapon with recoil, pumping, sway and muzzle flash, and hides
/// it when there is no first-person view.
#[allow(clippy::too_many_arguments)]
fn animate(
    time: Res<Time>,
    state: Res<State<Screen>>,
    origin: Res<SettingsOrigin>,
    player: Res<Player>,
    mut events: MessageReader<SimEvent>,
    mut hand: Single<(&mut Transform, &mut Visibility), With<Hand>>,
    mut held: Query<(&Held, &mut Visibility), (Without<Hand>, Without<Blade>)>,
    mut actions: Query<(&Action, &mut Transform), (Without<Hand>, Without<Blade>)>,
    mut flashes: Query<
        (&Flash, &mut Transform, &mut Visibility),
        (
            Without<Hand>,
            Without<Held>,
            Without<Action>,
            Without<Blade>,
        ),
    >,
    mut swung: Query<
        (&mut Transform, &mut Visibility),
        (
            With<Blade>,
            Without<Hand>,
            Without<Held>,
            Without<Action>,
            Without<Flash>,
        ),
    >,
    mut motion: Local<Motion>,
) {
    let screen = *state.get();
    let shown = viewing_run(screen, origin.0);
    let (transform, visibility) = &mut *hand;
    **visibility = if shown && !player.arsenal.zoomed && player.alive() {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for (model, mut visible) in &mut held {
        let wanted = if model.0 == player.arsenal.current {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visible.set_if_neq(wanted);
    }
    for (mut part, mut visible) in &mut swung {
        visible.set_if_neq(if motion.swing > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let (at, turned, _) = motions::swing(motion.blows, motion.swing);
        part.translation = at;
        part.rotation = turned;
    }
    let mut fired = false;
    for event in events.read() {
        match *event {
            SimEvent::Fired { frame } => {
                fired = true;
                motion.kick = Heft::of(frame).kick() * player.arsenal.gun().kick_scale();
            }
            SimEvent::Melee { .. } => {
                motion.swing = 1.0;
                motion.blows += 1;
                motion.idle = 0.0;
            }
            SimEvent::GrenadeThrown => motion.dip = 0.9,
            SimEvent::Landed { speed } => motion.dip = (speed / 16.0).min(1.0),
            SimEvent::WeaponSwitched => {
                motion.raise = 1.0;
                motion.since = 10.0;
            }
            _ => {}
        }
    }
    if screen != Screen::InGame {
        return;
    }
    let dt = time.delta_secs();
    motion.since += dt;
    motion.flash -= dt;
    motion.idle += dt;
    if fired {
        motion.since = 0.0;
        motion.flash = FLASH;
        motion.idle = 0.0;
        motion.spin = 30.0;
    }
    motion.spin *= (-2.5 * dt).exp();
    motion.spun = (motion.spun + motion.spin * dt).rem_euclid(std::f32::consts::TAU);
    motion.kick *= (-11.0 * dt).exp();
    motion.dip *= (-7.0 * dt).exp();
    motion.swing = (motion.swing - dt * 4.0).max(0.0);
    motion.raise = (motion.raise - dt * 4.5).max(0.0);
    let speed = player.velocity.xz().length();
    if player.grounded && player.slide <= 0.0 {
        motion.bob += speed * dt * 1.2;
    }
    // The weapon lags a little behind quick turns.
    let look = Vec2::new(player.yaw, player.pitch);
    let turned = (look - motion.looked).clamp(Vec2::splat(-0.4), Vec2::splat(0.4));
    motion.looked = look;
    motion.drag = (motion.drag + turned * 0.35) * (-9.0 * dt).exp();

    let sway = Vec3::new(
        motion.bob.sin() * 0.006,
        -motion.bob.sin().abs() * 0.007,
        0.0,
    ) * (speed / 7.0).min(1.3);
    let breath = Vec3::Y * (time.elapsed_secs() * 1.7).sin() * 0.0012;
    let drag = Vec3::new(motion.drag.x, -motion.drag.y, 0.0) * 0.06;
    let slide = if player.slide > 0.0 { 1.0 } else { 0.0 };
    if speed > 0.5 || turned.length_squared() > 1e-5 || motion.raise > 0.0 {
        motion.idle = 0.0;
    }
    // The player faces -Z at no yaw, so this is their right hand side.
    let right = Vec2::new(player.yaw.cos(), -player.yaw.sin());
    let eased = 1.0 - (-8.0 * dt).exp();
    let run = if player.grounded {
        (speed / 8.0).min(1.0)
    } else {
        0.0
    };
    motion.run += (run - motion.run) * eased;
    let strafe = (player.velocity.xz().dot(right) / 8.0).clamp(-1.0, 1.0);
    motion.strafe += (strafe - motion.strafe) * eased;
    let heft = Heft::of(player.arsenal.gun().frame);
    let rising = if player.grounded {
        0.0
    } else {
        player.velocity.y
    };
    let mut extra = motions::carriage(motion.run, rising, motion.strafe)
        .and(motions::draw(heft, motion.raise))
        .and(motions::recoil(heft, motion.since))
        .and(motions::fidget(heft, motion.idle));
    if motion.swing > 0.0 {
        extra = extra.and(motions::swing(motion.blows, motion.swing).2);
    }
    transform.translation = REST
        + extra.at
        + sway
        + breath
        + drag
        + Vec3::new(0.0, -0.03 * motion.dip, 0.042 * motion.kick);
    transform.rotation = Quat::from_euler(
        EulerRot::YXZ,
        0.13 + extra.turn.y,
        0.14 * motion.kick - 0.25 * motion.dip + extra.turn.x,
        // Heavy weapons twist in the grip as they go off.
        -0.16 * slide + motion.drag.x * 0.3 - 0.05 * (motion.kick - 1.0).max(0.0) + extra.turn.z,
    );
    for (action, mut part) in &mut actions {
        let (roll, tip) = motions::turn(action.0, motion.since, motion.spun);
        let turned = Quat::from_rotation_z(roll) * Quat::from_rotation_x(tip);
        part.rotation = turned;
        part.translation = action.1 - turned * action.1 + Vec3::Z * stroke(action.0, motion.since);
    }
    for (flash, mut part, mut visible) in &mut flashes {
        let lit = motion.flash > 0.0;
        visible.set_if_neq(if lit {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if fired {
            let roll = fastrand::f32() * std::f32::consts::TAU;
            part.translation = flash.0;
            part.rotation = Quat::from_rotation_z(roll);
            let size = 0.6 + 0.25 * motion.kick;
            part.scale = Vec3::splat(size + fastrand::f32() * 0.5);
        }
    }
}

/// Draws the weapon in the player's hands.
pub struct ViewmodelPlugin;

impl Plugin for ViewmodelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, build)
            .add_systems(Update, (arm, animate).chain().after(CameraSet));
    }
}
