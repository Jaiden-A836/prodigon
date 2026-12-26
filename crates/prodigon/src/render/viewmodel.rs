//! The held weapon, a child of the camera.

use bevy::prelude::*;
use prodigon_sim::{events::SimEvent, player::Player, weapons::Weapon};

use super::{
    CameraSet, RetroMaterial, WorldCamera,
    actors::{Kit, solid},
    textures::Textures,
    viewing_run,
};
use crate::{
    flow::{Screen, SettingsOrigin},
    intro::IntroClock,
    palette,
};

/// Kept small and close so it never pokes through walls.
const SCALE: f32 = 0.32;
const REST: Vec3 = Vec3::new(0.085, -0.078, -0.19);

#[derive(Component)]
struct Hand;

#[derive(Component)]
struct Model(Weapon);

#[derive(Default)]
struct Motion {
    kick: f32,
    swing: f32,
    raise: f32,
    bob: f32,
}

#[derive(Clone, Copy)]
enum Metal {
    Iron,
    Slate,
    Rust,
    Accent,
}

type Part = (Metal, [f32; 3], [f32; 3]);

use Metal::{Accent, Iron, Rust, Slate};

/// The Riveter: a boxy pneumatic driver.
const RIVETER: &[Part] = &[
    (Slate, [0.0, 0.0, -0.05], [0.14, 0.13, 0.42]),
    (Iron, [0.0, 0.015, -0.36], [0.06, 0.06, 0.22]),
    (Iron, [0.0, -0.13, 0.08], [0.08, 0.18, 0.09]),
    (Rust, [0.0, 0.09, 0.0], [0.09, 0.05, 0.24]),
    (Accent, [0.0, 0.015, -0.48], [0.075, 0.075, 0.025]),
    (Accent, [-0.072, 0.02, -0.02], [0.005, 0.03, 0.2]),
];

const BOILER: &[Part] = &[
    (Rust, [0.0, 0.0, 0.0], [0.19, 0.16, 0.34]),
    (Iron, [-0.05, 0.02, -0.31], [0.085, 0.085, 0.3]),
    (Iron, [0.05, 0.02, -0.31], [0.085, 0.085, 0.3]),
    (Slate, [0.0, -0.06, -0.23], [0.21, 0.06, 0.12]),
    (Iron, [0.0, -0.14, 0.1], [0.09, 0.18, 0.1]),
    (Accent, [0.0, 0.1, 0.02], [0.05, 0.04, 0.12]),
];

const LANCE: &[Part] = &[
    (Iron, [0.0, 0.0, -0.05], [0.1, 0.11, 0.46]),
    (Slate, [-0.045, 0.01, -0.46], [0.025, 0.05, 0.42]),
    (Slate, [0.045, 0.01, -0.46], [0.025, 0.05, 0.42]),
    (Accent, [0.0, 0.01, -0.42], [0.022, 0.022, 0.34]),
    (Rust, [0.0, 0.1, 0.02], [0.07, 0.08, 0.2]),
    (Iron, [0.0, -0.13, 0.1], [0.08, 0.18, 0.09]),
];

fn build(
    mut commands: Commands,
    camera: Single<Entity, With<WorldCamera>>,
    kit: Res<Kit>,
    textures: Res<Textures>,
    mut materials: ResMut<Assets<RetroMaterial>>,
) {
    let metals = [
        materials.add(solid(&textures, palette::IRON, 0.02)),
        materials.add(solid(&textures, palette::SLATE, 0.04)),
        materials.add(solid(&textures, palette::RUST, 0.03)),
        materials.add(solid(&textures, palette::SULFUR, 0.6)),
    ];
    let hand = commands
        .spawn((
            Hand,
            Transform::from_translation(REST).with_scale(Vec3::splat(SCALE)),
            Visibility::Hidden,
            ChildOf(*camera),
        ))
        .id();
    for (weapon, parts) in [
        (Weapon::Riveter, RIVETER),
        (Weapon::Boiler, BOILER),
        (Weapon::Lance, LANCE),
    ] {
        let model = commands
            .spawn((
                Model(weapon),
                Transform::default(),
                Visibility::Inherited,
                ChildOf(hand),
            ))
            .id();
        for &(metal, centre, size) in parts {
            commands.spawn((
                Mesh3d(kit.cube.clone()),
                MeshMaterial3d(metals[metal as usize].clone()),
                Transform::from_translation(centre.into()).with_scale(size.into()),
                ChildOf(model),
            ));
        }
    }
}

/// Animates the held weapon and hides it when there is no first-person view.
fn animate(
    time: Res<Time>,
    state: Res<State<Screen>>,
    origin: Res<SettingsOrigin>,
    intro: Res<IntroClock>,
    player: Res<Player>,
    mut events: MessageReader<SimEvent>,
    mut hand: Single<(&mut Transform, &mut Visibility), With<Hand>>,
    mut models: Query<(&Model, &mut Visibility), Without<Hand>>,
    mut motion: Local<Motion>,
) {
    let screen = *state.get();
    let shown = viewing_run(screen, origin.0) || (screen == Screen::Intro && intro.awake());
    let (transform, visibility) = &mut *hand;
    **visibility = if shown && !player.arsenal.zoomed {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for (model, mut visible) in &mut models {
        let wanted = if model.0 == player.arsenal.weapon {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visible != wanted {
            *visible = wanted;
        }
    }
    for event in events.read() {
        match event {
            SimEvent::Shot { weapon, .. } => {
                motion.kick = match weapon {
                    Weapon::Riveter => 0.5,
                    Weapon::Boiler | Weapon::Lance => 1.4,
                };
            }
            SimEvent::Melee { .. } => motion.swing = 1.0,
            SimEvent::WeaponSwitched => motion.raise = 1.0,
            _ => {}
        }
    }
    if screen != Screen::InGame && screen != Screen::Intro {
        return;
    }
    let dt = time.delta_secs();
    motion.kick *= (-12.0 * dt).exp();
    motion.swing = (motion.swing - dt * 4.0).max(0.0);
    motion.raise = (motion.raise - dt * 6.0).max(0.0);
    let speed = player.velocity.xz().length();
    if player.grounded && player.slide <= 0.0 {
        motion.bob += speed * dt * 1.4;
    }
    let sway = Vec3::new(
        motion.bob.sin() * 0.006,
        (motion.bob * 2.0).cos() * 0.004,
        0.0,
    ) * (speed / 6.0).min(1.5);
    // The bash thrusts the whole weapon forward and across.
    let bash = (motion.swing * std::f32::consts::PI).sin();
    transform.translation = REST
        + sway
        + Vec3::new(
            -0.1 * bash,
            0.03 * bash - 0.12 * motion.raise,
            0.045 * motion.kick - 0.12 * bash,
        );
    transform.rotation = Quat::from_euler(
        EulerRot::YXZ,
        0.9 * bash + 0.04,
        0.14 * motion.kick - 0.5 * motion.raise,
        0.0,
    );
}

/// Draws the weapon in the player's hands.
pub struct ViewmodelPlugin;

impl Plugin for ViewmodelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, build)
            .add_systems(Update, animate.after(CameraSet));
    }
}
