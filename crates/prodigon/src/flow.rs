//! The game state machine. Every transition goes through [`transition`].

use bevy::{
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use prodigon_sim::{events::SimEvent, player::Player, start_run};

use crate::{
    campaign::{self, Campaign},
    controls::Look,
    saves::Saves,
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
    /// A base station's panel.
    Station,
    /// The report after coming back from a mission.
    Debrief,
    /// The list of saved games.
    Saves,
}

/// The screen Settings or Saves was opened from, and returns to.
#[derive(Resource, Clone, Copy)]
pub struct SettingsOrigin(pub Screen);

/// A request to change screens.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    Play,
    IntroDone,
    /// The newcomer has held the gate.
    Arrived,
    Pause,
    Resume,
    Restart,
    OpenSettings,
    Back,
    MainMenu,
    Quit,
    Died,
    /// Walk up to a station and use it.
    UseStation,
    /// Ride the lift to the chosen mission.
    Deploy,
    /// Drop into the pit.
    Practice,
    Extracted,
    OpenSaves,
    /// Start a war of its own.
    NewWar,
    /// A slot was taken up from the list.
    Loaded,
}

/// The outcome of an accepted request.
#[derive(Debug, PartialEq, Eq)]
pub enum Transition {
    To(Screen),
    /// Enter the screen back at the base.
    Home(Screen),
    Deploy,
    Practice,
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
    use Transition::{Home, To};

    Some(match (from, intent) {
        (S::MainMenu, I::Play) if !intro_seen => Home(S::Intro),
        (S::MainMenu, I::Play) => Home(S::InGame),
        (S::MainMenu, I::Quit) => Transition::Quit,
        (S::MainMenu, I::NewWar) => Home(S::Intro),
        (S::MainMenu | S::Paused, I::OpenSaves) => To(S::Saves),
        (S::Saves, I::Back) => To(origin),
        (S::Saves, I::Loaded) if !intro_seen => Home(S::Intro),
        (S::Saves, I::Loaded) => Home(S::InGame),
        (S::MainMenu | S::Paused, I::OpenSettings) => To(S::Settings),
        (S::Settings, I::Back) => To(origin),
        // The newcomer carries on from the cradle, or skips the whole arrival.
        (S::Intro, I::IntroDone) => To(S::InGame),
        (S::Intro, I::Arrived) => Home(S::InGame),
        (S::InGame, I::Pause) => To(S::Paused),
        (S::InGame, I::Died) => To(S::GameOver),
        (S::InGame, I::UseStation) => To(S::Station),
        (S::InGame, I::Extracted) => To(S::Debrief),
        (S::Station, I::Back) => To(S::InGame),
        (S::Station | S::InGame, I::Deploy) => Transition::Deploy,
        (S::Station, I::Practice) => Transition::Practice,
        (S::Paused, I::Resume) => To(S::InGame),
        // Abandoning a mission, or getting up after a death.
        (S::Paused, I::Restart) | (S::GameOver, I::Restart) => Home(S::InGame),
        (S::Debrief, I::Back) => Home(S::InGame),
        (S::Paused | S::GameOver, I::MainMenu) => Home(S::MainMenu),
        _ => return None,
    })
}

/// Whether the world behind the screen is in motion; a paused or finished run
/// holds still.
pub fn world_moving(state: Res<State<Screen>>, origin: Res<SettingsOrigin>) -> bool {
    match state.get() {
        Screen::InGame | Screen::Intro | Screen::MainMenu => true,
        Screen::Settings | Screen::Saves => origin.0 == Screen::MainMenu,
        Screen::Paused | Screen::GameOver | Screen::Station | Screen::Debrief => false,
    }
}

/// Seconds spent in the current screen.
#[derive(Resource, Default)]
pub struct ScreenTime(pub f32);

/// Freeze length before the Game Over panel appears and accepts input.
pub const DEATH_FREEZE: f32 = 0.8;

/// Set while a screen takes Escape for itself: a key being bound, or a save
/// being renamed.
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
                (
                    tick_screen_time,
                    (accelerators, watch_death, watch_world),
                    apply_intents,
                )
                    .chain(),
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
    campaign: Res<Campaign>,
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
        Screen::Station => escape.then_some(Intent::Back),
        // Escape must not throw a reward away; it is taken or turned down.
        Screen::Debrief => {
            let owed = campaign.debrief.as_ref();
            (escape && owed.is_none_or(|d| d.choices.is_empty())).then_some(Intent::Back)
        }
        Screen::Saves => (escape && !capturing.0).then_some(Intent::Back),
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

/// Opens a station's panel when it is used, and the report on extraction.
fn watch_world(
    mut events: MessageReader<SimEvent>,
    mut campaign: ResMut<Campaign>,
    mut intents: MessageWriter<Intent>,
) {
    for event in events.read() {
        match *event {
            SimEvent::StationUsed(station) => {
                campaign.station = Some(station);
                intents.write(Intent::UseStation);
            }
            SimEvent::Arrived => {
                intents.write(Intent::Arrived);
            }
            SimEvent::GateEntered => {
                intents.write(Intent::Deploy);
            }
            SimEvent::Extracted => {
                intents.write(Intent::Extracted);
            }
            _ => {}
        }
    }
}

/// The request to act on, of those made this frame.
fn first_valid(
    from: Screen,
    mut intents: Vec<Intent>,
    origin: Screen,
    intro_seen: bool,
) -> Option<(Intent, Transition)> {
    // Extraction is reported once, so a pause on the same frame cannot take
    // its place.
    intents.sort_by_key(|&i| i != Intent::Extracted);
    intents
        .into_iter()
        .find_map(|i| Some((i, transition(from, i, origin, intro_seen)?)))
}

/// Carries out the first request that is valid for this screen.
fn apply_intents(world: &mut World) {
    let intents: Vec<Intent> = world.resource_mut::<Messages<Intent>>().drain().collect();
    // One transition per frame; later intents would act on a stale screen.
    let from = *world.resource::<State<Screen>>().get();
    let origin = world.resource::<SettingsOrigin>().0;
    let intro_seen = world.resource::<Saves>().intro_seen;
    if from == Screen::InGame && intents.contains(&Intent::Arrived) {
        world.resource_mut::<Saves>().intro_seen = true;
        campaign::save(world);
        return;
    }
    let Some((intent, next)) = first_valid(from, intents, origin, intro_seen) else {
        return;
    };
    // The arrival is over: it is never played again on this save.
    if intent == Intent::Arrived {
        world.resource_mut::<Saves>().intro_seen = true;
    }
    let intents_new_war = intent == Intent::NewWar;
    if intents_new_war {
        let profile = world.resource_mut::<Saves>().begin();
        world.insert_resource(Campaign::new(profile));
    }
    let target = match next {
        Transition::Quit => {
            world.write_message(AppExit::Success);
            return;
        }
        Transition::To(screen) => screen,
        Transition::Home(mut screen) => {
            // Walking out of a fight forfeits what was found, not what was
            // brought.
            // Leaving for the title keeps what was done at home.
            if screen == Screen::MainMenu && world.resource::<Saves>().current.is_some() {
                campaign::save(world);
            }
            if from == Screen::Debrief {
                let mut campaign = world.resource_mut::<Campaign>();
                campaign::claim(&mut campaign, None);
                // The report's reward was taken before this.
                campaign::save(world);
            }
            let back = screen == Screen::InGame && from != Screen::Paused;
            if !(back && campaign::resume(world)) {
                // Giving up from the pause menu lets the checkpoint go.
                if screen == Screen::InGame && from == Screen::Paused {
                    world.resource_mut::<Campaign>().profile.checkpoint = None;
                    campaign::save(world);
                }
                campaign::go_home(world);
                // A report quit before its reward was taken opens again.
                if screen == Screen::InGame && world.resource::<Campaign>().debrief.is_some() {
                    screen = Screen::Debrief;
                }
            }
            screen
        }
        Transition::Deploy => {
            campaign::deploy(world);
            Screen::InGame
        }
        Transition::Practice => {
            campaign::enter_pit(world);
            Screen::InGame
        }
    };
    match target {
        Screen::GameOver => campaign::fallen(world),
        Screen::Debrief => campaign::extracted(world),
        // Whatever was changed at a station is kept.
        Screen::InGame if from == Screen::Station => campaign::save(world),
        _ => {}
    }
    if matches!(target, Screen::Settings | Screen::Saves) && from != target {
        world.resource_mut::<SettingsOrigin>().0 = from;
    }
    world.resource_mut::<NextState<Screen>>().set(target);
}

/// A bare arena run, for screenshots.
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
        assert_eq!(first, Some(Transition::Home(Screen::Intro)));
        assert_eq!(
            go(Screen::MainMenu, Intent::Play),
            Some(Transition::Home(Screen::InGame))
        );
        for from in [Screen::Paused, Screen::GameOver] {
            let retry = transition(from, Intent::Restart, from, false);
            assert_eq!(retry, Some(Transition::Home(Screen::InGame)));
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
    fn a_pause_cannot_displace_extraction() {
        let asked = vec![Intent::Pause, Intent::Extracted];
        let chosen = first_valid(Screen::InGame, asked, Screen::MainMenu, true);
        assert_eq!(chosen.map(|c| c.0), Some(Intent::Extracted));
    }

    #[test]
    fn menus_cannot_skip_states() {
        assert_eq!(go(Screen::MainMenu, Intent::Resume), None);
        assert_eq!(go(Screen::GameOver, Intent::Resume), None);
        assert_eq!(go(Screen::Settings, Intent::Play), None);
    }
}
