//! How heavy each weapon is, so that its kick, shake, muzzle light and report
//! agree with one another.

use prodigon_sim::weapons::Frame;

/// The four classes of weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heft {
    Light,
    Medium,
    Heavy,
    Super,
}

impl Heft {
    /// The class of a weapon type.
    pub fn of(frame: Frame) -> Self {
        match frame {
            Frame::Riveter
            | Frame::Spiker
            | Frame::Furnace
            | Frame::ArcCoil
            | Frame::Twinspit
            | Frame::Thresher
            | Frame::Drill
            | Frame::Bellows
            | Frame::Prism => Self::Light,
            Frame::Stub
            | Frame::Ripsaw
            | Frame::Limpet
            | Frame::Choir
            | Frame::Lodestone
            | Frame::Flare
            | Frame::Punch
            | Frame::Hopper => Self::Medium,
            Frame::Boiler
            | Frame::Mortar
            | Frame::Harpoon
            | Frame::Toll
            | Frame::Fan
            | Frame::Arbalest => Self::Heavy,
            Frame::Lance
            | Frame::Ram
            | Frame::Crucible
            | Frame::Coachlock
            | Frame::Doorknocker
            | Frame::Longnail
            | Frame::Stovepipe
            | Frame::Anvil => Self::Super,
        }
    }

    /// How far the view jumps, in radians.
    pub fn punch(self) -> f32 {
        match self {
            Self::Light => 0.018,
            Self::Medium => 0.038,
            Self::Heavy => 0.072,
            Self::Super => 0.1,
        }
    }

    /// How far the weapon is thrown back in the hand.
    pub fn kick(self) -> f32 {
        match self {
            Self::Light => 0.65,
            Self::Medium => 1.35,
            Self::Heavy => 2.6,
            Self::Super => 3.4,
        }
    }

    /// How far the muzzle lights the room, in metres.
    pub fn light(self) -> f32 {
        match self {
            Self::Light => 6.5,
            Self::Medium => 8.0,
            Self::Heavy => 10.0,
            Self::Super => 12.0,
        }
    }

    /// Loudness and length of the low thump under the report.
    pub fn thump(self) -> (f32, f32) {
        match self {
            Self::Light => (0.3, 0.08),
            Self::Medium => (0.6, 0.16),
            Self::Heavy => (0.95, 0.3),
            Self::Super => (1.2, 0.45),
        }
    }
}
