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
    platform: Tex::Plate,
    liquid: Tex::Slag,
    warm: Vec3::new(1.0, 0.82, 0.55),
    cold: Vec3::new(0.55, 0.66, 0.8),
};

/// Slimed brick and live water under a sickly light.
const PUMPWORKS: Theme = Theme {
    floor: Tex::Grate,
    wall: Tex::Moss,
    pillar: Tex::Plate,
    platform: Tex::Plate,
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
    platform: Tex::Stone,
    liquid: Tex::Murk,
    warm: Vec3::new(1.0, 0.6, 0.42),
    cold: Vec3::new(0.62, 0.45, 0.66),
};

/// Pale dressed stone in gold candlelight.
const CATHEDRAL: Theme = Theme {
    floor: Tex::Ashlar,
    wall: Tex::Stone,
    pillar: Tex::Stone,
    platform: Tex::Ashlar,
    liquid: Tex::Murk,
    warm: Vec3::new(1.15, 0.9, 0.5),
    cold: Vec3::new(0.62, 0.55, 0.85),
};

/// Burnt ground and rusted iron under a red sky.
const ASH_FIELDS: Theme = Theme {
    floor: Tex::Ash,
    wall: Tex::Rust,
    pillar: Tex::Rust,
    platform: Tex::Plate,
    liquid: Tex::Slag,
    warm: Vec3::new(1.1, 0.62, 0.4),
    cold: Vec3::new(0.6, 0.55, 0.55),
};

/// Cracked white tile under sickly lamps.
const HOSPITAL: Theme = Theme {
    floor: Tex::Tile,
    wall: Tex::Tile,
    pillar: Tex::Plate,
    platform: Tex::Plate,
    liquid: Tex::Murk,
    warm: Vec3::new(0.88, 0.98, 0.8),
    cold: Vec3::new(0.55, 0.75, 0.7),
};

/// The theme of a level by its name; anything unnamed is the foundry.
pub fn of(name: &str) -> &'static Theme {
    match Region::ALL.into_iter().find(|r| r.name() == name) {
        Some(Region::Pumpworks) => &PUMPWORKS,
        Some(Region::ColdStore) => &COLD_STORE,
        Some(Region::Undercroft) => &UNDERCROFT,
        Some(Region::Cathedral) => &CATHEDRAL,
        Some(Region::AshFields) => &ASH_FIELDS,
        Some(Region::Hospital) => &HOSPITAL,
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
            BlockKind::Deck | BlockKind::Unseen => Tex::Rust,
        }
    }
}
