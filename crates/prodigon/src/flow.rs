//! The game state machine. Every transition goes through [`transition`].

use bevy::{
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use prodigon_sim::{player::Player, start_run};

use crate::{
    controls::Look,
    settings::{SAVE_FILE, SaveData, Store},
};

/// The screen the game is showing.
#[derive(States, Default, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Screen {
    #[default]
    MainMenu,
    Intro,
    InGame,
    Paused,
    Settings,
    GameOver,
}

/// The screen Settings was opened from, and returns to.
#[derive(Resource, Clone, Copy)]
pub struct SettingsOrigin(pub Screen);

/// A request to change screens.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    Play,
    IntroDone,
    Pause,
    Resume,
    Restart,
    OpenSettings,
    Back,
    MainMenu,
    Quit,
    Died,
}

/// The outcome of an accepted request.
#[derive(Debug, PartialEq, Eq)]
pub enum Transition {
    To(Screen),
    /// Enter the screen with a brand new run.
    FreshRun(Screen),
    Quit,
}

/// Decides where a request leads from the current screen, if anywhere.
pub fn transition(
    from: Screen,
    intent: Intent,
    origin: Screen,
    intro_seen: bool,
) -> Option<Transition> {
    use Intent as I;
    use Screen as S;
    use Transition::{FreshRun, To};

    Some(match (from, intent) {
        (S::MainMenu, I::Play) if !intro_seen => FreshRun(S::Intro),
        (S::MainMenu, I::Play) => FreshRun(S::InGame),
        (S::MainMenu, I::Quit) => Transition::Quit,
        (S::MainMenu | S::Paused, I::OpenSettings) => To(S::Settings),
        (S::Settings, I::Back) => To(origin),
        (S::Intro, I::IntroDone) => FreshRun(S::InGame),
        (S::InGame, I::Pause) => To(S::Paused),
        (S::InGame, I::Died) => To(S::GameOver),
        (S::Paused, I::Resume) => To(S::InGame),
        (S::Paused, I::Restart) | (S::GameOver, I::Restart) => FreshRun(S::InGame),
        (S::Paused | S::GameOver, I::MainMenu) => FreshRun(S::MainMenu),
        _ => return None,
    })
}

/// Whether the world behind the screen is in motion; a paused or finished run
/// holds still.
pub fn world_moving(state: Res<State<Screen>>, origin: Res<SettingsOrigin>) -> bool {
    match state.get() {
        Screen::InGame | Screen::Intro | Screen::MainMenu => true,
        Screen::Settings => origin.0 == Screen::MainMenu,
        Screen::Paused | Screen::GameOver => false,
    }
}

/// Seconds spent in the current screen.
#[derive(Resource, Default)]
pub struct ScreenTime(pub f32);

/// Freeze length before the Game Over panel appears and accepts input.
pub const DEATH_FREEZE: f32 = 0.8;

/// Set while the settings screen waits for a key to bind.
#[derive(Resource, Default)]
pub struct Capturing(pub bool);

/// Owns movement between the game's screens.
pub struct FlowPlugin;

impl Plugin for FlowPlugin {
    /// Registers the screen state and the systems that change it.
    fn build(&self, app: &mut App) {
        app.init_state::<Screen>()
            .add_message::<Intent>()
            .insert_resource(SettingsOrigin(Screen::MainMenu))
            .init_resource::<ScreenTime>()
            .init_resource::<Capturing>()
            .add_systems(
                Update,
                (tick_screen_time, (accelerators, watch_death), apply_intents).chain(),
            )
            .add_systems(Update, cursor)
            .add_systems(StateTransition, reset_screen_time);
    }
}

fn reset_screen_time(
    state: Res<State<Screen>>,
    mut time: ResMut<ScreenTime>,
    mut last: Local<Option<Screen>>,
) {
    if *last != Some(*state.get()) {
        *last = Some(*state.get());
        time.0 = 0.0;
    }
}

fn tick_screen_time(time: Res<Time>, mut screen_time: ResMut<ScreenTime>) {
    screen_time.0 += time.delta_secs();
}

/// Optional keyboard shortcuts for every menu.
fn accelerators(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<Screen>>,
    time: Res<ScreenTime>,
    capturing: Res<Capturing>,
    mut focus: MessageReader<bevy::window::WindowFocused>,
    mut intents: MessageWriter<Intent>,
) {
    let lost_focus = focus.read().any(|f| !f.focused);
    let enter = keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]);
    let escape = keys.just_pressed(KeyCode::Escape);
    let intent = match state.get() {
        Screen::MainMenu => enter.then_some(Intent::Play),
        Screen::InGame => (escape || lost_focus).then_some(Intent::Pause),
        Screen::Paused => escape.then_some(Intent::Resume),
        Screen::Settings => (escape && !capturing.0).then_some(Intent::Back),
        Screen::GameOver if time.0 < DEATH_FREEZE => None,
        Screen::GameOver if escape => Some(Intent::MainMenu),
        Screen::GameOver => (enter || keys.any_just_pressed([KeyCode::KeyR, KeyCode::Space]))
            .then_some(Intent::Restart),
        Screen::Intro => None,
    };
    if let Some(intent) = intent {
        intents.write(intent);
    }
}

/// Ends the run once the player is dead, even if the death fell on the same
/// frame as a pause.
fn watch_death(state: Res<State<Screen>>, player: Res<Player>, mut intents: MessageWriter<Intent>) {
    if *state.get() == Screen::InGame && !player.alive() {
        intents.write(Intent::Died);
    }
}

/// Carries out the first request that is valid for this screen.
fn apply_intents(world: &mut World) {
    let intents: Vec<Intent> = world.resource_mut::<Messages<Intent>>().drain().collect();
    // One transition per frame; later intents would act on a stale screen.
    let from = *world.resource::<State<Screen>>().get();
    let origin = world.resource::<SettingsOrigin>().0;
    let intro_seen = world.resource::<SaveData>().intro_seen;
    let Some(next) = intents
        .into_iter()
        .find_map(|i| transition(from, i, origin, intro_seen))
    else {
        return;
    };
    let target = match next {
        Transition::Quit => {
            world.write_message(AppExit::Success);
            return;
        }
        Transition::To(screen) => screen,
        Transition::FreshRun(screen) => {
            fresh_run(world);
            screen
        }
    };
    if target == Screen::Settings {
        world.resource_mut::<SettingsOrigin>().0 = from;
    }
    if from == Screen::Intro {
        world.resource_mut::<SaveData>().intro_seen = true;
        let save = world.resource::<SaveData>().clone();
        world.resource::<Store>().save(SAVE_FILE, &save);
    }
    world.resource_mut::<NextState<Screen>>().set(target);
}

/// Full health and plating, clear cooldowns, Sector 1.
pub fn fresh_run(world: &mut World) {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    start_run(world, seed);
    *world.resource_mut::<Look>() = Look::default();
}

/// Locked while playing, free in every menu.
fn cursor(state: Res<State<Screen>>, mut cursors: Query<&mut CursorOptions, With<PrimaryWindow>>) {
    let (grab, visible) = match state.get() {
        Screen::InGame => (CursorGrabMode::Locked, false),
        Screen::Intro => (CursorGrabMode::None, false),
        _ => (CursorGrabMode::None, true),
    };
    for mut cursor in &mut cursors {
        if cursor.grab_mode != grab || cursor.visible != visible {
            cursor.grab_mode = grab;
            cursor.visible = visible;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn go(from: Screen, intent: Intent) -> Option<Transition> {
        transition(from, intent, Screen::Paused, true)
    }

    /// A save that has seen the intro goes straight into play.
    #[test]
    fn intro_plays_only_on_a_new_game() {
        let first = transition(Screen::MainMenu, Intent::Play, Screen::MainMenu, false);
        assert_eq!(first, Some(Transition::FreshRun(Screen::Intro)));
        assert_eq!(
            go(Screen::MainMenu, Intent::Play),
            Some(Transition::FreshRun(Screen::InGame))
        );
        for from in [Screen::Paused, Screen::GameOver] {
            let retry = transition(from, Intent::Restart, from, false);
            assert_eq!(retry, Some(Transition::FreshRun(Screen::InGame)));
        }
    }

    #[test]
    fn settings_returns_to_its_origin() {
        assert_eq!(
            go(Screen::Settings, Intent::Back),
            Some(Transition::To(Screen::Paused))
        );
    }

    #[test]
    fn menus_cannot_skip_states() {
        assert_eq!(go(Screen::MainMenu, Intent::Resume), None);
        assert_eq!(go(Screen::GameOver, Intent::Resume), None);
        assert_eq!(go(Screen::Settings, Intent::Play), None);
    }
}
