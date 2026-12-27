//! Every kind of monster as one table of numbers. Behaviour that needs code of
//! its own is keyed off [`Attack`] and [`Movement`].

use crate::tuning::heal;

/// The part a monster plays in a fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Fodder,
    Duelist,
    Anchor,
    Support,
}

impl Role {
    /// The role's label on screen.
    pub fn name(self) -> &'static str {
        match self {
            Self::Fodder => "FODDER",
            Self::Duelist => "DUELIST",
            Self::Anchor => "ANCHOR",
            Self::Support => "SUPPORT",
        }
    }
}

/// How a monster gets about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Movement {
    Walk,
    /// Flies above the floor.
    Hover,
    /// Waits on the ceiling and drops.
    Perch,
    Rooted,
}

/// Which monster this is.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Species {
    #[default]
    Gnasher,
    Retcher,
    Warden,
    Hulk,
    Skitter,
    Bloater,
    Creeper,
    Shrike,
    Tether,
    Sightline,
    Bulwark,
    Stitcher,
    Nest,
    FurnaceTitan,
    DrownedEngine,
    MotherStitch,
    Bellkeeper,
}

/// The fixed numbers of a species.
pub struct SpeciesSpec {
    pub name: &'static str,
    pub role: Role,
    pub health: f32,
    pub radius: f32,
    pub height: f32,
    pub speed: f32,
    pub detect: f32,
    pub cooldown: f32,
    pub heal: f32,
    pub score: u32,
    /// Overkill that tears the body apart.
    pub gib_at: f32,
    /// How little a hit pushes it.
    pub mass: f32,
    /// Damage that makes it flinch, and for how long.
    pub flinch_at: f32,
    pub flinch: f32,
    pub movement: Movement,
    /// Only engages what it can see.
    pub needs_sight: bool,
    /// What it takes out of a room's budget.
    pub cost: u32,
}

const BASE: SpeciesSpec = SpeciesSpec {
    name: "GNASHER",
    role: Role::Fodder,
    health: 30.0,
    radius: 0.4,
    height: 1.1,
    speed: 7.2,
    detect: 50.0,
    cooldown: 0.5,
    heal: heal::FODDER,
    score: 10,
    gib_at: 14.0,
    mass: 1.0,
    flinch_at: 8.0,
    flinch: 0.18,
    movement: Movement::Walk,
    needs_sight: false,
    cost: 1,
};

const DUELIST: SpeciesSpec = SpeciesSpec {
    role: Role::Duelist,
    health: 140.0,
    radius: 0.45,
    height: 2.1,
    speed: 5.0,
    detect: 38.0,
    cooldown: 1.2,
    heal: heal::DUELIST,
    score: 50,
    gib_at: 45.0,
    mass: 2.0,
    flinch_at: 45.0,
    flinch: 0.28,
    needs_sight: true,
    cost: 5,
    ..BASE
};

const ANCHOR: SpeciesSpec = SpeciesSpec {
    role: Role::Anchor,
    health: 360.0,
    radius: 1.0,
    height: 2.6,
    speed: 1.7,
    detect: 24.0,
    cooldown: 1.4,
    heal: heal::ANCHOR,
    score: 100,
    gib_at: 80.0,
    mass: 7.0,
    flinch_at: 140.0,
    flinch: 0.3,
    cost: 10,
    ..BASE
};

const BOSS: SpeciesSpec = SpeciesSpec {
    health: 2400.0,
    radius: 1.4,
    height: 3.8,
    speed: 2.6,
    detect: 60.0,
    cooldown: 1.2,
    heal: 100.0,
    score: 1000,
    gib_at: 100_000.0,
    mass: 30.0,
    flinch_at: 100_000.0,
    cost: 40,
    ..ANCHOR
};

impl Species {
    pub const ALL: [Self; 17] = [
        Self::Gnasher,
        Self::Retcher,
        Self::Warden,
        Self::Hulk,
        Self::Skitter,
        Self::Bloater,
        Self::Creeper,
        Self::Shrike,
        Self::Tether,
        Self::Sightline,
        Self::Bulwark,
        Self::Stitcher,
        Self::Nest,
        Self::FurnaceTitan,
        Self::DrownedEngine,
        Self::MotherStitch,
        Self::Bellkeeper,
    ];

    pub fn role(self) -> Role {
        self.spec().role
    }

    pub fn is_boss(self) -> bool {
        matches!(
            self,
            Self::FurnaceTitan | Self::DrownedEngine | Self::MotherStitch | Self::Bellkeeper
        )
    }

    /// The tuning for this species.
    pub fn spec(self) -> &'static SpeciesSpec {
        match self {
            Self::Gnasher => &BASE,
            Self::Retcher => &SpeciesSpec {
                name: "RETCHER",
                needs_sight: true,
                cost: 2,
                ..BASE
            },
            Self::Warden => &SpeciesSpec {
                name: "WARDEN",
                ..DUELIST
            },
            Self::Hulk => &SpeciesSpec {
                name: "HULK",
                ..ANCHOR
            },
            Self::Skitter => &SpeciesSpec {
                name: "SKITTER",
                health: 12.0,
                radius: 0.3,
                height: 0.6,
                speed: 8.4,
                cooldown: 0.4,
                heal: 2.0,
                score: 5,
                gib_at: 6.0,
                mass: 0.6,
                flinch_at: 4.0,
                ..BASE
            },
            Self::Bloater => &SpeciesSpec {
                name: "BLOATER",
                health: 70.0,
                radius: 0.6,
                height: 1.5,
                speed: 3.6,
                score: 20,
                gib_at: 1.0,
                mass: 2.0,
                flinch_at: 30.0,
                cost: 3,
                ..BASE
            },
            Self::Creeper => &SpeciesSpec {
                name: "CREEPER",
                health: 25.0,
                height: 0.8,
                speed: 7.8,
                movement: Movement::Perch,
                cost: 2,
                ..BASE
            },
            Self::Shrike => &SpeciesSpec {
                name: "SHRIKE",
                health: 40.0,
                radius: 0.45,
                height: 0.9,
                speed: 4.5,
                cooldown: 1.6,
                movement: Movement::Hover,
                needs_sight: true,
                cost: 3,
                ..BASE
            },
            Self::Tether => &SpeciesSpec {
                name: "TETHER",
                health: 120.0,
                speed: 4.4,
                cooldown: 2.0,
                ..DUELIST
            },
            Self::Sightline => &SpeciesSpec {
                name: "SIGHTLINE",
                health: 90.0,
                speed: 3.8,
                detect: 55.0,
                cooldown: 2.4,
                flinch_at: 20.0,
                ..DUELIST
            },
            Self::Bulwark => &SpeciesSpec {
                name: "BULWARK",
                health: 300.0,
                radius: 0.8,
                height: 2.3,
                speed: 2.6,
                ..ANCHOR
            },
            Self::Stitcher => &SpeciesSpec {
                name: "STITCHER",
                role: Role::Support,
                health: 110.0,
                height: 2.0,
                speed: 4.2,
                cooldown: 3.0,
                score: 80,
                cost: 6,
                ..DUELIST
            },
            Self::Nest => &SpeciesSpec {
                name: "NEST",
                role: Role::Anchor,
                health: 260.0,
                radius: 0.9,
                height: 1.4,
                speed: 0.0,
                detect: 18.0,
                cooldown: 4.0,
                heal: heal::DUELIST,
                score: 60,
                gib_at: 1.0,
                mass: 1000.0,
                flinch_at: 100_000.0,
                movement: Movement::Rooted,
                ..ANCHOR
            },
            Self::FurnaceTitan => &SpeciesSpec {
                name: "FURNACE TITAN",
                ..BOSS
            },
            Self::DrownedEngine => &SpeciesSpec {
                name: "DROWNED ENGINE",
                health: 2800.0,
                radius: 1.6,
                speed: 1.6,
                ..BOSS
            },
            Self::MotherStitch => &SpeciesSpec {
                name: "MOTHER STITCH",
                health: 2600.0,
                speed: 2.0,
                ..BOSS
            },
            Self::Bellkeeper => &SpeciesSpec {
                name: "THE BELLKEEPER",
                health: 3000.0,
                height: 4.2,
                ..BOSS
            },
        }
    }
}
