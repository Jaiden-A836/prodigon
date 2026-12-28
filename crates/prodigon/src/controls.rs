//! Rebindable actions, mouse look and the bridge into the simulation.

use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};
use leafwing_input_manager::{plugin::InputManagerSystem, prelude::*};
use prodigon_sim::{SimTick, input::Buttons, input::PlayerInput, tuning};
use serde::{Deserialize, Serialize};

use crate::{flow::Screen, settings::Settings};

/// Everything a key or mouse button can be bound to.
#[derive(Actionlike, Reflect, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Action {
    Forward,
    Back,
    StrafeLeft,
    StrafeRight,
    Sprint,
    Jump,
    Crouch,
    Fire,
    Secondary,
    Melee,
    Grenade,
    Dash,
    Hook,
    Interact,
    Weapon1,
    Weapon2,
    Weapon3,
    Weapon4,
}

/// The key or mouse button assigned to an action.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Binding {
    Key(KeyCode),
    Mouse(MouseButton),
}

impl Binding {
    pub fn label(self) -> String {
        match self {
            Self::Mouse(MouseButton::Left) => "LMB".into(),
            Self::Mouse(MouseButton::Right) => "RMB".into(),
            Self::Mouse(MouseButton::Middle) => "MMB".into(),
            Self::Mouse(other) => format!("{other:?}").to_uppercase(),
            Self::Key(KeyCode::ShiftLeft) => "SHIFT".into(),
            Self::Key(KeyCode::ControlLeft) => "CTRL".into(),
            Self::Key(key) => format!("{key:?}")
                .trim_start_matches("Key")
                .trim_start_matches("Digit")
                .to_uppercase(),
        }
    }
}

/// The player's full control layout.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Bindings(Vec<(Action, Binding)>);

impl Default for Bindings {
    fn default() -> Self {
        use Action::*;
        use Binding::{Key, Mouse};
        Self(vec![
            (Forward, Key(KeyCode::KeyW)),
            (Back, Key(KeyCode::KeyS)),
            (StrafeLeft, Key(KeyCode::KeyA)),
            (StrafeRight, Key(KeyCode::KeyD)),
            (Sprint, Key(KeyCode::ShiftLeft)),
            (Jump, Key(KeyCode::Space)),
            (Crouch, Key(KeyCode::ControlLeft)),
            (Fire, Mouse(MouseButton::Left)),
            (Secondary, Mouse(MouseButton::Right)),
            (Melee, Key(KeyCode::KeyF)),
            (Grenade, Key(KeyCode::KeyQ)),
            (Dash, Key(KeyCode::KeyV)),
            (Hook, Key(KeyCode::KeyG)),
            (Interact, Key(KeyCode::KeyE)),
            (Weapon1, Key(KeyCode::Digit1)),
            (Weapon2, Key(KeyCode::Digit2)),
            (Weapon3, Key(KeyCode::Digit3)),
            (Weapon4, Key(KeyCode::Digit4)),
        ])
    }
}

impl Bindings {
    /// The input currently bound to an action.
    pub fn get(&self, action: Action) -> Option<Binding> {
        let own = self.0.iter().find(|(a, _)| *a == action).map(|(_, b)| *b);
        // Layouts saved before a move existed still get its key, unless it
        // has since been given to something else.
        own.or_else(|| {
            let key = Binding::Key(match action {
                Action::Dash => KeyCode::KeyV,
                Action::Hook => KeyCode::KeyG,
                _ => return None,
            });
            self.0.iter().all(|(_, b)| *b != key).then_some(key)
        })
    }

    /// The bound key's name for an action, or dashes when unbound.
    pub fn label(&self, action: Action) -> String {
        self.get(action)
            .map_or_else(|| "---".into(), Binding::label)
    }

    /// Binds an action, handing its old binding to whoever held the new one.
    pub fn set(&mut self, action: Action, binding: Binding) {
        for missing in [Action::Dash, Action::Hook] {
            if self.0.iter().all(|(a, _)| *a != missing)
                && let Some(key) = self.get(missing)
            {
                self.0.push((missing, key));
            }
        }
        let old = self.get(action);
        self.0.retain(|(a, _)| *a != action);
        if let Some(old) = old {
            for entry in &mut self.0 {
                if entry.1 == binding {
                    entry.1 = old;
                }
            }
        }
        self.0.push((action, binding));
    }

    /// The layout in the form the input library reads.
    fn input_map(&self) -> InputMap<Action> {
        let mut map = InputMap::default();
        for (action, _) in Self::default().0 {
            let Some(binding) = self.get(action) else {
                continue;
            };
            match binding {
                Binding::Key(key) => map.insert(action, key),
                Binding::Mouse(button) => map.insert(action, button),
            };
        }
        map
    }
}

/// Where the player is looking. Updated every frame so aim never lags.
#[derive(Resource, Default, Clone, Copy)]
pub struct Look {
    pub yaw: f32,
    pub pitch: f32,
}

/// Buttons seen since the last tick, so that a short tap is never lost.
#[derive(Resource, Default)]
struct Latch(Buttons);

/// Turns device input into simulation input.
pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    /// Registers input handling and the simulation step.
    fn build(&self, app: &mut App) {
        app.add_plugins(InputManagerPlugin::<Action>::default())
            .init_resource::<Look>()
            .init_resource::<Latch>()
            .add_systems(Startup, spawn_controls)
            .add_systems(
                PreUpdate,
                (look, latch)
                    .after(InputManagerSystem::Update)
                    .run_if(in_state(Screen::InGame)),
            )
            .add_systems(Update, rebuild_map.run_if(resource_changed::<Settings>))
            .add_systems(OnExit(Screen::InGame), clear_latch)
            .add_systems(FixedUpdate, simulate.run_if(in_state(Screen::InGame)));
    }
}

/// The entity that carries the input map and its action state.
#[derive(Component)]
struct Controls;

/// Creates the entity that holds the input state.
fn spawn_controls(mut commands: Commands, settings: Res<Settings>) {
    commands.spawn((Controls, settings.bindings.input_map()));
}

/// Picks up changed bindings.
fn rebuild_map(settings: Res<Settings>, mut map: Single<&mut InputMap<Action>, With<Controls>>) {
    **map = settings.bindings.input_map();
}

/// Turns mouse motion into aim.
fn look(
    motion: Res<AccumulatedMouseMotion>,
    settings: Res<Settings>,
    player: Res<prodigon_sim::player::Player>,
    mut look: ResMut<Look>,
) {
    let zoom = if player.arsenal.zoomed { 0.4 } else { 1.0 };
    let delta = motion.delta * 0.0018 * settings.sensitivity * zoom;
    look.yaw = (look.yaw - delta.x).rem_euclid(std::f32::consts::TAU);
    let limit = tuning::player::PITCH_LIMIT;
    look.pitch = (look.pitch - delta.y).clamp(-limit, limit);
}

/// The buttons that are down right now.
fn held(actions: &ActionState<Action>) -> Buttons {
    let down = |a| actions.pressed(&a) || actions.just_pressed(&a);
    Buttons {
        fire: down(Action::Fire),
        secondary: down(Action::Secondary),
        melee: down(Action::Melee),
        grenade: down(Action::Grenade),
        dash: down(Action::Dash),
        hook: down(Action::Hook),
        jump: down(Action::Jump),
        sprint: down(Action::Sprint),
        crouch: down(Action::Crouch),
        interact: down(Action::Interact),
        weapon: [
            down(Action::Weapon1),
            down(Action::Weapon2),
            down(Action::Weapon3),
            down(Action::Weapon4),
        ],
    }
}

/// Remembers quick taps until the simulation has seen them.
fn latch(actions: Single<&ActionState<Action>, With<Controls>>, mut latch: ResMut<Latch>) {
    merge(&mut latch.0, held(&actions));
}

/// Adds every button that is down now to those seen since the last tick.
fn merge(seen: &mut Buttons, now: Buttons) {
    // Taken apart so that a new button cannot be left out.
    let Buttons {
        fire,
        secondary,
        melee,
        grenade,
        jump,
        sprint,
        crouch,
        interact,
        dash,
        hook,
        weapon,
    } = now;
    seen.fire |= fire;
    seen.secondary |= secondary;
    seen.melee |= melee;
    seen.grenade |= grenade;
    seen.jump |= jump;
    seen.sprint |= sprint;
    seen.crouch |= crouch;
    seen.interact |= interact;
    seen.dash |= dash;
    seen.hook |= hook;
    for (slot, down) in seen.weapon.iter_mut().zip(weapon) {
        *slot |= down;
    }
}

/// Forgets taps the simulation has used.
fn clear_latch(mut latch: ResMut<Latch>) {
    latch.0 = Buttons::default();
}

/// Feeds the current input to one simulation step.
fn simulate(world: &mut World) {
    let mut query = world.query_filtered::<&ActionState<Action>, With<Controls>>();
    let Ok(actions) = query.single(world) else {
        return;
    };
    let axis = |positive, negative| {
        f32::from(actions.pressed(&positive)) - f32::from(actions.pressed(&negative))
    };
    let movement = Vec2::new(
        axis(Action::StrafeRight, Action::StrafeLeft),
        axis(Action::Forward, Action::Back),
    )
    .normalize_or_zero();
    let now = held(actions);
    let buttons = std::mem::replace(&mut world.resource_mut::<Latch>().0, now);
    let look = *world.resource::<Look>();
    let mut input = world.resource_mut::<PlayerInput>();
    input.movement = movement;
    input.yaw = look.yaw;
    input.pitch = look.pitch;
    input.held = buttons;
    world.run_schedule(SimTick);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tap between ticks is kept, whichever button it was.
    #[test]
    fn taps_of_dash_and_hook_are_latched() {
        let mut seen = Buttons::default();
        let tap = Buttons {
            dash: true,
            hook: true,
            ..default()
        };
        merge(&mut seen, tap);
        merge(&mut seen, Buttons::default());
        assert!(seen.dash && seen.hook);
    }

    /// A layout saved without Dash and Hook still gets their keys bound.
    #[test]
    fn old_layouts_get_the_newer_moves() {
        let mut old = Bindings::default();
        old.0
            .retain(|(a, _)| !matches!(a, Action::Dash | Action::Hook));
        let key = |k| Some(Binding::Key(k));
        assert_eq!(old.get(Action::Dash), key(KeyCode::KeyV));
        old.set(Action::Jump, Binding::Key(KeyCode::KeyG));
        assert_eq!(old.get(Action::Hook), key(KeyCode::Space));
    }

    /// No input ends up bound to two actions.
    #[test]
    fn rebinding_swaps_instead_of_duplicating() {
        let mut bindings = Bindings::default();
        bindings.set(Action::Jump, Binding::Key(KeyCode::KeyW));
        assert_eq!(
            bindings.get(Action::Jump),
            Some(Binding::Key(KeyCode::KeyW))
        );
        assert_eq!(
            bindings.get(Action::Forward),
            Some(Binding::Key(KeyCode::Space))
        );
    }
}
