//! The whole player input for one simulation tick.

use bevy::prelude::*;

/// Held buttons. Presses are derived inside the simulation so that it stays
/// independent of the frame rate of whoever drives it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Buttons {
    pub fire: bool,
    pub secondary: bool,
    pub melee: bool,
    pub grenade: bool,
    pub jump: bool,
    pub sprint: bool,
    pub crouch: bool,
    pub interact: bool,
    pub dash: bool,
    pub hook: bool,
    pub weapon: [bool; 4],
}

/// What the player is asking for on the current tick.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct PlayerInput {
    /// x: strafe right, y: forward. Length at most 1.
    pub movement: Vec2,
    pub yaw: f32,
    pub pitch: f32,
    pub held: Buttons,
    /// Buttons held on the previous tick, maintained by the simulation.
    pub previous: Buttons,
}

impl PlayerInput {
    /// Whether a button went down on this tick.
    pub fn pressed(&self, button: impl Fn(&Buttons) -> bool) -> bool {
        button(&self.held) && !button(&self.previous)
    }
}
