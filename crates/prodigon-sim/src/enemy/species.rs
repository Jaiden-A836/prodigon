//! Every kind of monster as one table of numbers. Behaviour that needs code of
//! its own is keyed off [`Attack`] and [`Movement`].

use super::{Attack, Aura, Rider};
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
    Ramhound,
    Leechling,
    Carver,
    Kilnback,
    Smelter,
    Drowner,
    Frostjaw,
    Slab,
    Mimic,
    Wraith,
    Cinderwasp,
    Gasbag,
    Hookwing,
    VultureEngine,
    Censer,
    Gravecaller,
    ValvePriest,
    Mender,
    Shellbearer,
    Drummer,
    Lamplighter,
    Skullcap,
    Spinegraft,
    Swellworm,
    Splitlouse,
    Puppeteer,
    Stormkite,
    Hivemind,
    SlagSerpent,
    Twins,
    Keystone,
    Chorister,
    Ashwalker,
    Surgeon,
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
    /// Its attack from afar, and the one once that is in reach. The first
    /// seventeen kinds choose by rules of their own.
    pub moves: [Attack; 2],
    /// What it does for the others.
    pub aura: Aura,
    /// What it turns into on a host, if it is a parasite.
    pub rides: Option<Rider>,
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
    gib_at: 14.0,
    mass: 1.0,
    flinch_at: 8.0,
    flinch: 0.18,
    movement: Movement::Walk,
    needs_sight: false,
    cost: 1,
    moves: [Attack::Bite, Attack::Bite],
    aura: Aura::None,
    rides: None,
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
    gib_at: 80.0,
    mass: 7.0,
    flinch_at: 140.0,
    flinch: 0.3,
    cost: 10,
    ..BASE
};

const SUPPORT: SpeciesSpec = SpeciesSpec {
    role: Role::Support,
    health: 100.0,
    height: 1.9,
    speed: 4.0,
    detect: 30.0,
    cooldown: 2.0,
    needs_sight: false,
    cost: 5,
    ..DUELIST
};

const PARASITE: SpeciesSpec = SpeciesSpec {
    health: 14.0,
    radius: 0.25,
    height: 0.45,
    speed: 6.5,
    cooldown: 0.6,
    heal: 2.0,
    gib_at: 6.0,
    mass: 0.4,
    flinch_at: 4.0,
    cost: 2,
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
    gib_at: 100_000.0,
    mass: 30.0,
    flinch_at: 100_000.0,
    cost: 40,
    ..ANCHOR
};

impl Species {
    pub const ALL: [Self; 51] = [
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
        Self::Ramhound,
        Self::Leechling,
        Self::Carver,
        Self::Kilnback,
        Self::Smelter,
        Self::Drowner,
        Self::Frostjaw,
        Self::Slab,
        Self::Mimic,
        Self::Wraith,
        Self::Cinderwasp,
        Self::Gasbag,
        Self::Hookwing,
        Self::VultureEngine,
        Self::Censer,
        Self::Gravecaller,
        Self::ValvePriest,
        Self::Mender,
        Self::Shellbearer,
        Self::Drummer,
        Self::Lamplighter,
        Self::Skullcap,
        Self::Spinegraft,
        Self::Swellworm,
        Self::Splitlouse,
        Self::Puppeteer,
        Self::Stormkite,
        Self::Hivemind,
        Self::SlagSerpent,
        Self::Twins,
        Self::Keystone,
        Self::Chorister,
        Self::Ashwalker,
        Self::Surgeon,
    ];

    pub fn role(self) -> Role {
        self.spec().role
    }

    pub fn is_boss(self) -> bool {
        matches!(
            self,
            Self::FurnaceTitan
                | Self::DrownedEngine
                | Self::MotherStitch
                | Self::Bellkeeper
                | Self::Stormkite
                | Self::Hivemind
                | Self::SlagSerpent
                | Self::Twins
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
            Self::Ramhound => &SpeciesSpec {
                name: "RAMHOUND",
                health: 60.0,
                radius: 0.55,
                height: 1.0,
                speed: 6.0,
                cooldown: 1.4,
                mass: 2.0,
                cost: 2,
                moves: [Attack::Charge, Attack::Bite],
                ..BASE
            },
            Self::Leechling => &SpeciesSpec {
                name: "LEECHLING",
                health: 16.0,
                radius: 0.3,
                height: 0.55,
                speed: 7.6,
                gib_at: 8.0,
                mass: 0.6,
                moves: [Attack::Bite, Attack::Bite],
                ..BASE
            },
            Self::Carver => &SpeciesSpec {
                name: "CARVER",
                health: 55.0,
                height: 1.7,
                speed: 7.0,
                cooldown: 0.9,
                flinch_at: 14.0,
                cost: 2,
                moves: [Attack::Lunge, Attack::Lunge],
                ..BASE
            },
            Self::Kilnback => &SpeciesSpec {
                name: "KILNBACK",
                health: 300.0,
                height: 2.4,
                speed: 1.5,
                moves: [Attack::Barrage, Attack::Slam],
                ..ANCHOR
            },
            Self::Smelter => &SpeciesSpec {
                name: "SMELTER",
                health: 170.0,
                speed: 4.2,
                cooldown: 1.8,
                moves: [Attack::Barrage, Attack::Slam],
                ..DUELIST
            },
            Self::Drowner => &SpeciesSpec {
                name: "DROWNER",
                health: 130.0,
                speed: 4.6,
                moves: [Attack::Hook, Attack::Slam],
                ..DUELIST
            },
            Self::Frostjaw => &SpeciesSpec {
                name: "FROSTJAW",
                health: 180.0,
                radius: 0.6,
                speed: 4.4,
                moves: [Attack::Glob, Attack::Lunge],
                ..DUELIST
            },
            Self::Slab => &SpeciesSpec {
                name: "SLAB",
                health: 520.0,
                radius: 1.1,
                speed: 1.2,
                mass: 14.0,
                flinch_at: 220.0,
                cost: 13,
                moves: [Attack::Charge, Attack::Slam],
                ..ANCHOR
            },
            Self::Mimic => &SpeciesSpec {
                name: "MIMIC",
                health: 110.0,
                radius: 0.6,
                height: 1.0,
                speed: 6.4,
                detect: 6.0,
                cooldown: 0.8,
                cost: 3,
                moves: [Attack::Lunge, Attack::Bite],
                ..BASE
            },
            Self::Wraith => &SpeciesSpec {
                name: "WRAITH",
                health: 85.0,
                height: 1.8,
                speed: 5.6,
                movement: Movement::Hover,
                cost: 6,
                moves: [Attack::Bolt, Attack::Lunge],
                ..DUELIST
            },
            Self::Cinderwasp => &SpeciesSpec {
                name: "CINDERWASP",
                health: 14.0,
                radius: 0.3,
                height: 0.5,
                speed: 6.0,
                cooldown: 1.4,
                gib_at: 6.0,
                mass: 0.5,
                movement: Movement::Hover,
                needs_sight: true,
                moves: [Attack::Spit, Attack::Spit],
                ..BASE
            },
            Self::Gasbag => &SpeciesSpec {
                name: "GASBAG",
                health: 60.0,
                radius: 0.75,
                height: 1.4,
                speed: 2.2,
                movement: Movement::Hover,
                cost: 3,
                gib_at: 1.0,
                moves: [Attack::Burst, Attack::Burst],
                ..BASE
            },
            Self::Hookwing => &SpeciesSpec {
                name: "HOOKWING",
                health: 45.0,
                height: 0.9,
                speed: 6.5,
                cooldown: 1.6,
                movement: Movement::Hover,
                needs_sight: true,
                cost: 3,
                moves: [Attack::Lunge, Attack::Lunge],
                ..BASE
            },
            Self::VultureEngine => &SpeciesSpec {
                name: "VULTURE ENGINE",
                health: 280.0,
                radius: 1.0,
                height: 1.8,
                speed: 2.4,
                detect: 34.0,
                movement: Movement::Hover,
                moves: [Attack::Barrage, Attack::Volley],
                ..ANCHOR
            },
            Self::Censer => &SpeciesSpec {
                name: "CENSER",
                health: 90.0,
                aura: Aura::Smoke,
                moves: [Attack::Slam, Attack::Slam],
                ..SUPPORT
            },
            Self::Gravecaller => &SpeciesSpec {
                name: "GRAVECALLER",
                health: 90.0,
                moves: [Attack::Raise, Attack::Slam],
                ..SUPPORT
            },
            Self::ValvePriest => &SpeciesSpec {
                name: "VALVE PRIEST",
                health: 100.0,
                aura: Aura::Mend,
                moves: [Attack::Slam, Attack::Slam],
                ..SUPPORT
            },
            Self::Mender => &SpeciesSpec {
                name: "MENDER",
                health: 80.0,
                aura: Aura::Heal,
                moves: [Attack::Slam, Attack::Slam],
                ..SUPPORT
            },
            Self::Shellbearer => &SpeciesSpec {
                name: "SHELLBEARER",
                health: 160.0,
                radius: 0.6,
                speed: 3.2,
                mass: 3.0,
                aura: Aura::Shield,
                moves: [Attack::Slam, Attack::Slam],
                ..SUPPORT
            },
            Self::Drummer => &SpeciesSpec {
                name: "DRUMMER",
                health: 90.0,
                aura: Aura::Drum,
                moves: [Attack::Slam, Attack::Slam],
                ..SUPPORT
            },
            Self::Lamplighter => &SpeciesSpec {
                name: "LAMPLIGHTER",
                health: 50.0,
                speed: 6.0,
                aura: Aura::Wake,
                cost: 3,
                moves: [Attack::Slam, Attack::Slam],
                ..SUPPORT
            },
            Self::Skullcap => &SpeciesSpec {
                name: "SKULLCAP",
                rides: Some(Rider::Skullcap),
                moves: [Attack::Bite, Attack::Bite],
                ..PARASITE
            },
            Self::Spinegraft => &SpeciesSpec {
                name: "SPINEGRAFT",
                height: 0.6,
                rides: Some(Rider::Spinegraft),
                moves: [Attack::Bite, Attack::Bite],
                ..PARASITE
            },
            Self::Swellworm => &SpeciesSpec {
                name: "SWELLWORM",
                health: 20.0,
                rides: Some(Rider::Swellworm),
                moves: [Attack::Bite, Attack::Bite],
                ..PARASITE
            },
            Self::Splitlouse => &SpeciesSpec {
                name: "SPLITLOUSE",
                speed: 8.0,
                rides: Some(Rider::Splitlouse),
                moves: [Attack::Bite, Attack::Bite],
                ..PARASITE
            },
            Self::Stormkite => &SpeciesSpec {
                name: "STORMKITE",
                health: 2000.0,
                radius: 1.3,
                height: 2.4,
                speed: 4.0,
                movement: Movement::Hover,
                ..BOSS
            },
            Self::Hivemind => &SpeciesSpec {
                name: "THE HIVEMIND",
                health: 2300.0,
                radius: 1.5,
                height: 2.6,
                speed: 2.0,
                ..BOSS
            },
            Self::SlagSerpent => &SpeciesSpec {
                name: "SLAG SERPENT",
                health: 2600.0,
                radius: 1.6,
                height: 1.8,
                speed: 4.2,
                ..BOSS
            },
            Self::Twins => &SpeciesSpec {
                name: "THE TWINS",
                health: 1400.0,
                radius: 0.9,
                height: 2.6,
                speed: 3.6,
                ..BOSS
            },
            Self::Keystone => &SpeciesSpec {
                name: "KEYSTONE",
                health: 120.0,
                radius: 0.5,
                height: 0.9,
                speed: 0.0,
                detect: 0.0,
                heal: 0.0,
                gib_at: 1.0,
                mass: 30.0,
                flinch_at: 100_000.0,
                movement: Movement::Rooted,
                ..BASE
            },
            Self::Chorister => &SpeciesSpec {
                name: "CHORISTER",
                health: 70.0,
                height: 1.9,
                speed: 4.2,
                cooldown: 1.8,
                flinch_at: 16.0,
                cost: 3,
                moves: [Attack::Volley, Attack::Bite],
                ..BASE
            },
            Self::Ashwalker => &SpeciesSpec {
                name: "ASHWALKER",
                health: 160.0,
                radius: 0.7,
                height: 2.3,
                speed: 3.6,
                cooldown: 1.6,
                flinch_at: 40.0,
                mass: 4.0,
                cost: 4,
                moves: [Attack::Charge, Attack::Slam],
                ..BASE
            },
            Self::Surgeon => &SpeciesSpec {
                name: "SURGEON",
                health: 90.0,
                height: 1.9,
                speed: 5.4,
                cooldown: 1.4,
                flinch_at: 20.0,
                cost: 3,
                moves: [Attack::Hook, Attack::Lunge],
                ..BASE
            },
            Self::Puppeteer => &SpeciesSpec {
                name: "PUPPETEER",
                health: 110.0,
                aura: Aura::Link,
                cost: 5,
                moves: [Attack::Slam, Attack::Slam],
                ..SUPPORT
            },
        }
    }
}
