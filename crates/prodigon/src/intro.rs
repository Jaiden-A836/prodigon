//! The twenty second reactivation sequence: camera, lights and sound cues.

use bevy::prelude::*;
use prodigon_sim::{arena::Arena, player::Player};

use crate::{
    audio::{Play, Sfx},
    flow::{Intent, Screen},
    render::{CameraSet, WorldCamera},
};

/// Scene boundaries in seconds.
pub const REACTIVATION: f32 = 6.0;
pub const AWAKENING: f32 = 12.0;
pub const TITLE: f32 = 16.0;
pub const END: f32 = 20.0;
/// How long a skip button must be held.
pub const SKIP_HOLD: f32 = 0.6;

const CUES: &[(f32, Sfx)] = &[
    (0.8, Sfx::Groan),
    (4.2, Sfx::Groan),
    (REACTIVATION, Sfx::Clunk),
    (6.2, Sfx::Rise),
    (7.4, Sfx::Alarm),
    (AWAKENING, Sfx::Hiss),
    (12.9, Sfx::Chime),
    (14.0, Sfx::Breath),
    (TITLE, Sfx::Slam),
];

/// Where the intro is and how long skip has been held.
#[derive(Resource, Default)]
pub struct IntroClock {
    pub t: f32,
    pub hold: f32,
    cue: usize,
}

impl IntroClock {
    /// The relay has power.
    pub fn powered(&self) -> bool {
        self.t >= REACTIVATION
    }

    /// The camera is the Vanguard's own eyes.
    pub fn awake(&self) -> bool {
        (AWAKENING..TITLE).contains(&self.t)
    }

    /// How lit the room is at this point of the intro.
    pub fn brightness(&self) -> f32 {
        match self.t {
            t if t < REACTIVATION => 0.3 * (t / 3.0).min(1.0),
            t if t < AWAKENING => 0.55,
            _ => 0.9,
        }
    }

    /// Rewinds the intro to the beginning.
    pub fn restart(&mut self) {
        *self = Self::default();
    }
}

/// Runs the opening sequence.
pub struct IntroPlugin;

impl Plugin for IntroPlugin {
    /// Registers the intro's timeline and camera.
    fn build(&self, app: &mut App) {
        app.init_resource::<IntroClock>()
            .add_systems(OnEnter(Screen::Intro), |mut clock: ResMut<IntroClock>| {
                clock.restart();
            })
            .add_systems(
                Update,
                (advance, camera)
                    .chain()
                    .after(CameraSet)
                    .run_if(in_state(Screen::Intro)),
            );
    }
}

/// Plays the timeline, handles hold-to-skip and ends the intro.
fn advance(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut clock: ResMut<IntroClock>,
    mut play: MessageWriter<Play>,
    mut intents: MessageWriter<Intent>,
) {
    let dt = time.delta_secs().min(0.1);
    clock.t += dt;
    let holding =
        keys.any_pressed([KeyCode::Space, KeyCode::ShiftLeft]) || mouse.pressed(MouseButton::Left);
    clock.hold = if holding { clock.hold + dt } else { 0.0 };
    while let Some(&(at, sfx)) = CUES.get(clock.cue)
        && clock.t >= at
    {
        clock.cue += 1;
        play.write(Play(sfx));
    }
    if clock.t >= END || clock.hold >= SKIP_HOLD {
        intents.write(Intent::IntroDone);
    }
}

/// Frames each scene of the intro.
fn camera(
    clock: Res<IntroClock>,
    arena: Res<Arena>,
    player: Res<Player>,
    mut camera: Single<&mut Transform, With<WorldCamera>>,
) {
    if clock.awake() {
        // Hard cut to the real first-person view, tipped toward the floor.
        let settle = ((clock.t - AWAKENING) / 3.0).min(1.0);
        camera.translation = player.eye();
        camera.rotation = Quat::from_rotation_x(-0.42 + 0.26 * settle * settle);
        return;
    }
    // One straight dolly toward the terminal.
    let push = (clock.t / AWAKENING).min(1.0);
    let eye = arena.terminal + Vec3::new(0.0, 2.3 - 0.3 * push, 10.0 - 5.5 * push);
    **camera = Transform::from_translation(eye).looking_at(arena.terminal + Vec3::Y * 1.6, Vec3::Y);
}
