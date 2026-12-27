//! The war: fronts of generated regions, the tree of areas in each, and the
//! mutators that pile up as the war goes on. All of it follows from the save's
//! seed, so only what has been done needs keeping.

use serde::{Deserialize, Serialize};

use crate::{enemy::Strain, region::Region, seed::stream};

/// Regions on a front.
pub const REGIONS: usize = 3;
/// Rulers to break before the war moves on.
pub const TO_ADVANCE: u32 = 2;
/// Mutators in force at once; a new one past this replaces one of them.
pub const ACTIVE: usize = 6;
/// Places for areas in one region, for the bits that record them.
const SPAN: usize = 8;

/// The state a region is in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Condition {
    #[default]
    Quiet,
    Ashfall,
    Flooded,
    Frozen,
    Blackout,
    Burning,
    Overrun,
    Gas,
    Fog,
}

impl Condition {
    const ROLLED: [Self; 8] = [
        Self::Ashfall,
        Self::Flooded,
        Self::Frozen,
        Self::Blackout,
        Self::Burning,
        Self::Overrun,
        Self::Gas,
        Self::Fog,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Quiet => "QUIET",
            Self::Ashfall => "ASHFALL",
            Self::Flooded => "FLOODED",
            Self::Frozen => "FROZEN",
            Self::Blackout => "BLACKOUT",
            Self::Burning => "BURNING",
            Self::Overrun => "OVERRUN",
            Self::Gas => "GAS",
            Self::Fog => "FOG",
        }
    }

    /// The strain its monsters mostly arrive as, over the place's own.
    pub fn strain(self) -> Option<Strain> {
        match self {
            Self::Ashfall | Self::Burning => Some(Strain::Scorched),
            Self::Flooded => Some(Strain::Drowned),
            Self::Frozen => Some(Strain::Rimed),
            Self::Gas => Some(Strain::Rotten),
            _ => None,
        }
    }

    pub fn apply(self, rules: &mut Rules) {
        match self {
            Self::Blackout => rules.asleep += 25,
            Self::Overrun => {
                rules.horde += 25;
                rules.iron += 25;
            }
            Self::Burning => rules.strains += 15,
            _ => {}
        }
    }
}

/// Everything the war can bend about a mission. Percentages are changes from
/// normal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rules {
    /// Damage the player takes.
    pub harm: i32,
    /// Monster health, speed and numbers.
    pub health: i32,
    pub pace: i32,
    pub horde: i32,
    /// Added chance of a strain.
    pub strains: i32,
    /// Added chance a monster starts asleep.
    pub asleep: i32,
    /// Black Iron paid, extra parts brought home and extra rewards offered.
    pub iron: i32,
    pub parts: i32,
    pub picks: i32,
    /// Healing from kills, damage from guns and from the melee weapon.
    pub mend: i32,
    pub might: i32,
    pub brawn: i32,
    /// Weight on the player.
    pub gravity: i32,
    /// Added chance of an elite, parasites let loose and feuds between them.
    pub elites: i32,
    pub plague: i32,
    pub strife: i32,
    /// Better weapons offered, and no second chance.
    pub luck: i32,
    pub doomed: bool,
    /// The wait between grenades.
    pub nade: i32,
    /// How long a kill's rush lasts.
    pub rush: i32,
}

impl Rules {
    /// A percentage change as a factor, never past halving or doubling.
    pub fn factor(change: i32) -> f32 {
        (1.0 + change as f32 / 100.0).clamp(0.5, 2.0)
    }

    /// Monster health is never more than half again.
    pub fn health_factor(&self) -> f32 {
        Self::factor(self.health).min(1.5)
    }
}

macro_rules! globals {
    ($($id:ident: $name:literal, $bane:literal, $boon:literal,
       { $($field:ident: $change:literal),* };)*) => {
        /// A rule of the whole war: something worse and something better.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum Global {
            $($id,)*
        }

        impl Global {
            pub const ALL: &'static [Self] = &[$(Self::$id,)*];

            /// What the war map calls it.
            pub fn name(self) -> &'static str {
                match self { $(Self::$id => $name,)* }
            }

            /// What it makes worse.
            pub fn bane(self) -> &'static str {
                match self { $(Self::$id => $bane,)* }
            }

            /// What it gives in return.
            pub fn boon(self) -> &'static str {
                match self { $(Self::$id => $boon,)* }
            }

            /// Adds its bane and boon to the mission rules.
            pub fn apply(self, rules: &mut Rules) {
                match self { $(Self::$id => { $(rules.$field += $change;)* })* }
            }
        }
    };
}

globals! {
    Feral: "FERAL", "THEY ARE QUICKER", "KILLS MEND MORE", { pace: 12, mend: 30 };
    ThinAir: "THIN AIR", "THEY HIT HARDER", "EVERYTHING FALLS SLOWER", { harm: 10, gravity: -25 };
    LongNight: "LONG NIGHT", "YOU TAKE MORE HARM", "MOST OF THEM SLEEP", { harm: 8, asleep: 30 };
    IronSkin: "IRON SKIN", "THEY LAST LONGER", "THEY CARRY MORE IRON", { health: 20, iron: 35 };
    Swarm: "SWARM", "FAR MORE OF THEM", "GRENADES COME SOONER", { horde: 30, nade: -30 };
    Blight: "BLIGHT", "STRAINS SPREAD", "AN EXTRA PART EVERY AREA", { strains: 25, parts: 1 };
    Famine: "FAMINE", "KILLS MEND LITTLE", "YOUR GUNS BITE HARDER", { mend: -30, might: 15 };
    Glass: "GLASS", "YOU ARE FRAGILE", "SO ARE THEY", { harm: 25, health: -20 };
    Heavy: "HEAVY WORLD", "YOU FALL FASTER", "YOUR BLOWS LAND HARDER", { gravity: 20, brawn: 60 };
    Greed: "GREED", "MORE OF THEM", "MORE WEAPONS TO CHOOSE FROM", { horde: 20, picks: 1 };
    Frenzy: "FRENZY", "THEY ARE MUCH QUICKER", "SO IS THE RUSH OF A KILL", { pace: 20, rush: 80 };
    Scarcity: "SCARCITY", "LESS IRON", "THEY ARE WEAKER", { iron: -25, health: -20 };
    Arsenal: "WAR FOOTING", "THEY HIT HARDER", "MORE PARTS AND WEAPONS", { harm: 15, parts: 1, picks: 1 };
    Restless: "RESTLESS", "HARDLY ANY SLEEP", "MORE IRON", { asleep: -30, iron: 25 };
    Bruisers: "BRUISERS", "THEY LAST LONGER", "THERE ARE FEWER", { health: 30, horde: -25 };
    Vermin: "VERMIN", "MORE OF THEM", "THEY DIE SOONER", { horde: 35, health: -25 };
    Zeal: "ZEAL", "GRENADES COME SLOWER", "GUNS BITE HARDER", { nade: 40, might: 18 };
    Butchery: "BUTCHERY", "GUNS BITE LESS", "MELEE IS DEADLY", { might: -10, brawn: 120 };
    Embers: "EMBERS", "STRAINS SPREAD", "KILLS MEND MORE", { strains: 20, mend: 25 };
    Tithe: "TITHE", "LESS IRON", "MORE TO BRING HOME", { iron: -20, parts: 1, picks: 1 };
    Siegecraft: "SIEGECRAFT", "THEY HIT HARDER", "GRENADES COME SOONER", { harm: 12, nade: -40 };
    Lull: "LULL", "THEY LAST LONGER", "MANY SLEEP", { health: 15, asleep: 25 };
    Quicksilver: "QUICKSILVER", "THEY ARE QUICKER", "THEY ARE WEAKER", { pace: 15, health: -18 };
    Warlords: "WARLORDS", "STRONGER AND MORE", "FAR MORE IRON", { health: 15, horde: 15, iron: 60 };
}

/// One area in a region's tree.
#[derive(Clone, Debug, PartialEq)]
pub struct Area {
    /// Steps in from the region's edge.
    pub layer: u8,
    /// Its place across its layer, and how many share that layer.
    pub column: u8,
    pub width: u8,
    /// The areas that open it, one bit each. None means it starts open.
    pub from: u8,
    /// The ruler's own ground.
    pub ruler: bool,
}

/// One region of a front.
#[derive(Clone, Debug, PartialEq)]
pub struct RegionPlan {
    pub place: Region,
    pub condition: Condition,
    pub name: String,
    pub areas: Vec<Area>,
}

const STARTS: [&str; 20] = [
    "VE", "HAR", "MOR", "KAL", "DRA", "OS", "THAL", "GRI", "UL", "BRE", "CAIN", "NOR", "SAR", "EB",
    "VOL", "ISH", "RAV", "TOR", "AZ", "LUM",
];
const ENDS: [&str; 20] = [
    "SS", "ROW", "DREN", "GATE", "MIRE", "KET", "VAN", "HOLD", "TIS", "NAR", "FALL", "GOTH",
    "WICK", "REN", "LOCH", "BURN", "DAL", "MORN", "STAD", "THE",
];

/// A name no other region of this save shares until four hundred have gone.
fn proper(seed: u64, index: u32) -> String {
    let mut pairs: Vec<u16> = (0..(STARTS.len() * ENDS.len()) as u16).collect();
    stream(seed, "names").shuffle(&mut pairs);
    let pair = pairs[index as usize % pairs.len()] as usize;
    format!("{}{}", STARTS[pair / ENDS.len()], ENDS[pair % ENDS.len()])
}

/// What a place's regions are called.
fn kinds(place: Region) -> &'static [&'static str] {
    match place {
        Region::Foundry => &["WORKS", "FORGES", "FURNACES", "SMELTERY"],
        Region::Pumpworks => &["SLUICES", "PUMPS", "CISTERNS", "LOCKS"],
        Region::ColdStore => &["VAULTS", "ICEHOUSE", "LARDERS", "FROSTWORKS"],
        Region::Undercroft => &["CRYPTS", "OSSUARY", "CATACOMB", "BARROWS"],
        Region::Cathedral => &["MINSTER", "SANCTUM", "CHANTRY", "SEE"],
        Region::AshFields => &["FLATS", "FIELDS", "WASTE", "BARRENS"],
        Region::Hospital => &["HOSPICE", "INFIRMARY", "WARDS", "ASYLUM"],
    }
}

/// The shapes a tree can take: areas in each layer, before the ruler.
const SHAPES: [&[u8]; 5] = [&[1, 2, 1], &[2, 2, 1], &[1, 2, 2], &[2, 1, 2], &[1, 2]];

/// The areas of a region of this shape, ending at its ruler.
fn tree(shape: &[u8]) -> Vec<Area> {
    let mut areas: Vec<Area> = Vec::new();
    let mut before: Vec<usize> = Vec::new();
    for (layer, &width) in shape.iter().chain([&1]).enumerate() {
        let mut here = Vec::new();
        for column in 0..width {
            // Straight ahead, or from everything where the tree pinches.
            let from = before
                .iter()
                .enumerate()
                .filter(|&(i, _)| width == 1 || before.len() == 1 || i == column as usize)
                .fold(0, |bits, (_, &area)| bits | 1 << area);
            here.push(areas.len());
            areas.push(Area {
                layer: layer as u8,
                column,
                width,
                from,
                ruler: layer == shape.len(),
            });
        }
        before = here;
    }
    areas
}

/// The regions of one front.
pub fn front(seed: u64, front: u32) -> Vec<RegionPlan> {
    let mut rng = stream(seed ^ u64::from(front).wrapping_mul(0x9e37_79b9), "front");
    let mut places = Region::ALL.to_vec();
    rng.shuffle(&mut places);
    (0..REGIONS)
        .map(|i| {
            let place = places[i % places.len()];
            // The first front is calm but for its last region.
            let condition = if front == 0 && i + 1 < REGIONS {
                Condition::Quiet
            } else {
                Condition::ROLLED[rng.usize(..Condition::ROLLED.len())]
            };
            let words = kinds(place);
            let word = words[rng.usize(..words.len())];
            let index = front * REGIONS as u32 + i as u32;
            RegionPlan {
                place,
                condition,
                name: format!("{} {word}", proper(seed, index)),
                areas: tree(SHAPES[rng.usize(..SHAPES.len())]),
            }
        })
        .collect()
}

/// The bit that records an area as cleared.
pub fn bit(region: usize, area: usize) -> u64 {
    1 << (region * SPAN + area)
}

/// Whether an area can be entered: not done, and reached.
pub fn open(plan: &RegionPlan, region: usize, area: usize, cleared: u64) -> bool {
    let done = (cleared >> (region * SPAN)) as u8;
    let from = plan.areas[area].from;
    done & (1 << area) == 0 && (from == 0 || done & from != 0) && !broken(plan, region, cleared)
}

/// Whether a region's ruler has fallen.
pub fn broken(plan: &RegionPlan, region: usize, cleared: u64) -> bool {
    cleared & bit(region, plan.areas.len() - 1) != 0
}

/// The mutators offered on leaving a front.
pub fn offered(seed: u64, from: u32, active: &[Global]) -> Vec<Global> {
    let mut rng = stream(seed ^ u64::from(from).wrapping_mul(0x517c_c1b7), "globals");
    let mut pool: Vec<Global> = Global::ALL
        .iter()
        .copied()
        .filter(|g| !active.contains(g))
        .collect();
    rng.shuffle(&mut pool);
    pool.truncate(3);
    pool
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A save always sees the same fronts, and every region can be broken.
    #[test]
    fn fronts_are_stable_distinct_and_every_tree_can_be_finished() {
        let mut names = std::collections::HashSet::new();
        for at in 0..100 {
            let regions = front(9, at);
            assert_eq!(regions, front(9, at));
            for (r, plan) in regions.iter().enumerate() {
                assert!(names.insert(plan.name.clone()), "{}", plan.name);
                assert!((4..=SPAN).contains(&plan.areas.len()));
                let mut cleared = 0;
                for _ in 0..plan.areas.len() {
                    if let Some(next) = (0..plan.areas.len()).find(|&a| open(plan, r, a, cleared)) {
                        cleared |= bit(r, next);
                    }
                }
                assert!(broken(plan, r, cleared));
            }
        }
    }

    #[test]
    fn every_mutator_cuts_both_ways() {
        for &global in Global::ALL {
            let mut rules = Rules::default();
            global.apply(&mut rules);
            assert_ne!(rules, Rules::default(), "{}", global.name());
            assert!(rules.health_factor() <= 1.5);
        }
        assert_eq!(offered(3, 0, &[]).len(), 3);
    }
}
