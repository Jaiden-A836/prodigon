//! Body parts that wear down under fire, come off, and change how what is left
//! fights.

use bevy::prelude::*;

use super::{Body, Species};

/// One piece that can be shot off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Head,
    ArmL,
    ArmR,
    LegL,
    LegR,
}

impl Part {
    /// Every part there is.
    pub const ALL: [Self; 5] = [Self::Head, Self::ArmL, Self::ArmR, Self::LegL, Self::LegR];

    /// The share of a monster's full health it takes to tear this off.
    fn toughness(self) -> f32 {
        match self {
            Self::Head => 0.7,
            _ => 0.35,
        }
    }
}

/// What has been done to each part of one monster.
#[derive(Clone, Copy, Debug, Default)]
pub struct Limbs {
    wear: [f32; 5],
    lost: u8,
}

impl Limbs {
    /// Whether a part has come off.
    pub fn lost(&self, part: Part) -> bool {
        self.lost & (1 << part as u8) != 0
    }

    /// Wears a part by a blow and says whether that tore it off.
    pub fn wear(&mut self, part: Part, amount: f32, full_health: f32) -> bool {
        if self.lost(part) {
            return false;
        }
        self.wear[part as usize] += amount;
        let off = self.wear[part as usize] >= full_health * part.toughness();
        if off {
            self.lost |= 1 << part as u8;
        }
        off
    }

    /// How much of its speed it still has.
    pub fn pace(&self) -> f32 {
        let count = |a, b| u8::from(self.lost(a)) + u8::from(self.lost(b));
        let legs = match count(Part::LegL, Part::LegR) {
            0 => 1.0,
            1 => 0.45,
            _ => 0.2,
        };
        // It runs on its forelegs too.
        legs * (1.0 - 0.2 * f32::from(count(Part::ArmL, Part::ArmR)))
    }
}

/// The shape of a body, which decides where its parts are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    /// On all fours, head out in front.
    Beast,
    /// Stands on two legs with two arms.
    Upright,
    /// A sac on two legs.
    Squat,
    /// Nothing that comes off: rulers, nests and whatever flies.
    Whole,
}

impl Build {
    /// The build of a species.
    pub fn of(species: Species) -> Self {
        use Species as S;
        match species {
            S::Gnasher | S::Skitter | S::Creeper | S::Ramhound | S::Leechling => Self::Beast,
            S::Warden
            | S::Hulk
            | S::Tether
            | S::Sightline
            | S::Bulwark
            | S::Stitcher
            | S::Carver
            | S::Chorister
            | S::Ashwalker
            | S::Surgeon
            | S::Kilnback
            | S::Smelter
            | S::Drowner
            | S::Frostjaw
            | S::Slab
            | S::Censer
            | S::Gravecaller
            | S::ValvePriest
            | S::Mender
            | S::Shellbearer
            | S::Drummer
            | S::Lamplighter
            | S::Puppeteer => Self::Upright,
            S::Retcher | S::Bloater | S::Mimic => Self::Squat,
            S::Shrike
            | S::Wraith
            | S::Cinderwasp
            | S::Gasbag
            | S::Hookwing
            | S::VultureEngine
            | S::Skullcap
            | S::Spinegraft
            | S::Swellworm
            | S::Splitlouse
            | S::Nest
            | S::FurnaceTitan
            | S::DrownedEngine
            | S::MotherStitch
            | S::Bellkeeper
            | S::Stormkite
            | S::Hivemind
            | S::SlagSerpent
            | S::Twins
            | S::Keystone => Self::Whole,
        }
    }
}

/// The part a blow at a spot lands on, for those that come apart.
pub fn struck(species: Species, body: &Body, at: Vec3) -> Option<Part> {
    let local = Quat::from_rotation_y(-body.yaw) * (at - body.pos);
    let up = local.y / body.height;
    let left = local.x < 0.0;
    let arm = if left { Part::ArmL } else { Part::ArmR };
    let leg = if left { Part::LegL } else { Part::LegR };
    // A slam comes down on the crown from dead centre and takes no one part.
    if up >= 0.999 && local.xz().length_squared() < 1e-6 {
        return None;
    }
    match Build::of(species) {
        Build::Beast if up > 0.6 => (local.z < 0.0).then_some(Part::Head),
        Build::Beast => Some(if local.z < 0.1 { arm } else { leg }),
        Build::Upright if up > 0.82 => Some(Part::Head),
        Build::Upright if up < 0.42 => Some(leg),
        // Out to the side of the chest; the middle is just the body.
        Build::Upright => (local.x.abs() > body.radius * 0.55).then_some(arm),
        Build::Squat => (up < 0.35).then_some(leg),
        Build::Whole => None,
    }
}
