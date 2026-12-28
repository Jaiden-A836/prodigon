//! The weapon animations beyond recoil and sway: how each class of weapon is
//! drawn, kicks and settles, what is done with an idle one, the melee swings
//! and the parts that turn.
//!
//! Every move is stepped at ten frames a second, as the monsters are.

use bevy::prelude::*;
use prodigon_sim::weapons::Frame;

use crate::heft::Heft;

/// Frames a second the hand-timed moves are drawn at.
const RATE: f32 = 12.0;
/// Seconds of standing idle before a weapon is fiddled with.
pub const PATIENCE: f32 = 5.0;
/// Seconds one fidget takes.
const FIDGET: f32 = 1.6;

/// A shift and a turn (pitch, yaw, roll) added to the hand.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Offset {
    pub at: Vec3,
    pub turn: Vec3,
}

impl Offset {
    fn new(at: [f32; 3], turn: [f32; 3]) -> Self {
        Self {
            at: at.into(),
            turn: turn.into(),
        }
    }

    fn scaled(self, by: f32) -> Self {
        Self {
            at: self.at * by,
            turn: self.turn * by,
        }
    }

    pub fn and(self, other: Self) -> Self {
        Self {
            at: self.at + other.at,
            turn: self.turn + other.turn,
        }
    }
}

fn stepped(t: f32) -> f32 {
    (t * RATE).floor() / RATE
}

/// Up and back down again as `u` runs from 0 to 1, flat outside it.
fn arc(u: f32) -> f32 {
    if u <= 0.0 || u >= 1.0 {
        return 0.0;
    }
    (u * std::f32::consts::PI).sin()
}

/// Bringing a weapon up, `left` running from 1 when it is chosen to 0 when it
/// is ready. Light ones are flicked up, heavy ones hauled.
pub fn draw(heft: Heft, left: f32) -> Offset {
    let settle = arc((1.0 - left) * 2.0 - 1.0);
    match heft {
        Heft::Light => Offset::new(
            [0.03 * left, -0.12 * left, 0.0],
            [-0.5 * left, 0.0, -1.2 * left],
        ),
        Heft::Medium => Offset::new(
            [0.0, -0.14 * left, 0.02 * left],
            [-0.7 * left + 0.12 * settle, 0.3 * left, 0.0],
        ),
        Heft::Heavy => Offset::new(
            [0.05 * left, -0.16 * left, 0.0],
            [-0.4 * left - 0.08 * settle, 0.6 * left, 0.5 * left],
        ),
        Heft::Super => Offset::new(
            [-0.04 * left, -0.2 * left - 0.015 * settle, 0.05 * left],
            [-left - 0.1 * settle, -0.3 * left, -0.35 * left],
        ),
    }
}

/// What follows a shot besides the throw back: light weapons chatter, medium
/// ones flip, heavy ones are wrenched aside to be worked and the largest climb.
pub fn recoil(heft: Heft, since: f32) -> Offset {
    let t = stepped(since);
    match heft {
        Heft::Light => {
            if since > 0.12 {
                return Offset::default();
            }
            let side = if ((since * 40.0) as u32).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            Offset::new([0.004 * side, 0.002, 0.0], [0.0, 0.0, 0.035 * side])
        }
        Heft::Medium => Offset::new([0.0, 0.012, 0.0], [0.22, 0.0, 0.06]).scaled(arc(t / 0.28)),
        Heft::Heavy => Offset::new([0.02, 0.0, 0.0], [0.16, 0.0, 0.0])
            .scaled(arc(t / 0.22))
            // Rolled over to see the breech, once the kick is spent.
            .and(
                Offset::new([-0.035, -0.02, 0.01], [-0.1, 0.25, 0.6]).scaled(arc((t - 0.25) / 0.5)),
            ),
        Heft::Super => Offset::new([0.0, 0.035, 0.03], [0.5, -0.1, -0.12])
            .scaled(arc(t / 0.55))
            .and(Offset::new([-0.02, -0.05, 0.0], [-0.3, 0.3, 0.4]).scaled(arc((t - 0.55) / 0.55))),
    }
}

/// Fiddling with a weapon that has not been used for a while, `idle` seconds
/// since anything happened. Three moves take turns.
pub fn fidget(heft: Heft, idle: f32) -> Offset {
    let past = idle - PATIENCE;
    if past < 0.0 {
        return Offset::default();
    }
    let turn = (past / PATIENCE) as u32;
    let u = stepped(past % PATIENCE) / FIDGET;
    if u >= 1.0 {
        return Offset::default();
    }
    // Eased in, held, then eased out.
    let hold = (arc(u) * 1.6).min(1.0);
    let weight = match heft {
        Heft::Light => 1.0,
        Heft::Medium => 0.85,
        Heft::Heavy => 0.7,
        Heft::Super => 0.55,
    };
    match turn % 3 {
        // Turned over to look at the near side.
        0 => Offset::new([-0.04, 0.012, 0.02], [0.05, 0.45, 0.75]),
        // Raised and sighted along.
        1 => Offset::new([-0.065, 0.02, 0.03], [0.05, -0.12, -0.1]),
        // Hefted: tossed up a little and caught, twice.
        _ => Offset::new(
            [0.0, 0.035 * (u * 12.6).sin().max(0.0), 0.0],
            [0.2, 0.0, 0.0],
        ),
    }
    .scaled(hold * weight)
}

/// The body's own movement: tucked in at a run, floating in a jump and leant
/// into a sidestep.
pub fn carriage(run: f32, rising: f32, strafe: f32) -> Offset {
    Offset {
        at: Vec3::new(
            -0.012 * strafe,
            -0.012 * run - (rising * 0.004).clamp(-0.03, 0.03),
            0.018 * run,
        ),
        turn: Vec3::new(
            -0.06 * run + (rising * 0.012).clamp(-0.1, 0.1),
            0.05 * run,
            -0.09 * strafe,
        ),
    }
}

/// Where the melee weapon is, `left` running from 1 to 0, and how the gun makes
/// way for it. The `nth` blow is a chop, a backhand or a thrust in turn.
pub fn swing(nth: u32, left: f32) -> (Vec3, Quat, Offset) {
    let t = ((1.0 - left) * 6.0).floor() / 6.0;
    let out = arc(1.0 - left);
    match nth % 3 {
        0 => (
            Vec3::new(-0.42 + 0.6 * t, 0.22 - 0.38 * t, -0.35),
            Quat::from_rotation_z(0.9 - 2.1 * t) * Quat::from_rotation_x(-0.7 * t),
            Offset::new([-0.1, 0.035, -0.13], [0.0, 0.9, 0.0]).scaled(out),
        ),
        1 => (
            Vec3::new(0.34 - 0.72 * t, -0.02 - 0.08 * t, -0.34),
            Quat::from_rotation_z(-1.3 + 0.2 * t) * Quat::from_rotation_y(0.6 - 1.2 * t),
            Offset::new([0.06, -0.06, 0.02], [-0.25, -0.5, -0.5]).scaled(out),
        ),
        _ => (
            Vec3::new(-0.16 + 0.06 * t, -0.14 + 0.08 * t, -0.2 - 0.32 * arc(t)),
            Quat::from_rotation_x(-1.45),
            Offset::new([0.05, -0.04, 0.07], [0.15, -0.3, 0.2]).scaled(out),
        ),
    }
}

/// How the working part of a weapon turns about its own middle: angles about
/// the barrel and across it. `since` is the time from the last shot and `spun`
/// the turns built up by firing.
pub fn turn(frame: Frame, since: f32, spun: f32) -> (f32, f32) {
    let t = stepped(since);
    let step = std::f32::consts::TAU;
    match frame {
        // Running gear keeps spinning for as long as it is fed.
        Frame::Drill | Frame::Thresher | Frame::Ripsaw | Frame::Twinspit => (spun, 0.0),
        // Drums and cylinders index round one place a shot.
        Frame::Stub | Frame::Hopper | Frame::Limpet | Frame::Mortar => {
            (step / 6.0 * (t / 0.25).min(1.0), 0.0)
        }
        // Breeches and levers are thrown open and shut again.
        Frame::Coachlock | Frame::Doorknocker | Frame::Anvil => (0.0, -0.9 * arc((t - 0.2) / 0.6)),
        Frame::Toll => (0.0, 0.5 * (t * 18.0).sin() * (1.0 - t / 0.9).max(0.0)),
        Frame::Lodestone | Frame::Choir | Frame::Crucible => (step * (1.0 - (-3.0 * t).exp()), 0.0),
        _ => (0.0, 0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every move starts and ends where the weapon rests, so none jumps.
    #[test]
    fn moves_return_to_rest() {
        for heft in [Heft::Light, Heft::Medium, Heft::Heavy, Heft::Super] {
            assert_eq!(draw(heft, 0.0), Offset::default());
            assert_eq!(recoil(heft, 3.0).at.length(), 0.0);
            assert_eq!(fidget(heft, 1.0), Offset::default());
            assert_eq!(fidget(heft, PATIENCE + FIDGET + 0.1), Offset::default());
            assert!(fidget(heft, PATIENCE + FIDGET / 2.0) != Offset::default());
        }
    }

    #[test]
    fn blows_take_turns() {
        assert!(swing(0, 0.5).0 != swing(1, 0.5).0);
        assert!(swing(1, 0.5).0 != swing(2, 0.5).0);
        assert_eq!(swing(3, 0.5).0, swing(0, 0.5).0);
    }
}
