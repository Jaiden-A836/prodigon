//! What each region is made of: its surfaces and the colour of its lamps.

use bevy::prelude::*;
use prodigon_sim::{arena::BlockKind, region::Region};

use crate::render::textures::Tex;

pub struct Theme {
    pub floor: Tex,
    pub wall: Tex,
    pub pillar: Tex,
    pub platform: Tex,
    /// What lies in the pools.
    pub liquid: Tex,
    pub warm: Vec3,
    pub cold: Vec3,
}

const FOUNDRY: Theme = Theme {
    floor: Tex::Concrete,
    wall: Tex::Stone,
    pillar: Tex::Rust,
    platform: Tex::Grate,
    liquid: Tex::Slag,
    warm: Vec3::new(1.0, 0.82, 0.55),
    cold: Vec3::new(0.55, 0.66, 0.8),
};

/// Slimed brick and live water under a sickly light.
const PUMPWORKS: Theme = Theme {
    floor: Tex::Grate,
    wall: Tex::Moss,
    pillar: Tex::Plate,
    platform: Tex::Grate,
    liquid: Tex::Water,
    warm: Vec3::new(0.82, 0.9, 0.55),
    cold: Vec3::new(0.4, 0.7, 0.62),
};

/// Frosted iron under hard blue lamps.
const COLD_STORE: Theme = Theme {
    floor: Tex::Frost,
    wall: Tex::Frost,
    pillar: Tex::Rust,
    platform: Tex::Plate,
    liquid: Tex::Water,
    warm: Vec3::new(0.78, 0.86, 0.95),
    cold: Vec3::new(0.46, 0.6, 0.92),
};

/// Black dressed stone and a light the colour of old blood.
const UNDERCROFT: Theme = Theme {
    floor: Tex::Ashlar,
    wall: Tex::Ashlar,
    pillar: Tex::Stone,
    platform: Tex::Concrete,
    liquid: Tex::Murk,
    warm: Vec3::new(1.0, 0.6, 0.42),
    cold: Vec3::new(0.62, 0.45, 0.66),
};

/// The theme of a level by its name; anything unnamed is the foundry.
pub fn of(name: &str) -> &'static Theme {
    match Region::ALL.into_iter().find(|r| r.name() == name) {
        Some(Region::Pumpworks) => &PUMPWORKS,
        Some(Region::ColdStore) => &COLD_STORE,
        Some(Region::Undercroft) => &UNDERCROFT,
        _ => &FOUNDRY,
    }
}

impl Theme {
    pub fn texture(&self, kind: BlockKind) -> Tex {
        match kind {
            BlockKind::Wall => self.wall,
            BlockKind::Pillar => self.pillar,
            BlockKind::Crate => Tex::Crate,
            BlockKind::Platform => self.platform,
        }
    }
}
