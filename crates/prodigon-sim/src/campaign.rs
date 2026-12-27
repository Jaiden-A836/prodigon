//! What lasts between missions: the armory, scrap, unlocks and progress. Pure
//! data with no engine in it, so that it can be saved and tested on its own.

use fastrand::Rng;
use serde::{Deserialize, Deserializer, Serialize, de::IgnoredAny};

use crate::{
    arena::layout,
    contract::Contract,
    director::Mutator,
    enemy::Species,
    mission::{self, Objective},
    region::Region,
    seed::stream,
    weapons::{Arsenal, Frame, Gun, Quality, SLOTS},
};

/// Weapons brought besides the pistol.
pub const CARRIED: usize = SLOTS - 1;

/// Every so many completed missions comes a boss.
pub const BOSS_EVERY: u32 = 5;

/// Missions remembered to keep offers from repeating.
const MEMORY: usize = 8;

/// The order new weapon types are unlocked after the first boss, in pairs.
const LATER: [Frame; 12] = [
    Frame::Spiker,
    Frame::Mortar,
    Frame::Ripsaw,
    Frame::ArcCoil,
    Frame::Harpoon,
    Frame::Ram,
    Frame::Furnace,
    Frame::Lodestone,
    Frame::Limpet,
    Frame::Toll,
    Frame::Choir,
    Frame::Crucible,
];

/// A permanent improvement bought with scrap. Small on purpose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Upgrade {
    Racks,
    Offers,
    Rewards,
    Reforge,
    Plating,
    Grenade,
    Insurance,
    Cartography,
}

impl Upgrade {
    pub const ALL: [Self; 8] = [
        Self::Racks,
        Self::Offers,
        Self::Rewards,
        Self::Reforge,
        Self::Plating,
        Self::Grenade,
        Self::Insurance,
        Self::Cartography,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Racks => "MORE RACKS",
            Self::Offers => "SECOND MAP TABLE",
            Self::Rewards => "DEEP CRATES",
            Self::Reforge => "FINE TOOLS",
            Self::Plating => "THICKER PLATE",
            Self::Grenade => "QUICK BANDOLIER",
            Self::Insurance => "RECOVERY CHAIN",
            Self::Cartography => "SURVEYOR",
        }
    }

    pub fn note(self) -> &'static str {
        match self {
            Self::Racks => "TWELVE MORE WEAPONS ON THE WALL",
            Self::Offers => "A FOURTH MISSION TO CHOOSE FROM",
            Self::Rewards => "FOUR REWARDS INSTEAD OF THREE",
            Self::Reforge => "PICK THE NEW PART FROM THREE",
            Self::Plating => "TEN MORE PLATING",
            Self::Grenade => "GRENADE READY A SECOND SOONER",
            Self::Insurance => "YOUR FIRST CARRIED WEAPON SURVIVES DEATH",
            Self::Cartography => "THE MAP SHOWS SIDE ROOMS",
        }
    }

    pub fn levels(self) -> u32 {
        if self == Self::Racks { 2 } else { 1 }
    }

    pub fn cost(self, owned: u32) -> u32 {
        let base = match self {
            Self::Racks => 80,
            Self::Offers | Self::Plating | Self::Grenade => 120,
            Self::Rewards | Self::Reforge => 160,
            Self::Cartography => 60,
            Self::Insurance => 250,
        };
        base * (owned + 1)
    }
}

/// One mission on the table.
#[derive(Clone, Debug)]
pub struct Offer {
    pub config: mission::Config,
    /// What finishing it pays.
    pub scrap: u32,
    /// The weapon type promised, while the first ones are being handed out.
    pub promised: Option<Frame>,
}

/// What coming back alive brought.
#[derive(Clone, Debug)]
pub struct Debrief {
    pub scrap: u32,
    /// Choose one.
    pub choices: Vec<Gun>,
    /// Weapon types newly available.
    pub unlocked: Vec<Frame>,
}

/// Which part of a gun to replace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Barrel,
    Action,
    Core,
    Twist,
}

/// The save file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub version: u32,
    pub seed: u64,
    pub completed: u32,
    /// Region bosses beaten.
    pub bosses: u32,
    pub deployments: u32,
    #[serde(deserialize_with = "known")]
    pub armory: Vec<Gun>,
    #[serde(deserialize_with = "carried")]
    pub loadout: [Option<Gun>; CARRIED],
    pub scrap: u32,
    #[serde(deserialize_with = "known")]
    pub unlocked: Vec<Frame>,
    #[serde(deserialize_with = "known")]
    pub upgrades: Vec<Upgrade>,
    /// Monsters ever killed, for the range and the trophy hall.
    #[serde(deserialize_with = "known")]
    pub slain: Vec<Species>,
    #[serde(deserialize_with = "known")]
    /// Conditions and rooms met lately, which are offered less.
    pub recent_mutators: Vec<Mutator>,
    pub recent_rooms: Vec<String>,
    pub history: Vec<(Region, Objective)>,
    pub kills: u32,
    pub deaths: u32,
}

impl Default for Profile {
    fn default() -> Self {
        Self::new(1)
    }
}

impl Profile {
    pub fn new(seed: u64) -> Self {
        Self {
            version: 1,
            seed,
            completed: 0,
            bosses: 0,
            deployments: 0,
            armory: Vec::new(),
            loadout: [None; CARRIED],
            scrap: 0,
            unlocked: vec![Frame::Stub],
            upgrades: Vec::new(),
            slain: Vec::new(),
            history: Vec::new(),
            recent_mutators: Vec::new(),
            recent_rooms: Vec::new(),
            kills: 0,
            deaths: 0,
        }
    }

    pub fn owned(&self, upgrade: Upgrade) -> u32 {
        self.upgrades.iter().filter(|&&u| u == upgrade).count() as u32
    }

    pub fn racks(&self) -> usize {
        12 + 12 * self.owned(Upgrade::Racks) as usize
    }

    /// The pistol, which is always there, and what was chosen.
    pub fn arsenal(&self) -> Arsenal {
        let mut guns = [None; SLOTS];
        guns[0] = Some(Gun::plain(Frame::Stub));
        guns[1..].copy_from_slice(&self.loadout);
        Arsenal::new(guns)
    }

    /// The region the next boss stands in.
    pub fn boss_region(&self) -> Region {
        Region::ALL[self.bosses as usize % Region::ALL.len()]
    }

    /// Whether enough missions have been finished for the next boss to show.
    pub fn boss_due(&self) -> bool {
        self.completed + 1 >= BOSS_EVERY * (self.bosses + 1)
    }

    /// The missions on the table: one in every region, another with the second
    /// table, and whatever rules a region once it can be challenged. The same
    /// profile always sees the same ones.
    pub fn offers(&self) -> Vec<Offer> {
        let key = u64::from(self.completed) * 1009 + u64::from(self.deployments);
        let mut rng = stream(self.seed ^ key, "offers");
        // The first weapons are each promised by a mission until all are had.
        let mut wanted: Vec<Frame> = [Frame::Riveter, Frame::Boiler, Frame::Lance]
            .into_iter()
            .filter(|f| !self.unlocked.contains(f))
            .collect();
        rng.shuffle(&mut wanted);
        let mut objectives = Objective::ROUTINE.to_vec();
        rng.shuffle(&mut objectives);
        let mut regions = Region::ALL.to_vec();
        for _ in 0..self.owned(Upgrade::Offers) {
            regions.push(Region::ALL[rng.usize(..Region::ALL.len())]);
        }
        let boss = self.boss_due().then(|| self.boss_region());
        regions.extend(boss);

        let base = 1 + (self.completed / 3).min(3);
        let count = regions.len();
        let mut offers = Vec::new();
        for (index, region) in regions.into_iter().enumerate() {
            let is_boss = boss.is_some() && index == count - 1;
            let objective = if is_boss {
                Objective::Boss
            } else {
                // Not what was last done there.
                let fresh = objectives
                    .iter()
                    .position(|&o| self.history.last() != Some(&(region, o)));
                objectives.remove(fresh.unwrap_or(0))
            };
            // The further regions are the harder ones.
            let further = u32::from(matches!(region, Region::ColdStore | Region::Undercroft));
            let early = u32::from(self.completed == 0);
            let danger = (base + further + u32::from(is_boss)).saturating_sub(early * further);
            let danger = danger.clamp(1, 5);
            let mut config = mission::Config::new(rng.u64(..), objective, danger);
            config.region = region;
            config.stale = self.recent_rooms.clone();
            if self.completed > 0 {
                config.contract = Some(Contract::ALL[rng.usize(..Contract::ALL.len())]);
            } else {
                config.size = layout::Size { main: 7, side: 4 };
            }
            if self.completed > 4 && !is_boss && rng.u32(..5) < danger {
                let mut mutator = Mutator::ALL[rng.usize(..Mutator::ALL.len())];
                if self.recent_mutators.contains(&mutator) && rng.bool() {
                    mutator = Mutator::ALL[rng.usize(..Mutator::ALL.len())];
                }
                config.mutator = Some(mutator);
            }
            offers.push(Offer {
                scrap: 30 + 15 * danger + if is_boss { 80 } else { 0 },
                promised: (!wanted.is_empty()).then(|| wanted[index % wanted.len()]),
                config,
            });
        }
        offers
    }

    /// Sets out. The loadout stays on record until the outcome is known, so
    /// that quitting half way loses nothing that was brought.
    pub fn launch(&mut self) {
        self.deployments += 1;
    }

    /// Everything carried is gone, bar what was insured.
    pub fn died(&mut self) {
        self.deaths += 1;
        let insured = (self.owned(Upgrade::Insurance) > 0)
            .then_some(self.loadout[0])
            .flatten();
        self.loadout = [None; CARRIED];
        if let Some(gun) = insured {
            self.loadout[0] = Some(gun);
        }
    }

    /// Back alive with what was carried at the end.
    pub fn extracted(&mut self, offer: &Offer, carried: [Option<Gun>; SLOTS]) -> Debrief {
        for (slot, gun) in carried.iter().skip(1).enumerate() {
            self.loadout[slot] = *gun;
        }
        self.scrap += offer.scrap;
        self.history
            .push((offer.config.region, offer.config.objective));
        let excess = self.history.len().saturating_sub(MEMORY);
        self.history.drain(..excess);
        self.completed += 1;
        let config = &offer.config;
        self.bosses += u32::from(config.objective == Objective::Boss);
        self.recent_mutators.extend(config.mutator);
        let old = self.recent_mutators.len().saturating_sub(3);
        self.recent_mutators.drain(..old);
        let level = layout::generate(config.seed, config.size, config.region, &config.stale);
        self.recent_rooms = level.rooms.iter().map(|r| r.name.to_string()).collect();

        let mut unlocked: Vec<Frame> = offer.promised.into_iter().collect();
        if self.completed >= BOSS_EVERY && (self.completed - BOSS_EVERY).is_multiple_of(2) {
            unlocked.extend(LATER.iter().filter(|f| !self.unlocked.contains(f)).take(2));
        }
        unlocked.retain(|f| !self.unlocked.contains(f));
        self.unlocked.extend(&unlocked);

        let choices = self.rewards(offer, &unlocked);
        Debrief {
            scrap: offer.scrap,
            choices,
            unlocked,
        }
    }

    fn rewards(&self, offer: &Offer, fresh: &[Frame]) -> Vec<Gun> {
        if let Some(frame) = offer.promised {
            return vec![Gun::plain(frame)];
        }
        let mut rng = stream(offer.config.seed, "loot");
        let count = 3 + self.owned(Upgrade::Rewards) as usize;
        let boss = offer.config.objective == Objective::Boss;
        (0..count)
            .map(|i| {
                // What was just unlocked is shown off first.
                let frame = fresh
                    .get(i)
                    .copied()
                    .unwrap_or_else(|| self.random_frame(&mut rng));
                let quality = quality(&mut rng, offer.config.danger + u32::from(boss) * 2);
                Gun::roll(&mut rng, frame, quality, self.mark())
            })
            .collect()
    }

    /// An unlocked type other than the pistol, which everyone already has.
    pub fn random_frame(&self, rng: &mut Rng) -> Frame {
        let pool: Vec<Frame> = self
            .unlocked
            .iter()
            .copied()
            .filter(|&f| f != Frame::Stub)
            .collect();
        match pool.is_empty() {
            true => Frame::Riveter,
            false => pool[rng.usize(..pool.len())],
        }
    }

    pub fn mark(&self) -> u8 {
        (1 + self.completed / 8).min(5) as u8
    }

    /// Puts a weapon on the wall, or breaks it up if there is no room.
    pub fn stash(&mut self, gun: Gun) -> bool {
        if self.armory.len() < self.racks() {
            self.armory.push(gun);
            true
        } else {
            self.scrap += gun.scrap();
            false
        }
    }

    /// Takes a weapon off the wall into a slot, hanging up what was there.
    pub fn equip(&mut self, rack: usize, slot: usize) {
        if rack >= self.armory.len() || slot >= CARRIED {
            return;
        }
        let gun = self.armory.remove(rack);
        if let Some(old) = self.loadout[slot].replace(gun) {
            self.armory.insert(rack, old);
        }
    }

    pub fn unequip(&mut self, slot: usize) {
        if slot < CARRIED
            && self.armory.len() < self.racks()
            && let Some(gun) = self.loadout[slot].take()
        {
            self.armory.push(gun);
        }
    }

    /// Breaks a weapon on the wall into scrap.
    pub fn break_up(&mut self, rack: usize) {
        if rack < self.armory.len() {
            let gun = self.armory.remove(rack);
            self.scrap += gun.scrap();
        }
    }

    pub const PRICE: u32 = 25;

    /// A plain weapon of an unlocked type, so that a death never strands anyone.
    pub fn buy(&mut self, frame: Frame) -> bool {
        let can = frame != Frame::Stub
            && self.unlocked.contains(&frame)
            && self.scrap >= Self::PRICE
            && self.armory.len() < self.racks();
        if can {
            self.scrap -= Self::PRICE;
            let mut gun = Gun::plain(frame);
            gun.mark = self.mark();
            self.armory.push(gun);
        }
        can
    }

    pub fn reforge_price(gun: &Gun) -> u32 {
        15 + 10 * gun.quality as u32
    }

    /// Replaces one part of a weapon on the wall with another of the same kind.
    /// Returns the choices; [`Profile::fit`] applies the one picked.
    pub fn reforge(&self, rack: usize, part: Part) -> Vec<Gun> {
        let Some(&gun) = self.armory.get(rack) else {
            return Vec::new();
        };
        if gun.named.is_some() {
            return Vec::new();
        }
        let key = u64::from(self.scrap) * 31 + u64::from(self.deployments) * 7 + rack as u64;
        let mut rng = stream(self.seed ^ key ^ ((part as u64) << 48), "reforge");
        let count = if self.owned(Upgrade::Reforge) > 0 {
            3
        } else {
            1
        };
        let mut choices: Vec<Gun> = Vec::new();
        for _ in 0..200 {
            if choices.len() == count {
                break;
            }
            let rolled = Gun::roll(&mut rng, gun.frame, Quality::Cursed, gun.mark);
            let mut next = gun;
            match part {
                Part::Barrel => next.barrel = rolled.barrel,
                Part::Action => next.action = rolled.action,
                Part::Core => next.core = rolled.core,
                Part::Twist => next.twist = rolled.twist,
            }
            let parts = [
                next.barrel.is_some(),
                next.action.is_some(),
                next.core.is_some(),
            ]
            .iter()
            .filter(|&&p| p)
            .count();
            next.quality = match (parts, next.twist) {
                (_, Some(_)) => Quality::Cursed,
                (0, None) => Quality::Plain,
                (1 | 2, None) => Quality::Worked,
                _ => Quality::Forged,
            };
            if next != gun && !choices.contains(&next) {
                choices.push(next);
            }
        }
        choices
    }

    pub fn fit(&mut self, rack: usize, gun: Gun) {
        let Some(old) = self.armory.get(rack) else {
            return;
        };
        let price = Self::reforge_price(old);
        if self.scrap >= price {
            self.scrap -= price;
            self.armory[rack] = gun;
        }
    }

    pub fn upgrade(&mut self, upgrade: Upgrade) -> bool {
        let owned = self.owned(upgrade);
        let cost = upgrade.cost(owned);
        let can = owned < upgrade.levels() && self.scrap >= cost;
        if can {
            self.scrap -= cost;
            self.upgrades.push(upgrade);
        }
        can
    }

    pub fn slew(&mut self, species: Species) {
        self.kills += 1;
        if !self.slain.contains(&species) {
            self.slain.push(species);
        }
    }
}

/// Better work turns up the more dangerous the place.
fn quality(rng: &mut Rng, danger: u32) -> Quality {
    match rng.u32(..100) + danger * 8 {
        0..45 => Quality::Worked,
        45..85 => Quality::Forged,
        85..126 => Quality::Cursed,
        _ => Quality::Named,
    }
}

/// An entry that may be from a newer or damaged save.
#[derive(Deserialize)]
#[serde(untagged)]
enum Maybe<T> {
    Known(T),
    Unknown(IgnoredAny),
}

impl<T> Maybe<T> {
    fn known(self) -> Option<T> {
        match self {
            Self::Known(value) => Some(value),
            Self::Unknown(_) => None,
        }
    }
}

/// Reads a list, dropping whatever is not understood.
fn known<'de, D: Deserializer<'de>, T: Deserialize<'de>>(input: D) -> Result<Vec<T>, D::Error> {
    let all = Vec::<Maybe<T>>::deserialize(input)?;
    Ok(all.into_iter().filter_map(Maybe::known).collect())
}

fn carried<'de, D: Deserializer<'de>>(input: D) -> Result<[Option<Gun>; CARRIED], D::Error> {
    let all = Vec::<Maybe<Option<Gun>>>::deserialize(input)?;
    let mut slots = [None; CARRIED];
    for (slot, gun) in slots.iter_mut().zip(all) {
        *slot = gun.known().flatten();
    }
    Ok(slots)
}

#[cfg(test)]
mod tests;
