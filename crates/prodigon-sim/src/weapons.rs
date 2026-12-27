//! The four weapons the Vanguard carries, the gun-bash and the grenade. No
//! ammunition anywhere: rhythm and range are the limits.

mod fire;
pub mod gun;
mod items;
mod kit;
pub mod resolve;
pub mod shots;

pub use fire::{Rack, arsenal};
pub use gun::{
    Action, Barrel, CRUCIBLE_CHARGE, Core, Delivery, Frame, FrameSpec, Gun, NAMED, Twist, UNIQUES,
    unique_name,
};
pub use items::{Piece, Rarity, Sight, Slot, Stat, Stock};
pub use kit::{COMBO_TIME, Melee, MeleeSpec, Nade};
pub use resolve::{Blows, Patch, PatchKind};
pub use shots::{Shot, ShotKind};

use bevy::prelude::*;

/// Weapons carried at once.
pub const SLOTS: usize = 4;

/// Which weapon is out and how long each action still has to cool down.
#[derive(Clone, Copy, Debug)]
pub struct Arsenal {
    pub guns: [Option<Gun>; SLOTS],
    /// The slot in hand.
    pub current: usize,
    /// Remaining cooldown of each slot.
    pub cooldowns: [f32; SLOTS],
    pub secondary: [f32; SLOTS],
    pub melee: f32,
    pub grenade: f32,
    /// True while the sight is up.
    pub zoomed: bool,
    /// A Duelist or Anchor is inside gun-bash reach.
    pub execution_in_reach: bool,
    /// Kills towards the next Crucible shot.
    pub crucible: u32,
    /// Seconds of quickened fire left from a kill.
    pub haste: f32,
    /// How far a wind-up action has spun, 0 to 1.
    pub wind: f32,
    /// Seconds a pressure action has been held.
    pub pressure: f32,
    /// Trigger pulls, for every-so-many effects.
    pub shots: u32,
    /// Hits landed, for every-so-many effects.
    pub hits: u32,
    /// Trigger pulls since something was last hit.
    pub patience: u32,
    /// The enemy hit last.
    pub marked: Option<Entity>,
    /// The enemy a harpoon is stuck in.
    pub tethered: Option<Entity>,
    /// Bolts held by a Lodestone.
    pub caught: u32,
    /// Rounds still to leave the current burst, and the wait for the next.
    pub queued: u32,
    pub queue_timer: f32,
    /// Extra spread of the queued rounds.
    pub queue_spread: f32,
    /// Put away: nothing can be fired or thrown.
    pub holstered: bool,
    /// Carrying something, so the second trigger is not free.
    pub laden: bool,
    /// Seconds between grenades.
    pub grenade_wait: f32,
    /// The melee weapon carried.
    pub blade: Melee,
    /// The grenade carried, if any.
    pub nade: Option<Nade>,
    /// Blows landed in a row, and how long the row lasts.
    pub combo: u32,
    pub combo_left: f32,
    /// 0 to 1: how hot the rotary guns have run.
    pub heat: f32,
    /// Chunks waiting in the Gib Hopper.
    pub chunks: u32,
    /// The second trigger is steering a rocket.
    pub guiding: bool,
}

impl Arsenal {
    pub fn new(guns: [Option<Gun>; SLOTS]) -> Self {
        Self {
            guns,
            current: guns.iter().position(Option::is_some).unwrap_or(0),
            cooldowns: [0.0; SLOTS],
            secondary: [0.0; SLOTS],
            melee: 0.0,
            grenade: 0.0,
            zoomed: false,
            execution_in_reach: false,
            crucible: 0,
            haste: 0.0,
            wind: 0.0,
            pressure: 0.0,
            shots: 0,
            hits: 0,
            patience: 0,
            marked: None,
            tethered: None,
            caught: 0,
            queued: 0,
            queue_timer: 0.0,
            queue_spread: 0.0,
            holstered: false,
            laden: false,
            grenade_wait: crate::tuning::grenade::COOLDOWN,
            blade: Melee::Fists,
            nade: Some(Nade::Frag),
            combo: 0,
            combo_left: 0.0,
            heat: 0.0,
            chunks: 0,
            guiding: false,
        }
    }

    /// The weapon in hand.
    pub fn gun(&self) -> Gun {
        self.guns[self.current].unwrap_or_else(|| Gun::plain(Frame::Stub))
    }
}

impl Default for Arsenal {
    /// The three arena weapons, used outside the campaign.
    fn default() -> Self {
        Self::new([
            Some(Gun::plain(Frame::Riveter)),
            Some(Gun::plain(Frame::Boiler)),
            Some(Gun::plain(Frame::Lance)),
            None,
        ])
    }
}

#[cfg(test)]
mod tests;
