//! The opening film and the holding of the skip button.

use bevy::prelude::*;

use crate::{
    flow::{Intent, Screen},
    render::CameraSet,
};

pub mod cinema;

/// How long a skip button must be held.
pub const SKIP_HOLD: f32 = 0.6;

/// Where the intro is and how long skip has been held.
#[derive(Resource, Default)]
pub struct IntroClock {
    pub t: f32,
    pub hold: f32,
}

impl IntroClock {
    /// Rewinds the intro to the beginning.
    pub fn restart(&mut self) {
        *self = Self::default();
    }
}

/// Runs the opening sequence.
pub struct IntroPlugin;

impl Plugin for IntroPlugin {
    /// Registers the intro's timeline, sets and camera.
    fn build(&self, app: &mut App) {
        app.init_resource::<IntroClock>()
            .init_resource::<cinema::Reel>()
            .add_systems(
                OnEnter(Screen::Intro),
                (
                    |mut clock: ResMut<IntroClock>| clock.restart(),
                    cinema::build,
                ),
            )
            .add_systems(OnExit(Screen::Intro), cinema::strike)
            .add_systems(
                Update,
                (advance, cinema::systems())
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
    mut intents: MessageWriter<Intent>,
) {
    let dt = time.delta_secs().min(0.1);
    clock.t += dt;
    let holding =
        keys.any_pressed([KeyCode::Space, KeyCode::ShiftLeft]) || mouse.pressed(MouseButton::Left);
    clock.hold = if holding { clock.hold + dt } else { 0.0 };
    // Skipping drops the film only: the newcomer still wakes and fights.
    if clock.hold >= SKIP_HOLD || clock.t >= cinema::LENGTH {
        intents.write(Intent::IntroDone);
    }
}
