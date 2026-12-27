//! Traits that make one monster of a kind stand out. An enemy has at most two.

use fastrand::Rng;

/// One elite trait, held as a bit so that enemies stay plain data.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Trait {
    /// Takes less from anything but blasts.
    Plated,
    Swift,
    /// Explodes on death.
    Volatile,
    /// Breaks into skitters on death.
    Splitting,
    /// Leaves burning slag where it falls.
    SlagBlooded,
    /// Cannot be hurt until a bash or a blast breaks it.
    Warded,
    /// Drives the fodder around it on.
    PackLeader,
    /// Heals when it wounds the player.
    Leech,
}

impl Trait {
    pub const ALL: [Self; 8] = [
        Self::Plated,
        Self::Swift,
        Self::Volatile,
        Self::Splitting,
        Self::SlagBlooded,
        Self::Warded,
        Self::PackLeader,
        Self::Leech,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Plated => "PLATED",
            Self::Swift => "SWIFT",
            Self::Volatile => "VOLATILE",
            Self::Splitting => "SPLITTING",
            Self::SlagBlooded => "SLAG-BLOODED",
            Self::Warded => "WARDED",
            Self::PackLeader => "PACK LEADER",
            Self::Leech => "LEECH",
        }
    }
}

/// A set of traits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Traits(u8);

impl Traits {
    pub fn has(self, t: Trait) -> bool {
        self.0 & (1 << t as u8) != 0
    }

    pub fn with(self, t: Trait) -> Self {
        Self(self.0 | (1 << t as u8))
    }

    pub fn without(self, t: Trait) -> Self {
        Self(self.0 & !(1 << t as u8))
    }

    pub fn is_elite(self) -> bool {
        self.0 != 0
    }

    pub fn iter(self) -> impl Iterator<Item = Trait> {
        Trait::ALL.into_iter().filter(move |&t| self.has(t))
    }

    /// `count` different traits.
    pub fn roll(rng: &mut Rng, count: usize) -> Self {
        let mut pool = Trait::ALL.to_vec();
        let mut traits = Self::default();
        for _ in 0..count.min(2) {
            traits = traits.with(pool.swap_remove(rng.usize(..pool.len())));
        }
        traits
    }
}
