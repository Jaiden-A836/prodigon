//! What lasts between missions: the armory, scrap, unlocks and progress. Pure
//! data with no engine in it, so that it can be saved and tested on its own.

use crate::gear::{MODULE_SLOTS, Module};
use crate::story::{self, Ending};
use crate::{
    turmoil::{self, Event, EventKind, Nemesis, Post, RECRUITS, Signs, TRAINING, Wager},
    world::REGIONS,
};
use fastrand::Rng;
use serde::{Deserialize, Deserializer, Serialize, de::IgnoredAny};

use crate::{
    arena::layout,
    boss::{self, Ruler},
    director::Mutator,
    enemy::Species,
    mission::{self, Objective},
    region::Region,
    seed::stream,
    side::SideKind,
    situation::SITUATIONS,
    weapons::{Arsenal, Frame, Gun, Melee, Nade, Piece, Rarity, SLOTS, Slot},
    world::{self, ACTIVE, Condition, Global, RegionPlan, Rules, TO_ADVANCE},
};

/// Weapons brought besides the pistol.
pub const CARRIED: usize = SLOTS - 1;

/// Areas to finish before later weapon types start to turn up.
const LATER_AFTER: u32 = 5;

/// Missions remembered to keep offers from repeating.
const MEMORY: usize = 8;

/// The order new weapon types are unlocked after the first boss, in pairs.
const LATER: [Frame; 27] = [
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
    Frame::Twinspit,
    Frame::Flare,
    Frame::Coachlock,
    Frame::Punch,
    Frame::Thresher,
    Frame::Drill,
    Frame::Doorknocker,
    Frame::Fan,
    Frame::Bellows,
    Frame::Hopper,
    Frame::Longnail,
    Frame::Arbalest,
    Frame::Prism,
    Frame::Stovepipe,
    Frame::Anvil,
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
            Self::Offers => "WAR COFFERS",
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
            Self::Offers => "A QUARTER MORE BLACK IRON",
            Self::Rewards => "FOUR REWARDS INSTEAD OF THREE",
            Self::Reforge => "TWO MORE PARTS FOR SALE",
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
            Self::Racks => 320,
            Self::Offers | Self::Plating | Self::Grenade => 480,
            Self::Rewards | Self::Reforge => 640,
            Self::Cartography => 240,
            Self::Insurance => 1000,
        };
        base * (owned + 1)
    }
}

/// One mission on the table.
#[derive(Clone, Debug)]
pub struct Offer {
    pub config: mission::Config,
    /// What finishing it pays.
    pub iron: u32,
    /// The weapon type promised, while the first ones are being handed out.
    pub promised: Option<Frame>,
    /// Which region of the front, and which area in its tree.
    pub area: (usize, usize),
    /// The day, for the one area everybody meets on it.
    pub daily: Option<u64>,
    /// The last fight of the story.
    pub heart: bool,
}

/// The one area met on a day, and the guns handed out to fight it.
pub fn daily(day: u64) -> (Offer, [Option<Gun>; CARRIED]) {
    let mut rng = stream(day, "daily");
    let region = Region::ALL[rng.usize(..Region::ALL.len())];
    let here: Vec<usize> = (0..SITUATIONS.len())
        .filter(|&i| SITUATIONS[i].region == region)
        .collect();
    let situation = here[rng.usize(..here.len())];
    let objective = SITUATIONS[situation].steps[0].goal;
    let mut config = mission::Config::new(rng.u64(..), objective, 3);
    config.region = region;
    config.situation = Some(situation);
    config.roster.extend(signature(region));
    config.mark = 3;
    config.frames = Frame::ALL.to_vec();
    let mut guns = [None; CARRIED];
    for slot in &mut guns {
        let frame = Frame::ALL[rng.usize(1..Frame::ALL.len())];
        *slot = Some(Gun::roll(&mut rng, frame, Rarity::Rare, 3));
    }
    let offer = Offer {
        config,
        iron: 0,
        promised: None,
        area: (0, 0),
        daily: Some(day),
        heart: false,
    };
    (offer, guns)
}

/// What coming back alive brought.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Debrief {
    pub iron: u32,
    /// Choose one.
    pub choices: Vec<Gun>,
    /// Weapon types newly available.
    pub unlocked: Vec<Frame>,
    /// Parts brought home.
    pub parts: Vec<Piece>,
    /// The gun taken back off the nemesis.
    pub regained: Option<Gun>,
}

/// The monster met only in one place.
fn signature(region: Region) -> Option<Species> {
    match region {
        Region::Cathedral => Some(Species::Chorister),
        Region::AshFields => Some(Species::Ashwalker),
        Region::Hospital => Some(Species::Surgeon),
        _ => None,
    }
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
    /// How many fronts the war has moved through, the areas cleared on this
    /// one, and the mutators in force.
    pub front: u32,
    pub cleared: u64,
    #[serde(deserialize_with = "known")]
    pub globals: Vec<Global>,
    /// What is happening to the war, and the regions left to suffer it.
    #[serde(deserialize_with = "known")]
    pub events: Vec<Event>,
    pub scars: [u8; REGIONS],
    /// Areas finished without dying.
    pub streak: u32,
    #[serde(deserialize_with = "known")]
    pub recruits: Vec<Post>,
    /// Curses chosen for the next area.
    #[serde(deserialize_with = "known")]
    pub wagers: Vec<Wager>,
    #[serde(deserialize_with = "lenient")]
    pub nemesis: Option<Nemesis>,
    /// Suit modules owned, and those worn.
    #[serde(deserialize_with = "known")]
    pub modules: Vec<Module>,
    #[serde(deserialize_with = "slots")]
    pub worn: [Option<Module>; MODULE_SLOTS],
    /// The day last won and the best time on it, in seconds.
    pub daily_best: Option<(u64, u32)>,
    /// The Heart has been beaten, and how the player then ended it.
    pub heart: bool,
    #[serde(deserialize_with = "lenient")]
    pub ending: Option<Ending>,
    /// The last rulers fought, so that the next differs from them.
    #[serde(deserialize_with = "known")]
    pub recent_rulers: Vec<Ruler>,
    /// Whether the last of them was fought from a distance.
    pub kept_away: bool,
    /// People brought home to the Bastion.
    pub survivors: u32,
    pub deployments: u32,
    /// The last report, while its reward is still to be chosen.
    #[serde(deserialize_with = "lenient")]
    pub pending: Option<Debrief>,
    /// The area left unfinished, if the game was quit inside one.
    pub checkpoint: Option<crate::checkpoint::Checkpoint>,
    #[serde(deserialize_with = "known")]
    pub armory: Vec<Gun>,
    #[serde(deserialize_with = "slots")]
    pub loadout: [Option<Gun>; CARRIED],
    /// Black Iron, which buys and forges everything.
    #[serde(alias = "scrap")]
    pub iron: u32,
    #[serde(deserialize_with = "known")]
    pub unlocked: Vec<Frame>,
    #[serde(deserialize_with = "known")]
    pub upgrades: Vec<Upgrade>,
    /// Loose parts on the shelf.
    #[serde(deserialize_with = "known")]
    pub parts: Vec<Piece>,
    /// Which of the armorer's parts are already bought, one bit each.
    pub sold: u32,
    /// The melee weapon carried, and those owned.
    #[serde(deserialize_with = "lenient")]
    pub blade: Melee,
    #[serde(deserialize_with = "known")]
    pub blades: Vec<Melee>,
    /// The grenade carried, and the kinds owned. None to begin with.
    #[serde(deserialize_with = "lenient")]
    pub nade: Option<Nade>,
    #[serde(deserialize_with = "known")]
    pub nades: Vec<Nade>,
    /// Monsters ever killed, for the range and the trophy hall.
    #[serde(deserialize_with = "known")]
    pub slain: Vec<Species>,
    /// Conditions and rooms met lately, which are offered less.
    #[serde(deserialize_with = "known")]
    pub recent_mutators: Vec<Mutator>,
    pub recent_rooms: Vec<String>,
    #[serde(deserialize_with = "known")]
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
            front: 0,
            cleared: 0,
            globals: Vec::new(),
            events: Vec::new(),
            scars: [0; REGIONS],
            streak: 0,
            recruits: Vec::new(),
            wagers: Vec::new(),
            nemesis: None,
            modules: Vec::new(),
            worn: [None; MODULE_SLOTS],
            daily_best: None,
            heart: false,
            ending: None,
            recent_rulers: Vec::new(),
            kept_away: false,
            survivors: 0,
            deployments: 0,
            checkpoint: None,
            pending: None,
            armory: Vec::new(),
            loadout: [None; CARRIED],
            iron: 0,
            unlocked: vec![Frame::Stub],
            upgrades: Vec::new(),
            parts: Vec::new(),
            sold: 0,
            blade: Melee::Fists,
            blades: Vec::new(),
            nade: None,
            nades: Vec::new(),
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
        let mut arsenal = Arsenal::new(guns);
        arsenal.blade = self.blade;
        arsenal.nade = self.nade;
        arsenal
    }

    /// The regions of the front the war stands on.
    pub fn regions(&self) -> Vec<RegionPlan> {
        world::front(self.seed, self.front)
    }

    /// Rulers broken on this front.
    pub fn broken(&self) -> u32 {
        self.regions()
            .iter()
            .enumerate()
            .filter(|(r, plan)| world::broken(plan, *r, self.cleared))
            .count() as u32
    }

    /// The mutators to choose between, once enough rulers have fallen for the
    /// war to move on.
    pub fn choice(&self) -> Option<Vec<Global>> {
        // The last front of the story gives way to the Heart instead.
        let held = self.ending.is_none() && self.front + 1 >= story::FRONTS;
        (!held && self.broken() >= TO_ADVANCE)
            .then(|| world::offered(self.seed, self.front, &self.globals))
    }

    /// Moves to the next front under one more mutator.
    pub fn advance(&mut self, global: Global) -> bool {
        if !self.choice().is_some_and(|c| c.contains(&global)) {
            return false;
        }
        self.globals.push(global);
        let excess = self.globals.len().saturating_sub(ACTIVE);
        self.globals.drain(..excess);
        self.front += 1;
        self.cleared = 0;
        true
    }

    /// Whether the way to the Heart stands open.
    pub fn heart_open(&self) -> bool {
        !self.heart && self.front + 1 >= story::FRONTS && self.broken() >= TO_ADVANCE
    }

    /// The last fight of the story: always the same ruler for a save.
    pub fn heart_offer(&self) -> Offer {
        let mut rng = stream(self.seed, "heart");
        let mut config = mission::Config::new(rng.u64(..), Objective::Boss, 5);
        config.region = Region::Undercroft;
        config.ruler = Some(boss::roll(rng.u64(..), &[], self.kept_away));
        config.rules = self.rules(Condition::Quiet);
        for module in self.worn.iter().flatten() {
            module.apply(&mut config.rules);
        }
        config.modules = self.worn;
        Offer {
            config,
            iron: 1000,
            promised: None,
            area: (0, 0),
            daily: None,
            heart: true,
        }
    }

    /// Ends the story one of its ways and opens the war without end.
    pub fn conclude(&mut self, ending: Ending) -> bool {
        if !self.heart || self.ending.is_some() {
            return false;
        }
        self.ending = Some(ending);
        self.globals.push(ending.rule());
        let excess = self.globals.len().saturating_sub(ACTIVE);
        self.globals.drain(..excess);
        self.front += 1;
        self.cleared = 0;
        true
    }

    /// What the war and a region's condition bend between them.
    pub fn rules(&self, condition: Condition) -> Rules {
        let mut rules = Rules::default();
        condition.apply(&mut rules);
        for global in &self.globals {
            global.apply(&mut rules);
        }
        rules
    }

    /// The areas that can be entered. The same profile always sees the same
    /// ones, and an area stays itself however long it waits.
    pub fn offers(&self) -> Vec<Offer> {
        // The first weapons are each promised by a mission until all are had.
        let mut wanted: Vec<Frame> = [Frame::Riveter, Frame::Boiler, Frame::Lance]
            .into_iter()
            .filter(|f| !self.unlocked.contains(f))
            .collect();
        stream(self.seed ^ u64::from(self.completed), "promises").shuffle(&mut wanted);

        let mut offers: Vec<Offer> = Vec::new();
        for (r, plan) in self.regions().iter().enumerate() {
            for (a, area) in plan.areas.iter().enumerate() {
                if !world::open(plan, r, a, self.cleared) {
                    continue;
                }
                let key = u64::from(self.front) * 1009 + (r * 8 + a) as u64;
                let mut rng = stream(self.seed ^ key, "offers");
                let ruler = area.ruler;
                let danger =
                    (1 + self.front + u32::from(area.layer) / 2 + u32::from(ruler)).clamp(1, 5);
                let objective = if ruler {
                    Objective::Boss
                } else {
                    Objective::ROUTINE[rng.usize(..Objective::ROUTINE.len())]
                };
                let mut config = mission::Config::new(rng.u64(..), objective, danger);
                config.region = plan.place;
                config.condition = plan.condition;
                config.rules = self.rules(plan.condition);
                config.stale = self.recent_rooms.clone();
                if self.completed > 0 {
                    let mut kinds = SideKind::ALL.to_vec();
                    rng.shuffle(&mut kinds);
                    kinds.truncate(2 + usize::from(rng.bool()));
                    // With no recall to spend, there is none to be saved.
                    if self.wagers.contains(&Wager::NoRecall) {
                        kinds.retain(|&k| k != SideKind::Unbroken);
                    }
                    config.sides = kinds;
                } else {
                    config.size = layout::Size { main: 7, side: 4 };
                }
                if self.completed > 4 && !ruler && rng.u32(..5) < danger {
                    // One met lately gives way to the next that was not.
                    let roll = rng.usize(..Mutator::ALL.len());
                    config.mutator = (0..Mutator::ALL.len())
                        .map(|i| Mutator::ALL[(roll + i) % Mutator::ALL.len()])
                        .find(|m| !self.recent_mutators.contains(m));
                }
                if !ruler {
                    let here: Vec<usize> = (0..SITUATIONS.len())
                        .filter(|&i| SITUATIONS[i].region == config.region)
                        .collect();
                    let pick = here[rng.usize(..here.len())];
                    config.situation = Some(pick);
                    config.objective = SITUATIONS[pick].steps[0].goal;
                }
                if ruler {
                    let seed = rng.u64(..);
                    config.ruler = Some(boss::roll(seed, &self.recent_rulers, self.kept_away));
                }
                config.rules.horde += 10 * i32::from(self.scars[r]);
                config.rules.asleep += 10 * self.scouts() as i32;
                // An event settles on the first area open in its region.
                if !offers.iter().any(|o| o.area.0 == r)
                    && let Some(event) = self.events.iter().find(|e| usize::from(e.region) == r)
                {
                    event.kind.apply(&mut config);
                    config.event = Some(event.kind);
                    if event.kind == EventKind::Walker {
                        config.ruler =
                            Some(boss::roll(rng.u64(..), &self.recent_rulers, self.kept_away));
                    }
                }
                for module in self.worn.iter().flatten() {
                    module.apply(&mut config.rules);
                }
                config.modules = self.worn;
                for wager in &self.wagers {
                    wager.apply(&mut config);
                }
                // What only this place breeds.
                if let Some(native) = signature(config.region) {
                    config.roster.extend([native, native]);
                }
                let index = offers.len();
                offers.push(Offer {
                    iron: 100 + 50 * danger + if ruler { 150 } else { 0 },
                    promised: (!wanted.is_empty()).then(|| wanted[index % wanted.len()]),
                    area: (r, a),
                    daily: None,
                    heart: false,
                    config,
                });
            }
        }
        // Whoever took the gun is in one of them, and moves as time passes.
        if let Some(nemesis) = self.nemesis
            && !offers.is_empty()
        {
            let at = (usize::from(nemesis.age) + self.deaths as usize) % offers.len();
            offers[at].config.nemesis = Some(nemesis);
        }
        offers
    }

    /// Sets out. The loadout stays on record until the outcome is known, so
    /// that quitting half way loses nothing that was brought.
    pub fn launch(&mut self) {
        self.checkpoint = None;
        self.deployments += 1;
        self.sold = 0;
    }

    /// The mission left unfinished, rebuilt just as it was first offered.
    pub fn unfinished(&self) -> Option<Offer> {
        let at = self.checkpoint.as_ref()?.offer;
        let mut before = self.clone();
        before.deployments = before.deployments.saturating_sub(1);
        before.offers().into_iter().nth(at)
    }

    /// Everything carried is gone, bar what was insured.
    pub fn died(&mut self) {
        self.deaths += 1;
        self.streak = 0;
        self.wagers.clear();
        self.checkpoint = None;
        let insured = (self.owned(Upgrade::Insurance) > 0)
            .then_some(self.loadout[0])
            .flatten();
        self.loadout = [None; CARRIED];
        if let Some(gun) = insured {
            self.loadout[0] = Some(gun);
        }
    }

    /// The world's step after an area is finished.
    fn settle(&mut self, offer: &Offer) {
        let region = offer.area.0;
        self.streak += 1;
        self.wagers.clear();
        if let Some(kind) = offer.config.event {
            self.events.retain(|e| e.kind != kind);
            self.scars[region] = self.scars[region].saturating_sub(1);
            if kind == EventKind::Refugees {
                self.survivors += 2;
            }
        }
        if let Some(nemesis) = &mut self.nemesis {
            nemesis.age = nemesis.age.saturating_add(1);
        }
        let guarded = std::array::from_fn(|r| {
            self.recruits
                .iter()
                .any(|p| matches!(p, Post::Guard(g) if usize::from(*g) == r))
        });
        let signs = Signs {
            survivors: self.survivors,
            streak: self.streak,
            completed: self.completed + 1,
            deaths: self.deaths,
        };
        turmoil::advance(
            &mut self.events,
            &mut self.scars,
            &guarded,
            self.seed,
            signs,
        );
    }

    /// The monster nearest a death makes off with the best weapon carried.
    pub fn robbed(&mut self, species: Species) {
        if self.nemesis.is_some() {
            return;
        }
        let insured = usize::from(self.owned(Upgrade::Insurance) > 0);
        let best = self
            .loadout
            .iter()
            .skip(insured)
            .flatten()
            .max_by_key(|g| g.worth());
        if let Some(&gun) = best {
            let seed = self.seed ^ u64::from(self.deaths);
            self.nemesis = Some(Nemesis::new(seed, species, gun));
        }
    }

    /// Takes the gun back off the nemesis, a grade better.
    pub fn avenge(&mut self) -> Option<Gun> {
        let gun = self.nemesis.take()?.spoils();
        self.stash(gun);
        Some(gun)
    }

    /// People brought home who have no post yet.
    pub fn idle(&self) -> u32 {
        self.survivors.saturating_sub(self.recruits.len() as u32)
    }

    pub fn scouts(&self) -> u32 {
        self.recruits.iter().filter(|&&p| p == Post::Scout).count() as u32
    }

    pub fn guards(&self) -> u32 {
        self.recruits
            .iter()
            .filter(|p| matches!(p, Post::Guard(_)))
            .count() as u32
    }

    /// Trains a survivor and gives them a post.
    pub fn recruit(&mut self, post: Post) -> bool {
        let can = self.idle() > 0 && self.recruits.len() < RECRUITS && self.iron >= TRAINING;
        if can {
            self.iron -= TRAINING;
            self.recruits.push(post);
        }
        can
    }

    /// Takes a curse on, or lays it down.
    pub fn toggle(&mut self, wager: Wager) {
        if self.wagers.contains(&wager) {
            self.wagers.retain(|&w| w != wager);
        } else if self.wagers.len() < turmoil::WAGERS {
            self.wagers.push(wager);
        }
    }

    /// Keeps the time of a daily win if it beats today's.
    pub fn record_daily(&mut self, day: u64, seconds: u32) {
        let best = self.daily_best.filter(|b| b.0 == day).map(|b| b.1);
        if best.is_none_or(|b| seconds < b) {
            self.daily_best = Some((day, seconds));
        }
    }

    /// Buys a module, or puts an owned one on or takes it off.
    pub fn wear(&mut self, module: Module) -> bool {
        if !self.modules.contains(&module) {
            if self.iron < module.price() {
                return false;
            }
            self.iron -= module.price();
            self.modules.push(module);
        }
        if let Some(slot) = self.worn.iter_mut().find(|s| **s == Some(module)) {
            *slot = None;
        } else if let Some(slot) = self.worn.iter_mut().find(|s| s.is_none()) {
            *slot = Some(module);
        } else {
            // Both slots full: the older one makes way.
            self.worn = [self.worn[1], Some(module)];
        }
        true
    }

    /// What a part costs here: smiths at the forge bring it down.
    pub fn part_price(&self, piece: Piece) -> u32 {
        let smiths = self.recruits.iter().filter(|&&p| p == Post::Forge).count() as u32;
        piece.price() * (10 - smiths.min(4)) / 10
    }

    /// Back alive with what was carried at the end.
    pub fn extracted(
        &mut self,
        offer: &Offer,
        carried: [Option<Gun>; SLOTS],
        sides: &[SideKind],
    ) -> Debrief {
        self.checkpoint = None;
        for (slot, gun) in carried.iter().skip(1).enumerate() {
            self.loadout[slot] = *gun;
        }
        // Each optional job pays, and improves what is offered.
        let done = sides.len() as u32;
        let rules = offer.config.rules;
        let coffers = 25 * self.owned(Upgrade::Offers) as i32;
        let pay = offer.iron + done * (50 + 20 * offer.config.danger);
        let pay = (pay as f32 * Rules::factor(rules.iron + coffers)) as u32;
        // Lifting a siege off a ruler's ground is not beating the ruler.
        let lifted = offer.config.event == Some(EventKind::Siege);
        let ruler = offer.config.ruler.filter(|_| !lifted);
        if !(lifted && offer.config.ruler.is_some()) {
            self.cleared |= world::bit(offer.area.0, offer.area.1);
        }
        self.settle(offer);
        if let Some(ruler) = ruler {
            self.recent_rulers.push(ruler);
            let old = self.recent_rulers.len().saturating_sub(boss::REMEMBERED);
            self.recent_rulers.drain(..old);
        }
        self.iron += pay;
        self.survivors += u32::from(sides.contains(&SideKind::Rescue));
        self.history
            .push((offer.config.region, offer.config.objective));
        let excess = self.history.len().saturating_sub(MEMORY);
        self.history.drain(..excess);
        self.completed += 1;
        // The first area won comes with a first grenade.
        if self.nades.is_empty() {
            self.nades.push(Nade::Frag);
            self.nade = Some(Nade::Frag);
        }
        let config = &offer.config;
        self.bosses += u32::from(config.objective == Objective::Boss && !lifted);
        self.recent_mutators.extend(config.mutator);
        let old = self.recent_mutators.len().saturating_sub(3);
        self.recent_mutators.drain(..old);
        let level = layout::generate(config.seed, config.size, config.region, &config.stale);
        self.recent_rooms = level.rooms.iter().map(|r| r.name.to_string()).collect();

        let mut unlocked: Vec<Frame> = offer.promised.into_iter().collect();
        if self.completed >= LATER_AFTER && (self.completed - LATER_AFTER).is_multiple_of(2) {
            unlocked.extend(LATER.iter().filter(|f| !self.unlocked.contains(f)).take(3));
        }
        unlocked.retain(|f| !self.unlocked.contains(f));
        self.unlocked.extend(&unlocked);

        let choices = self.rewards(offer, &unlocked, done);
        // One part for the job, and one more for each optional one.
        let mut rng = stream(offer.config.seed, "parts");
        let count = 1 + done + rules.parts.max(0) as u32;
        let parts: Vec<Piece> = (0..count).map(|_| Piece::roll(&mut rng)).collect();
        self.parts.extend(&parts);
        Debrief {
            regained: None,
            parts,
            iron: pay,
            choices,
            unlocked,
        }
    }

    fn rewards(&self, offer: &Offer, fresh: &[Frame], done: u32) -> Vec<Gun> {
        if let Some(frame) = offer.promised {
            return vec![Gun::plain(frame)];
        }
        let mut rng = stream(offer.config.seed, "loot");
        let extra = offer.config.rules.picks.max(0) as usize;
        let count = 3 + self.owned(Upgrade::Rewards) as usize + done.min(2) as usize + extra;
        let boss = offer.config.objective == Objective::Boss;
        (0..count)
            .map(|i| {
                // What was just unlocked is shown off first.
                let frame = fresh
                    .get(i)
                    .copied()
                    .unwrap_or_else(|| self.random_frame(&mut rng));
                let quality = quality(
                    &mut rng,
                    offer.config.danger
                        + u32::from(boss) * 2
                        + done
                        + offer.config.rules.luck.max(0) as u32,
                );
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
            self.iron += gun.worth();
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
            self.iron += gun.worth();
        }
    }

    pub const PRICE: u32 = 80;

    /// A plain weapon of an unlocked type, so that a death never strands anyone.
    pub fn buy(&mut self, frame: Frame) -> bool {
        let can = frame != Frame::Stub
            && self.unlocked.contains(&frame)
            && self.iron >= Self::PRICE
            && self.armory.len() < self.racks();
        if can {
            self.iron -= Self::PRICE;
            let mut gun = Gun::plain(frame);
            gun.mark = self.mark();
            self.armory.push(gun);
        }
        can
    }

    /// Fits a part from the shelf to a weapon on the wall. What it replaces
    /// goes back on the shelf. Named guns are left as they are.
    pub fn fit_part(&mut self, rack: usize, index: usize) -> bool {
        let (Some(&gun), Some(&piece)) = (self.armory.get(rack), self.parts.get(index)) else {
            return false;
        };
        let old = gun.part(piece.slot());
        let room = old.is_some() || gun.fitted() < gun.rarity.capacity();
        if gun.named.is_some() || !piece.fits(gun.frame) || !room {
            return false;
        }
        self.parts.remove(index);
        self.armory[rack].set(piece.slot(), Some(piece));
        self.parts.extend(old);
        true
    }

    /// Takes a part off a weapon on the wall.
    pub fn strip(&mut self, rack: usize, slot: Slot) {
        let Some(gun) = self.armory.get_mut(rack) else {
            return;
        };
        if gun.named.is_none()
            && let Some(piece) = gun.part(slot)
        {
            gun.set(slot, None);
            self.parts.push(piece);
        }
    }

    /// Breaks a loose part into iron.
    pub fn break_part(&mut self, index: usize) {
        if index < self.parts.len() {
            self.iron += self.parts.remove(index).worth();
        }
    }

    /// The parts the armorer has this time.
    pub fn shop(&self) -> Vec<Piece> {
        let mut rng = stream(self.seed ^ u64::from(self.deployments), "shop");
        let count = if self.owned(Upgrade::Reforge) > 0 {
            6
        } else {
            4
        };
        (0..count).map(|_| Piece::roll(&mut rng)).collect()
    }

    pub fn buy_part(&mut self, index: usize) -> bool {
        let Some(&piece) = self.shop().get(index) else {
            return false;
        };
        let bit = 1 << index;
        let price = self.part_price(piece);
        let can = self.sold & bit == 0 && self.iron >= price;
        if can {
            self.iron -= price;
            self.sold |= bit;
            self.parts.push(piece);
        }
        can
    }

    /// Iron asked to raise a weapon one grade, if it can go higher.
    pub fn raise_price(gun: &Gun) -> Option<u32> {
        (gun.named.is_none() && gun.rarity < Rarity::Epic).then(|| 60 << gun.rarity as u32)
    }

    /// Raises a weapon on the wall by one grade.
    pub fn raise(&mut self, rack: usize) -> bool {
        let Some(price) = self.armory.get(rack).and_then(Self::raise_price) else {
            return false;
        };
        let can = self.iron >= price;
        if can {
            self.iron -= price;
            let gun = &mut self.armory[rack];
            gun.rarity = Rarity::ALL[gun.rarity as usize + 1];
        }
        can
    }

    pub fn owns_blade(&self, blade: Melee) -> bool {
        blade == Melee::Fists || self.blades.contains(&blade)
    }

    /// Takes up a melee weapon, buying it first if need be.
    pub fn take_blade(&mut self, blade: Melee) -> bool {
        if !self.owns_blade(blade) {
            if self.iron < blade.spec().price {
                return false;
            }
            self.iron -= blade.spec().price;
            self.blades.push(blade);
        }
        self.blade = blade;
        true
    }

    /// Carries a kind of grenade, buying it first if need be.
    pub fn take_nade(&mut self, nade: Nade) -> bool {
        if !self.nades.contains(&nade) {
            if self.iron < nade.price() {
                return false;
            }
            self.iron -= nade.price();
            self.nades.push(nade);
        }
        self.nade = Some(nade);
        true
    }

    pub fn upgrade(&mut self, upgrade: Upgrade) -> bool {
        let owned = self.owned(upgrade);
        let cost = upgrade.cost(owned);
        let can = owned < upgrade.levels() && self.iron >= cost;
        if can {
            self.iron -= cost;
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
fn quality(rng: &mut Rng, danger: u32) -> Rarity {
    match rng.u32(..100) + danger * 8 {
        0..45 => Rarity::Uncommon,
        45..85 => Rarity::Rare,
        85..126 => Rarity::Epic,
        _ => Rarity::Legendary,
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

/// Reads fixed slots, leaving empty whatever is not understood.
fn slots<'de, D, T, const N: usize>(input: D) -> Result<[Option<T>; N], D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Copy,
{
    let all = Vec::<Maybe<Option<T>>>::deserialize(input)?;
    let mut slots = [None; N];
    for (slot, entry) in slots.iter_mut().zip(all) {
        *slot = entry.known().flatten();
    }
    Ok(slots)
}

/// Reads one value, falling back to none if it is not understood.
fn lenient<'de, D, T>(input: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Maybe::<T>::deserialize(input)?.known().unwrap_or_default())
}

#[cfg(test)]
mod tests;
