//! What makes one copy of a weapon differ from another: rarity, the six stats,
//! sights, stocks and the loose parts kept in the Bastion.

use serde::{Deserialize, Serialize};

use super::gun::{
    Action, Barrel, Core, Delivery, Frame, Twist, fits_action, fits_barrel, fits_core, fits_twist,
};

/// How good an item is. The saved names of the older five grades still load.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Rarity {
    Trash,
    #[default]
    #[serde(alias = "Plain")]
    Common,
    #[serde(alias = "Worked")]
    Uncommon,
    #[serde(alias = "Forged")]
    Rare,
    #[serde(alias = "Cursed")]
    Epic,
    #[serde(alias = "Named")]
    Legendary,
    Mythical,
}

impl Rarity {
    pub const ALL: [Self; 7] = [
        Self::Trash,
        Self::Common,
        Self::Uncommon,
        Self::Rare,
        Self::Epic,
        Self::Legendary,
        Self::Mythical,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Trash => "TRASH",
            Self::Common => "COMMON",
            Self::Uncommon => "UNCOMMON",
            Self::Rare => "RARE",
            Self::Epic => "EPIC",
            Self::Legendary => "LEGENDARY",
            Self::Mythical => "MYTHICAL",
        }
    }

    /// Parts a weapon of this grade can carry at once.
    pub fn capacity(self) -> usize {
        match self {
            Self::Trash => 1,
            Self::Common => 2,
            Self::Uncommon => 3,
            Self::Rare => 4,
            Self::Epic => 5,
            Self::Legendary | Self::Mythical => 6,
        }
    }

    /// Damage multiplier. Small on purpose: grade mostly buys options.
    pub fn power(self) -> f32 {
        match self {
            Self::Trash => 0.9,
            Self::Common => 1.0,
            Self::Uncommon => 1.04,
            Self::Rare => 1.08,
            Self::Epic => 1.12,
            Self::Legendary => 1.16,
            Self::Mythical => 1.2,
        }
    }
}

/// One of the six measures of a weapon. Higher is always better.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stat {
    Damage,
    Rate,
    Range,
    Accuracy,
    Stability,
    Handling,
}

impl Stat {
    pub const ALL: [Self; 6] = [
        Self::Damage,
        Self::Rate,
        Self::Range,
        Self::Accuracy,
        Self::Stability,
        Self::Handling,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Damage => "DAMAGE",
            Self::Rate => "FIRE RATE",
            Self::Range => "RANGE",
            Self::Accuracy => "ACCURACY",
            Self::Stability => "STABILITY",
            Self::Handling => "HANDLING",
        }
    }

    /// How far one copy may differ from another of its kind, either way.
    pub fn band(self) -> f32 {
        match self {
            Self::Damage => 0.02,
            Self::Rate => 0.05,
            Self::Range => 0.08,
            Self::Accuracy | Self::Stability | Self::Handling => 0.15,
        }
    }
}

macro_rules! fittings {
    ($(#[$doc:meta])* $kind:ident { $($id:ident: $name:literal, $note:literal;)* }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum $kind {
            $($id,)*
        }

        impl $kind {
            pub const ALL: &'static [Self] = &[$(Self::$id,)*];

            pub fn name(self) -> &'static str {
                match self { $(Self::$id => $name,)* }
            }

            pub fn note(self) -> &'static str {
                match self { $(Self::$id => $note,)* }
            }
        }
    };
}

fittings! {
    /// What the weapon is aimed with. None means bare iron sights.
    Sight {
        Ring: "RING SIGHT", "TIGHTER SHOTS";
        Scope: "SCOPE", "REACHES AND GROUPS, SLOW TO BRING UP";
        Lens: "WEAK-POINT LENS", "HEAD HITS DO MORE";
        Heat: "HEAT LENS", "BURNING TARGETS TAKE MORE";
    }
}

fittings! {
    /// What it is braced against.
    Stock {
        Padded: "PADDED STOCK", "FAR LESS KICK";
        Braced: "BRACED STOCK", "STEADY AND TRUE, SLOW TO SWAP";
        Folding: "FOLDING STOCK", "SWAPS FAST, KICKS MORE";
        Light: "LIGHT STOCK", "QUICKER ALL ROUND, LOOSER SHOTS";
    }
}

impl Sight {
    /// Multiplier this gives a stat.
    pub fn factor(self, stat: Stat) -> f32 {
        match (self, stat) {
            (Self::Ring, Stat::Accuracy) => 1.3,
            (Self::Scope, Stat::Range) => 1.3,
            (Self::Scope, Stat::Accuracy) => 1.6,
            (Self::Scope, Stat::Handling) => 0.75,
            _ => 1.0,
        }
    }
}

impl Stock {
    /// Multiplier this gives a stat.
    pub fn factor(self, stat: Stat) -> f32 {
        match (self, stat) {
            (Self::Padded, Stat::Stability) => 1.6,
            (Self::Braced, Stat::Accuracy) => 1.25,
            (Self::Braced, Stat::Stability) => 1.3,
            (Self::Braced, Stat::Handling) => 0.75,
            (Self::Folding, Stat::Handling) => 1.6,
            (Self::Folding, Stat::Stability) => 0.8,
            (Self::Light, Stat::Handling) => 1.3,
            (Self::Light, Stat::Rate) => 1.05,
            (Self::Light, Stat::Accuracy) => 0.85,
            _ => 1.0,
        }
    }
}

/// Where on a weapon a part goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Slot {
    #[default]
    Barrel,
    Sight,
    Stock,
    Action,
    Core,
    Twist,
}

impl Slot {
    pub const ALL: [Self; 6] = [
        Self::Barrel,
        Self::Sight,
        Self::Stock,
        Self::Action,
        Self::Core,
        Self::Twist,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Barrel => "BARREL",
            Self::Sight => "SIGHT",
            Self::Stock => "STOCK",
            Self::Action => "ACTION",
            Self::Core => "CORE",
            Self::Twist => "TWIST",
        }
    }
}

/// A part on its own, on the shelf or in a gun.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Piece {
    Barrel(Barrel),
    Sight(Sight),
    Stock(Stock),
    Action(Action),
    Core(Core),
    Twist(Twist),
}

impl Piece {
    pub fn slot(self) -> Slot {
        match self {
            Self::Barrel(_) => Slot::Barrel,
            Self::Sight(_) => Slot::Sight,
            Self::Stock(_) => Slot::Stock,
            Self::Action(_) => Slot::Action,
            Self::Core(_) => Slot::Core,
            Self::Twist(_) => Slot::Twist,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Barrel(p) => p.name(),
            Self::Sight(p) => p.name(),
            Self::Stock(p) => p.name(),
            Self::Action(p) => p.name(),
            Self::Core(p) => p.name(),
            Self::Twist(p) => p.name(),
        }
    }

    pub fn note(self) -> &'static str {
        match self {
            Self::Barrel(p) => p.note(),
            Self::Sight(p) => p.note(),
            Self::Stock(p) => p.note(),
            Self::Action(p) => p.note(),
            Self::Core(p) => p.note(),
            Self::Twist(p) => p.note(),
        }
    }

    /// Whether a weapon type can take it.
    pub fn fits(self, frame: Frame) -> bool {
        match self {
            Self::Barrel(p) => fits_barrel(frame, p),
            Self::Sight(p) => fits_sight(frame, p),
            Self::Stock(_) => true,
            Self::Action(p) => fits_action(frame, p),
            Self::Core(p) => fits_core(frame, p),
            Self::Twist(p) => fits_twist(frame, p),
        }
    }

    /// Iron asked for it at the armorer.
    pub fn price(self) -> u32 {
        match self.slot() {
            Slot::Barrel | Slot::Sight | Slot::Stock => 60,
            Slot::Action | Slot::Core => 90,
            Slot::Twist => 220,
        }
    }

    /// Iron got back for breaking it up: a quarter of the price.
    pub fn worth(self) -> u32 {
        self.price() / 4
    }

    /// Every part there is. A plain core is the lack of one, so it is left out.
    pub fn all() -> Vec<Self> {
        let mut all: Vec<Self> = Barrel::ALL.iter().map(|&p| Self::Barrel(p)).collect();
        all.extend(Sight::ALL.iter().map(|&p| Self::Sight(p)));
        all.extend(Stock::ALL.iter().map(|&p| Self::Stock(p)));
        all.extend(Action::ALL.iter().map(|&p| Self::Action(p)));
        all.extend(Core::ALL[1..].iter().map(|&p| Self::Core(p)));
        all.extend(Twist::ALL.iter().map(|&p| Self::Twist(p)));
        all
    }

    /// A random part, with rule changes rarer than the rest.
    pub fn roll(rng: &mut fastrand::Rng) -> Self {
        let slot = match rng.u32(..100) {
            0..18 => Slot::Barrel,
            18..36 => Slot::Sight,
            36..54 => Slot::Stock,
            54..72 => Slot::Action,
            72..90 => Slot::Core,
            _ => Slot::Twist,
        };
        let pool: Vec<Self> = Self::all()
            .into_iter()
            .filter(|p| p.slot() == slot)
            .collect();
        pool[rng.usize(..pool.len())]
    }
}

/// Whether a weapon type can take a sight.
pub fn fits_sight(frame: Frame, sight: Sight) -> bool {
    let delivery = frame.spec().delivery;
    match sight {
        Sight::Ring | Sight::Scope => delivery != Delivery::Cone,
        Sight::Lens => matches!(delivery, Delivery::Ray | Delivery::Shot),
        Sight::Heat => true,
    }
}
