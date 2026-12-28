//! One trip into a generated level: its fights, its objective and the way out.

use crate::gear::{MODULE_SLOTS, Module};
use crate::turmoil::{EventKind, Nemesis};
use bevy::prelude::*;
use fastrand::Rng;
use serde::{Deserialize, Serialize};

use crate::boss::Ruler;
use crate::world::{Condition, Rules};
use crate::{
    Stats,
    arena::{Arena, Placed, RoomKind, layout, tiles::TILE},
    director::{Director, Mutator, Spawn},
    enemy::{Body, Enemy, Movement, Nap, Species, Strain, Trait, Traits},
    events::SimEvent,
    input::PlayerInput,
    nav::NavField,
    player::Player,
    props::PropKind,
    region::Region,
    seed::stream,
    side::{self, Marked, Side, SideKind},
    situation::{SITUATIONS, Step},
    surprise::{Surprise, SurpriseKind},
    weapons::Frame,
};

/// What a mission asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Objective {
    /// Start every generator, each of which raises a fight.
    Relight,
    /// Destroy every nest.
    Purge,
    /// Carry a core out to the lift.
    Retrieve,
    /// Run down a named monster that moves when hurt.
    Hunt,
    /// Plant charges and get out before they go.
    Sabotage,
    /// Keep a drill running until it is through.
    Hold,
    /// Kill what rules the region.
    Boss,
}

impl Objective {
    pub const ALL: [Self; 7] = [
        Self::Relight,
        Self::Purge,
        Self::Retrieve,
        Self::Hunt,
        Self::Sabotage,
        Self::Hold,
        Self::Boss,
    ];
    /// What ordinary missions ask for.
    pub const ROUTINE: [Self; 6] = [
        Self::Relight,
        Self::Purge,
        Self::Retrieve,
        Self::Hunt,
        Self::Sabotage,
        Self::Hold,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Relight => "RELIGHT",
            Self::Purge => "PURGE",
            Self::Retrieve => "RETRIEVE",
            Self::Hunt => "HUNT",
            Self::Sabotage => "SABOTAGE",
            Self::Hold => "HOLD",
            Self::Boss => "OVERLORD",
        }
    }

    /// What the player is told to do.
    pub fn brief(self) -> &'static str {
        match self {
            Self::Relight => "START THE GENERATORS",
            Self::Purge => "BURN OUT THE NESTS",
            Self::Retrieve => "CARRY THE CORE OUT",
            Self::Hunt => "RUN DOWN THE QUARRY",
            Self::Sabotage => "PLANT THE CHARGES",
            Self::Hold => "KEEP THE DRILL RUNNING",
            Self::Boss => "KILL WHAT RULES HERE",
        }
    }

    /// How many generators or nests.
    pub fn count(self) -> usize {
        match self {
            Self::Relight => 3,
            Self::Purge => 4,
            Self::Sabotage => 3,
            Self::Retrieve | Self::Hunt | Self::Hold | Self::Boss => 1,
        }
    }
}

/// Everything that decides a mission.
#[derive(Clone, Debug)]
pub struct Config {
    pub seed: u64,
    pub region: Region,
    pub objective: Objective,
    /// 1 to 5.
    pub danger: u32,
    /// The monsters that can turn up.
    pub roster: Vec<Species>,
    pub mutator: Option<Mutator>,
    /// The state of the region, and what it and the war bend.
    pub condition: Condition,
    pub rules: Rules,
    /// The suit modules worn into it.
    pub modules: [Option<Module>; MODULE_SLOTS],
    /// Whatever has settled on this area, and who is hunting the player in it.
    pub event: Option<EventKind>,
    pub nemesis: Option<Nemesis>,
    /// The ruler waiting here, if this is its ground.
    pub ruler: Option<Ruler>,
    /// Optional work on offer here.
    pub sides: Vec<SideKind>,
    /// Which situation this is; without one there is only the objective.
    pub situation: Option<usize>,
    /// Rooms seen lately, which come up less often.
    pub stale: Vec<String>,
    pub size: layout::Size,
    /// The weapon types that can be found, and their mark.
    pub frames: Vec<Frame>,
    pub mark: u8,
}

impl Config {
    /// What the war map calls this mission.
    pub fn title(&self) -> &'static str {
        if let Some(event) = self.event
            && matches!(event, EventKind::Siege | EventKind::Walker)
        {
            return event.name();
        }
        if let Some(ruler) = self.ruler {
            return ruler.body.spec().name;
        }
        self.situation.map_or(self.objective.name(), |i| {
            crate::situation::SITUATIONS[i].name
        })
    }

    pub fn new(seed: u64, objective: Objective, danger: u32) -> Self {
        Self {
            seed,
            region: Region::default(),
            objective,
            danger,
            roster: roster(danger),
            mutator: None,
            condition: Condition::Quiet,
            rules: Rules::default(),
            ruler: None,
            event: None,
            modules: [None; MODULE_SLOTS],
            nemesis: None,
            sides: Vec::new(),
            situation: None,
            stale: Vec::new(),
            size: layout::Size::default(),
            frames: vec![Frame::Riveter, Frame::Boiler, Frame::Lance],
            mark: 1,
        }
    }
}

/// The monsters met at a danger level: each level adds new ones.
pub fn roster(danger: u32) -> Vec<Species> {
    use Species::*;
    let tiers: [&[Species]; 4] = [
        &[Gnasher, Retcher, Warden, Ramhound, Leechling],
        &[
            Skitter, Bloater, Hulk, Carver, Kilnback, Cinderwasp, Drummer, Skullcap,
        ],
        &[
            Creeper,
            Shrike,
            Tether,
            Stitcher,
            Mimic,
            Smelter,
            Drowner,
            Hookwing,
            Gasbag,
            Censer,
            Shellbearer,
            Lamplighter,
            Spinegraft,
            Splitlouse,
        ],
        &[
            Sightline,
            Bulwark,
            Slab,
            Frostjaw,
            Wraith,
            VultureEngine,
            Mender,
            Gravecaller,
            ValvePriest,
            Swellworm,
            Puppeteer,
        ],
    ];
    tiers
        .iter()
        .take(danger.clamp(1, 4) as usize)
        .flat_map(|t| t.iter().copied())
        .collect()
}

/// How a room's fight starts and ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fight {
    /// Starts when the player steps in.
    Ambush,
    /// Shuts the doors until every wave is dead.
    Lockdown,
    /// Waits for its generator to be started.
    Generator,
    /// Comes hunting once the objective is done.
    Hunt,
    /// Waits for the drill to be started.
    Drill,
}

/// The machine of a holding mission.
#[derive(Clone, Copy, Debug)]
pub struct Drill {
    pub pos: Vec3,
    pub encounter: usize,
    pub running: bool,
    /// From nothing to through.
    pub progress: f32,
}

/// The monster a hunting mission is after.
#[derive(Clone, Copy, Debug)]
pub struct Quarry {
    pub species: Species,
    pub traits: Traits,
    /// The encounter it is in now.
    pub encounter: usize,
    /// Times it has broken away.
    pub fled: u32,
    /// Whether it has appeared yet.
    seen: bool,
}

/// Seconds of undisturbed drilling.
const DRILL_SECONDS: f32 = 45.0;
/// How near the drill an enemy stops it.
const DRILL_GUARD: f32 = 3.5;
/// Seconds to get out once every charge is set.
const FUSE_SECONDS: f32 = 150.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FightState {
    Dormant,
    Active,
    Done,
}

/// The fight in one room. Its index is the gate its enemies belong to.
#[derive(Clone, Debug)]
pub struct Encounter {
    pub room: usize,
    pub fight: Fight,
    /// Waves still to come, the next one last.
    pub waves: Vec<Vec<Spawn>>,
    pub state: FightState,
    /// A fight met again on the way out, which may be run past.
    pub returned: bool,
    /// Its monsters were there from the start.
    pub garrisoned: bool,
}

/// Something in a room that the objective is about.
#[derive(Clone, Copy, Debug)]
pub struct Generator {
    pub pos: Vec3,
    /// The step of the situation it belongs to.
    pub stage: usize,
    pub encounter: usize,
    pub lit: bool,
}

/// The running mission.
#[derive(Resource, Clone, Debug)]
pub struct Mission {
    /// A nemesis was stood in the area, and whether it has since died.
    pub hunter: bool,
    pub avenged: bool,
    pub config: Config,
    pub encounters: Vec<Encounter>,
    pub generators: Vec<Generator>,
    /// Where the key to the locked way lies, until it is taken.
    pub key: Option<Vec3>,
    /// Whether the way back has been filled again.
    alarmed: bool,
    /// Where the core lies, when nobody is holding it.
    pub core: Option<Vec3>,
    pub carrying: bool,
    pub drill: Option<Drill>,
    pub quarry: Option<Quarry>,
    /// Seconds until the charges go.
    pub countdown: Option<f32>,
    /// Encounters holding a nest, with the step each belongs to.
    nests: Vec<(usize, usize)>,
    /// The work still to come and already done, in order.
    pub plan: Vec<Objective>,
    pub stage: usize,
    pub(crate) quarry_down: bool,
    /// How many steps have been paid for.
    pub(crate) paid: usize,
    /// Seconds towards the next feud between packs.
    pub(crate) feud_clock: f32,
    /// Iron that is safe whatever happens next.
    pub banked: u32,
    /// Objective parts finished.
    pub done: usize,
    pub complete: bool,
    pub extracted: bool,
    pub exit_room: usize,
    pub rooms_entered: Vec<bool>,
    /// What stands about the rooms.
    pub props: Vec<(Vec3, PropKind)>,
    pub seconds: f32,
    pub sides: Vec<Side>,
    pub surprise: Option<Surprise>,
}

/// Distance from a generator or the lift at which it can be used.
pub const REACH: f32 = 3.0;

impl Mission {
    /// Draws the level and fills it.
    pub fn new(config: Config) -> (Self, Arena) {
        let mut arena = layout::generate(config.seed, config.size, config.region, &config.stale);
        // Only the practice hall is drawn with vents of its own.
        if config.mutator == Some(Mutator::AtmosphericVenting) {
            arena.vents = arena
                .rooms
                .iter()
                .skip(1)
                .flat_map(|room| room.spawns.iter().copied().take(2))
                .collect();
        }
        let mut rng = stream(config.seed, "spawns");
        let exit_room = arena
            .rooms
            .iter()
            .position(|r| r.center() == arena.terminal)
            .unwrap_or(0);
        let plan: Vec<Objective> = match config.situation {
            Some(i) => SITUATIONS[i].steps.iter().map(|s| s.goal).collect(),
            None => vec![config.objective],
        };
        let targets = objective_rooms(&arena.rooms, exit_room, &plan);
        let mut config = config;
        config.objective = plan[0];
        let mut mission = Self {
            hunter: false,
            avenged: false,
            encounters: Vec::new(),
            generators: Vec::new(),
            key: None,
            alarmed: false,
            core: None,
            carrying: false,
            drill: None,
            quarry: None,
            countdown: None,
            nests: Vec::new(),
            plan,
            stage: 0,
            quarry_down: false,
            paid: 0,
            feud_clock: 0.0,
            banked: 0,
            done: 0,
            complete: false,
            extracted: false,
            exit_room,
            rooms_entered: vec![false; arena.rooms.len()],
            props: Vec::new(),
            seconds: 0.0,
            sides: config.sides.iter().map(|&k| Side::new(k)).collect(),
            surprise: None,
            config,
        };
        for (i, room) in arena.rooms.iter().enumerate().skip(1) {
            let gate = mission.encounters.len();
            let role = targets
                .iter()
                .find(|t| t.0 == i)
                .map(|t| (t.1, mission.plan[t.1]));
            let goal = role.map(|r| r.1);
            let mutator = mission.config.mutator;
            let mut budget = 3 + 3 * mission.config.danger + room.depth.min(6);
            // A hall holds a small war of its own.
            if room.kind == RoomKind::Large {
                budget = budget * 3 / 2;
            }
            if mutator == Some(Mutator::Swarm) {
                budget = budget * 7 / 5;
            }
            let danger = mission.config.danger;
            let fight = if i == exit_room {
                Fight::Hunt
            } else if goal == Some(Objective::Relight) {
                Fight::Generator
            } else if goal == Some(Objective::Hold) {
                Fight::Drill
            } else if room.kind == RoomKind::Large
                || matches!(goal, Some(Objective::Boss | Objective::Retrieve))
            {
                Fight::Lockdown
            } else {
                Fight::Ambush
            };
            let waves = match fight {
                Fight::Drill => 6,
                Fight::Lockdown | Fight::Generator => 2,
                Fight::Ambush | Fight::Hunt => 1,
            };
            let mut waves: Vec<Vec<Spawn>> = (0..waves)
                .map(|_| {
                    let budget = (budget as f32 * Rules::factor(mission.config.rules.horde)) as u32;
                    let share = budget * 3 / (2 + waves);
                    let roster = &mission.config.roster;
                    let mut wave = squad(&mut rng, roster, share, danger, gate, room);
                    if mutator == Some(Mutator::EliteGuard)
                        && let Some(first) = wave.first_mut()
                    {
                        first.traits = Traits::roll(&mut rng, 2).without(Trait::Warded);
                    }
                    wave
                })
                .collect();
            if let Some((stage, goal)) = role {
                match goal {
                    Objective::Relight => mission.generators.push(Generator {
                        pos: room.objective,
                        stage,
                        encounter: gate,
                        lit: false,
                    }),
                    Objective::Retrieve => mission.core = Some(room.objective),
                    Objective::Sabotage => mission.generators.push(Generator {
                        pos: room.objective,
                        stage,
                        encounter: gate,
                        lit: false,
                    }),
                    Objective::Hold => {
                        mission.drill = Some(Drill {
                            pos: room.objective,
                            encounter: gate,
                            running: false,
                            progress: 0.0,
                        });
                    }
                    Objective::Hunt => {
                        let species = if danger >= 2 {
                            Species::Hulk
                        } else {
                            Species::Warden
                        };
                        let first = rng.usize(..Trait::ALL.len());
                        let traits = Traits::default()
                            .with(Trait::ALL[first])
                            .with(Trait::ALL[(first + 1) % Trait::ALL.len()]);
                        // Its escort is ordinary, so there is no mistaking it.
                        if let Some(wave) = waves.first_mut() {
                            for spawn in wave.iter_mut() {
                                spawn.traits = Traits::default();
                            }
                            wave.insert(
                                0,
                                Spawn {
                                    species,
                                    gate,
                                    pos: Some(room.objective),
                                    traits,
                                },
                            );
                        }
                        mission.quarry = Some(Quarry {
                            species,
                            traits,
                            encounter: gate,
                            fled: 0,
                            seen: false,
                        });
                    }
                    Objective::Boss => {
                        mission.nests.push((gate, stage));
                        if let Some(first) = waves.first_mut() {
                            let region = mission.config.region;
                            let species = mission
                                .config
                                .ruler
                                .map_or_else(|| boss(region), |r| r.body);
                            let bodies = if species == Species::Twins { 2 } else { 1 };
                            for i in 0..bodies {
                                first.push(Spawn {
                                    species,
                                    gate,
                                    pos: Some(room.objective + Vec3::X * i as f32 * 2.0),
                                    traits: Traits::default(),
                                });
                            }
                        }
                    }
                    Objective::Purge => {
                        mission.nests.push((gate, stage));
                        if let Some(first) = waves.last_mut() {
                            first.insert(
                                0,
                                Spawn {
                                    species: Species::Nest,
                                    gate,
                                    pos: Some(room.objective),
                                    traits: Traits::default(),
                                },
                            );
                        }
                    }
                }
            }
            mission.encounters.push(Encounter {
                room: i,
                fight,
                waves,
                state: FightState::Dormant,
                returned: false,
                garrisoned: false,
            });
        }
        mission.place_sides(&arena);
        mission.place_surprise(&arena);
        mission.rooms_entered[0] = true;
        mission.key = arena.key_room.map(|i| {
            let room = &arena.rooms[i];
            room.spawns.first().copied().unwrap_or(room.objective)
        });
        mission.props = furnish(&mission.config, &arena, &mission);
        (mission, arena)
    }

    /// Hides one surprise in a room with a fight of its own.
    fn place_surprise(&mut self, arena: &Arena) {
        let mut rng = stream(self.config.seed, "surprise");
        let rooms: Vec<(usize, usize)> = self
            .encounters
            .iter()
            .enumerate()
            .filter(|(_, e)| e.room != 0 && e.room != self.exit_room)
            .filter(|(_, e)| !arena.rooms[e.room].spawns.is_empty())
            .map(|(i, e)| (i, e.room))
            .collect();
        if rooms.is_empty() {
            return;
        }
        let (encounter, room) = rooms[rng.usize(..rooms.len())];
        self.surprise = Some(Surprise {
            kind: SurpriseKind::ALL[rng.usize(..SurpriseKind::ALL.len())],
            room,
            encounter,
            spot: arena.rooms[room].spawns[0],
            done: false,
        });
    }

    /// Sets out what the optional work needs, in rooms off the two ends.
    fn place_sides(&mut self, arena: &Arena) {
        let mut rng = stream(self.config.seed, "sides");
        let mut rooms: Vec<usize> = (1..arena.rooms.len())
            .filter(|&i| i != self.exit_room && !arena.rooms[i].spawns.is_empty())
            .collect();
        rng.shuffle(&mut rooms);
        let mut next = rooms.into_iter().cycle();
        for (turn, side) in self.sides.iter_mut().enumerate() {
            for _ in 0..side.kind.spots() {
                if let Some(room) = next.next() {
                    let spots = &arena.rooms[room].spawns;
                    side.spots.push(spots[spots.len() - 1]);
                }
            }
            if side.kind == SideKind::Elite
                && let Some(room) = next.next()
                && let Some(gate) = self.encounters.iter().position(|e| e.room == room)
            {
                let species = Species::Warden;
                let traits = side::marked_traits(turn + rng.usize(..4));
                if let Some(wave) = self.encounters[gate].waves.last_mut() {
                    wave.push(Spawn {
                        species,
                        gate,
                        pos: Some(arena.rooms[room].objective),
                        traits,
                    });
                    side.marked = Some(Marked {
                        species,
                        traits,
                        encounter: gate,
                    });
                }
            }
        }
    }

    /// Takes every waiting monster off the books and stands it in the level,
    /// asleep, idle or pacing. The drill's later waves wait in nearby rooms.
    pub fn residents(&mut self, arena: &Arena) -> Vec<(Enemy, Body)> {
        let mut rng = stream(self.config.seed, "naps");
        let quarry = self.quarry.map(|q| (q.encounter, q.species));
        let mut residents = Vec::new();
        for (gate, encounter) in self.encounters.iter_mut().enumerate() {
            // The last wave is the next one, so this is the order they come in.
            let mut waves = std::mem::take(&mut encounter.waves);
            waves.reverse();
            encounter.garrisoned = !waves.is_empty();
            let drill = encounter.fight == Fight::Drill;
            let first = residents.len();
            let home = arena.rooms[encounter.room].center();
            let mut near: Vec<&Placed> = arena.rooms.iter().skip(1).collect();
            near.sort_by(|a, b| {
                let far = |room: &Placed| room.center().distance(home);
                far(a).total_cmp(&far(b))
            });
            // Where its monsters can walk to the heart of their room.
            let mut ways = NavField::new(arena).unlimited();
            let heart = arena.rooms[encounter.room].objective;
            ways.update(heart);
            for (turn, wave) in waves.into_iter().enumerate() {
                for spawn in wave {
                    let mut spot = spawn.pos.unwrap_or(home);
                    if drill && turn > 0 {
                        let room = near[turn % near.len()];
                        if let Some(&s) =
                            room.spawns.get(residents.len() % room.spawns.len().max(1))
                        {
                            spot = s;
                        }
                    }
                    let mut post = spread(arena, spot, residents.len());
                    let here = !(drill && turn > 0);
                    let grounded = spawn.species.spec().movement == Movement::Walk;
                    // Never anywhere it, or the player, could not get out of.
                    if here
                        && grounded
                        && post.distance(heart) > 1.5
                        && ways.direction(post).is_none()
                    {
                        post = heart;
                    }
                    let native = match self.config.region {
                        Region::Foundry => Strain::Scorched,
                        Region::Pumpworks => Strain::Drowned,
                        Region::ColdStore => Strain::Rimed,
                        Region::Undercroft | Region::Hospital => Strain::Rotten,
                        Region::Cathedral => Strain::Ironclad,
                        Region::AshFields => Strain::Scorched,
                    };
                    let native = self.config.condition.strain().unwrap_or(native);
                    let rules = self.config.rules;
                    let strain = (!spawn.species.is_boss() && spawn.species != Species::Nest)
                        .then(|| Strain::roll(&mut rng, native, self.config.danger, rules.strains))
                        .flatten();
                    let mut enemy = Enemy::new(spawn.species, gate, post, 0.0).elite(spawn.traits);
                    enemy.max_health *= rules.health_factor();
                    enemy.health = enemy.max_health;
                    enemy.drive = Rules::factor(rules.pace);
                    let mut enemy = enemy.strained(strain);
                    let mut body = Body::new(spawn.species, post);
                    let walker = spawn.species.spec().movement == Movement::Walk;
                    let watchful = spawn.species.is_boss()
                        || spawn.species == Species::Nest
                        || quarry == Some((gate, spawn.species));
                    enemy.nap = Some(match rng.u32(..100) {
                        _ if watchful => Nap::Idle,
                        _ if drill && turn > 0 => Nap::Asleep,
                        n if (n as i32) < 40 + rules.asleep => Nap::Asleep,
                        40..75 => Nap::Idle,
                        _ if walker => Nap::Patrol,
                        _ => Nap::Idle,
                    });
                    body.pos.y = match spawn.species.spec().movement {
                        Movement::Hover => post.y + 2.6,
                        Movement::Perch => (post.y + 5.0).min(arena.tile(post).ceil - 1.0),
                        _ => post.y,
                    };
                    body.previous_pos = body.pos;
                    body.yaw = rng.f32() * std::f32::consts::TAU;
                    residents.push((enemy, body));
                }
            }
            // A few of the small ones lie in wait behind the room's panel.
            if let Some(spot) = arena.rooms[encounter.room].closet {
                let lurkers = residents[first..]
                    .iter_mut()
                    .filter(|(e, b)| {
                        let spec = e.species.spec();
                        // The drill's later waves wait elsewhere.
                        arena.rooms[encounter.room].contains(b.pos, 0.0)
                            && spec.movement == Movement::Walk
                            && spec.cost <= 2
                            && !e.species.is_boss()
                            && e.species != Species::Nest
                            && quarry != Some((gate, e.species))
                    })
                    .take(3);
                for ((enemy, body), aside) in lurkers.zip([0.0, -1.0, 1.0]) {
                    let post = spot + Vec3::X * aside * TILE;
                    enemy.post = post;
                    enemy.nap = Some(Nap::Closeted);
                    body.pos = post;
                    body.previous_pos = post;
                }
            }
        }
        let rules = self.config.rules;
        let mut rng = stream(self.config.seed, "hunters");
        for (enemy, _) in &mut residents {
            let chance = rules.elites.max(0) as u32;
            if !enemy.species.is_boss()
                && enemy.traits == Traits::default()
                && rng.u32(..100) < chance
            {
                *enemy = enemy.clone().elite(Traits::roll(&mut rng, 1));
            }
        }
        if rules.plague > 0 {
            let parasites = [
                Species::Skullcap,
                Species::Spinegraft,
                Species::Swellworm,
                Species::Splitlouse,
            ];
            let hosts: Vec<(usize, Vec3)> = residents
                .iter()
                .step_by(7)
                .map(|(e, b)| (e.gate, b.pos))
                .collect();
            for (gate, at) in hosts {
                let species = parasites[rng.usize(..parasites.len())];
                residents.push((Enemy::new(species, gate, at, 0.0), Body::new(species, at)));
            }
        }
        // It waits among the last of them.
        if let Some(nemesis) = self.config.nemesis
            && let Some((gate, at)) = residents.last().map(|(e, b)| (e.gate, b.pos))
        {
            let species = nemesis.body();
            let boon = Traits::default().with(nemesis.boon);
            let mut enemy = Enemy::new(species, gate, at, 0.0).elite(boon);
            enemy.max_health = (enemy.max_health * 3.0).max(200.0);
            enemy.health = enemy.max_health;
            enemy.nemesis = true;
            self.hunter = true;
            residents.push((enemy, Body::new(species, at)));
        }
        residents
    }

    /// Fights started or still waiting.
    pub fn unfinished(&self) -> usize {
        self.encounters
            .iter()
            .filter(|e| {
                e.state != FightState::Done && (e.garrisoned || !e.waves.is_empty()) && !e.returned
            })
            .count()
    }

    /// The fight in a room, if it has one.
    pub fn fight_in(&self, room: usize) -> Option<usize> {
        self.encounters.iter().position(|e| e.room == room)
    }

    /// Where to head next: an unfinished part of the objective, then the lift.
    pub fn targets(&self, arena: &Arena) -> Vec<Vec3> {
        if self.complete {
            return vec![arena.terminal];
        }
        if let Some(key) = self.key {
            return vec![key];
        }
        let heart = |e: usize| arena.rooms[self.encounters[e].room].objective;
        match self.config.objective {
            Objective::Retrieve => self.core.into_iter().collect(),
            Objective::Hunt => self.quarry.iter().map(|q| heart(q.encounter)).collect(),
            Objective::Hold => self.drill.iter().map(|d| d.pos).collect(),
            Objective::Relight | Objective::Sabotage => self
                .generators
                .iter()
                .filter(|g| g.stage == self.stage && !g.lit)
                .map(|g| g.pos)
                .collect(),
            Objective::Purge | Objective::Boss => self
                .nests
                .iter()
                .filter(|n| n.1 == self.stage && self.encounters[n.0].state != FightState::Done)
                .map(|n| heart(n.0))
                .collect(),
        }
    }

    /// How many parts the step in hand has. Steps of a longer job are shorter.
    pub fn need(&self) -> usize {
        let count = self.config.objective.count();
        if self.plan.len() > 1 {
            count.min(2)
        } else {
            count
        }
    }

    /// The step of the situation being worked on, if there is a situation.
    pub fn step(&self) -> Option<&'static Step> {
        self.config
            .situation
            .map(|i| &SITUATIONS[i].steps[self.stage])
    }

    /// How many parts of the step in hand are finished.
    fn tally_done(&self) -> usize {
        let stage = self.stage;
        match self.config.objective {
            Objective::Retrieve => usize::from(self.carrying),
            Objective::Hunt => usize::from(self.quarry_down),
            Objective::Hold => usize::from(self.drill.is_some_and(|d| d.progress >= 1.0)),
            Objective::Relight | Objective::Sabotage => self
                .generators
                .iter()
                .filter(|g| g.stage == stage && g.lit)
                .count(),
            Objective::Purge | Objective::Boss => self
                .nests
                .iter()
                .filter(|n| n.1 == stage && self.encounters[n.0].state == FightState::Done)
                .count(),
        }
    }

    /// The generator the player can use right now.
    pub fn generator_in_reach(&self, player: Vec3) -> Option<usize> {
        self.generators.iter().position(|g| {
            !g.lit
                && g.stage == self.stage
                // A charge can be set mid fight; a generator starts its own.
                && (self.config.objective == Objective::Sabotage
                    || self.encounters[g.encounter].state == FightState::Dormant)
                && (g.pos - player).xz().length() < REACH
        })
    }

    pub fn use_label(&self, arena: &Arena, player: &Player) -> Option<&'static str> {
        let from = player.pos;
        let near = |at: Vec3| (at - from).xz().length() < REACH;
        let side = self
            .sides
            .iter()
            .find(|s| s.spots.iter().any(|&at| near(at)))
            .and_then(|s| s.kind.verb());
        if side.is_some() {
            return side;
        }
        let trader = self.surprise.filter(|s| s.kind == SurpriseKind::Trader);
        if trader.is_some_and(|s| !s.done && near(s.spot))
            && crate::surprise::wants_patching(player)
        {
            return Some("PATCH UP FOR 60 IRON");
        }
        if self.lift_in_reach(arena, from) {
            Some("RIDE OUT")
        } else if self.generator_in_reach(from).is_some() {
            Some(match self.step() {
                Some(step) => step.verb,
                None if self.config.objective == Objective::Sabotage => "PLANT THE CHARGE",
                None => "START THE GENERATOR",
            })
        } else if self.core.is_some_and(near) {
            Some(self.step().map_or("TAKE THE CORE", |s| s.verb))
        } else if self.config.objective == Objective::Hold
            && self.drill.is_some_and(|d| !d.running && near(d.pos))
        {
            Some(self.step().map_or("START THE DRILL", |s| s.verb))
        } else {
            None
        }
    }

    /// Whether the player is close enough to leave.
    pub fn lift_in_reach(&self, arena: &Arena, player: Vec3) -> bool {
        self.complete && (arena.terminal - player).xz().length() < REACH
    }
}

/// The rooms each step goes in, as (room, step): the level is cut into bands by
/// depth so that the work leads further in, never using the two ends.
fn objective_rooms(rooms: &[Placed], exit: usize, plan: &[Objective]) -> Vec<(usize, usize)> {
    let mut picks: Vec<usize> = (1..rooms.len()).filter(|&i| i != exit).collect();
    picks.sort_by_key(|&i| (rooms[i].depth, i));
    let band = picks.len() / plan.len();
    let mut targets = Vec::new();
    for (stage, goal) in plan.iter().enumerate() {
        let end = if stage + 1 == plan.len() {
            picks.len()
        } else {
            band * (stage + 1)
        };
        let count = if plan.len() > 1 {
            goal.count().min(2)
        } else {
            goal.count()
        };
        // Deepest first, every other one, so they are not all in one corner.
        let deep: Vec<usize> = picks[band * stage..end].iter().rev().copied().collect();
        let spread = deep.iter().step_by(2).chain(deep.iter().skip(1).step_by(2));
        targets.extend(spread.take(count).map(|&room| (room, stage)));
    }
    targets
}

/// What rules each region.
pub fn boss(region: Region) -> Species {
    match region {
        Region::Foundry => Species::FurnaceTitan,
        Region::Pumpworks => Species::DrownedEngine,
        Region::ColdStore => Species::MotherStitch,
        Region::Undercroft | Region::Cathedral => Species::Bellkeeper,
        Region::AshFields => Species::FurnaceTitan,
        Region::Hospital => Species::MotherStitch,
    }
}

/// A wave bought from a room's budget: mixed roles, at most two heavies.
fn squad(
    rng: &mut Rng,
    roster: &[Species],
    budget: u32,
    danger: u32,
    gate: usize,
    room: &Placed,
) -> Vec<Spawn> {
    let mut left = budget;
    let mut heavies = 0;
    let mut picks = Vec::new();
    while picks.len() < 26 {
        let affordable: Vec<Species> = roster
            .iter()
            .copied()
            .filter(|s| {
                let spec = s.spec();
                spec.cost <= left && (spec.role != crate::enemy::Role::Anchor || heavies < 2)
            })
            .collect();
        if affordable.is_empty() {
            break;
        }
        // Half of every wave is the cheap stuff.
        let cheap: Vec<Species> = affordable
            .iter()
            .copied()
            .filter(|s| s.spec().cost <= 2)
            .collect();
        let pool = if rng.bool() && !cheap.is_empty() {
            cheap
        } else {
            affordable
        };
        let species = pool[rng.usize(..pool.len())];
        left -= species.spec().cost;
        heavies += u32::from(species.role() == crate::enemy::Role::Anchor);
        picks.push(species);
    }
    // Shooters take the high ground and a few of the small lie under water;
    // the rest hold the floor.
    let mut perches = room.perches.clone();
    rng.shuffle(&mut perches);
    let mut pools = room.pools.clone();
    let mut spot = |rng: &mut Rng, species: Species| {
        let heavy = species.role() == crate::enemy::Role::Anchor;
        let walks = species.spec().movement == Movement::Walk;
        if walks
            && crate::enemy::shoots(species)
            && let Some(at) = perches.pop()
        {
            return at;
        }
        let small = species.spec().cost <= 2;
        if walks
            && small
            && rng.u32(..3) == 0
            && let Some(at) = pools.pop()
        {
            return at;
        }
        let spots = if heavy && !room.posts.is_empty() {
            &room.posts
        } else {
            &room.spawns
        };
        if spots.is_empty() {
            room.center()
        } else {
            spots[rng.usize(..spots.len())]
        }
    };
    picks
        .into_iter()
        .map(|species| {
            let elite =
                danger >= 2 && species.spec().cost >= 2 && rng.u32(..100) < (danger - 1) * 6;
            let traits = if elite {
                let traits = Traits::roll(rng, if danger >= 4 { 2 } else { 1 });
                // Nothing in the air can be bashed.
                if species.spec().movement == Movement::Hover {
                    traits.without(Trait::Warded)
                } else {
                    traits
                }
            } else {
                Traits::default()
            };
            Spawn {
                species,
                gate,
                pos: Some(spot(rng, species)),
                traits,
            }
        })
        .collect()
}

/// The things of an objective that the player handles directly.
fn errand(
    mission: &mut Mission,
    input: &PlayerInput,
    player: &mut Player,
    events: &mut MessageWriter<SimEvent>,
) {
    let interact = input.pressed(|b| b.interact);
    let at = player.pos;
    let near = |spot: Vec3| (spot - at).xz().length() < REACH;
    match mission.config.objective {
        Objective::Retrieve => {
            let mut dropped = false;
            if interact && mission.core.is_some_and(near) {
                mission.core = None;
                mission.carrying = true;
            } else if mission.carrying && input.pressed(|b| b.secondary) {
                // Both hands are needed to fight properly: put it down.
                mission.core = Some(at);
                mission.carrying = false;
                mission.complete = false;
                dropped = true;
            }
            // The press that drops it does not also fire the secondary.
            player.arsenal.laden = mission.carrying || dropped;
        }
        Objective::Sabotage => {
            if interact && let Some(index) = mission.generator_in_reach(at) {
                mission.generators[index].lit = true;
                if mission.tally_done() == mission.need() {
                    mission.countdown = Some(FUSE_SECONDS);
                }
            }
            if let Some(left) = &mut mission.countdown
                && player.alive()
            {
                *left -= crate::tuning::DT;
                if *left <= 0.0 {
                    player.vitals.health = 0.0;
                    player.death = Some("THE CHARGES");
                    events.write(SimEvent::PlayerDied);
                }
            }
        }
        Objective::Hold => {
            if let Some(drill) = &mut mission.drill
                && interact
                && near(drill.pos)
            {
                drill.running = true;
            }
        }
        _ => {}
    }
}

/// Moves the quarry on when it is hurt, turns the drill and counts both.
fn hunt(
    mission: &mut Mission,
    arena: &Arena,
    director: &mut Director,
    enemies: &mut Query<(&mut Enemy, &mut Body)>,
) {
    if let Some(drill) = &mut mission.drill
        && drill.running
        && drill.progress < 1.0
    {
        let jammed = enemies
            .iter()
            .any(|(e, b)| !e.dead && (b.pos - drill.pos).xz().length() < DRILL_GUARD);
        if !jammed {
            drill.progress += crate::tuning::DT / DRILL_SECONDS;
        }
        if drill.progress >= 1.0 {
            mission.encounters[drill.encounter].waves.clear();
        }
    }
    let Some(mut quarry) = mission.quarry else {
        return;
    };
    if mission.quarry_down {
        return;
    }
    let found = enemies.iter_mut().find(|(e, _)| {
        e.species == quarry.species && e.traits == quarry.traits && e.gate == quarry.encounter
    });
    match found {
        Some((mut enemy, mut body)) if !enemy.dead => {
            quarry.seen = true;
            let share = enemy.health / enemy.max_health.max(1.0);
            if quarry.fled < 2 && share < 0.66 - 0.33 * quarry.fled as f32 {
                quarry.fled += 1;
                // On to another room, never the start or where it stands.
                let step = 1 + quarry.fled as usize * 2;
                let fights = mission.encounters.len();
                let next = (quarry.encounter + step) % fights;
                if next != quarry.encounter {
                    let spot = arena.rooms[mission.encounters[next].room].objective;
                    enemy.gate = next;
                    enemy.post = spot;
                    body.pos = spot;
                    quarry.encounter = next;
                    director.release(next, []);
                }
            }
        }
        Some(_) => mission.quarry_down = true,
        None if quarry.seen && !director.queued(quarry.encounter) => mission.quarry_down = true,
        None => {}
    }
    mission.quarry = Some(quarry);
}

/// Starts fights, seals and opens rooms and tracks the objective.
#[allow(clippy::too_many_arguments)]
pub fn run(
    input: Res<PlayerInput>,
    mut player: ResMut<Player>,
    mission: Option<ResMut<Mission>>,
    mut arena: ResMut<Arena>,
    mut director: ResMut<Director>,
    mut nav: ResMut<NavField>,
    mut enemies: Query<(&mut Enemy, &mut Body)>,
    mut stats: ResMut<Stats>,
    mut events: MessageWriter<SimEvent>,
) {
    let Some(mut mission) = mission else {
        return;
    };
    let mission = &mut *mission;
    if mission.extracted {
        return;
    }
    mission.seconds += crate::tuning::DT;

    if let Some(room) = arena.rooms.iter().position(|r| r.contains(player.pos, 0.0)) {
        mission.rooms_entered[room] = true;
    }

    errand(mission, &input, &mut player, &mut events);
    // The level is only marked changed when the key opens something.
    if take_key(
        mission,
        arena.bypass_change_detection(),
        &mut director,
        player.pos,
    ) {
        arena.set_changed();
        events.write(SimEvent::KeyTaken);
        nav.refresh(&arena);
    }
    hunt(mission, &arena, &mut director, &mut enemies);

    // Starting a generator is what wakes its room.
    let started = input
        .pressed(|b| b.interact)
        .then(|| mission.generator_in_reach(player.pos))
        .flatten()
        .filter(|_| mission.config.objective == Objective::Relight)
        .map(|g| mission.generators[g].encounter);

    let mut doors_moved = false;
    for index in 0..mission.encounters.len() {
        let encounter = &mission.encounters[index];
        let room = &arena.rooms[encounter.room];
        match encounter.state {
            FightState::Dormant => {
                let begins = match encounter.fight {
                    Fight::Ambush => room.contains(player.pos, 1.0),
                    Fight::Lockdown => room.contains(player.pos, 3.0),
                    Fight::Generator => started == Some(index),
                    Fight::Hunt => mission.complete,
                    Fight::Drill => mission.drill.is_some_and(|d| d.running),
                };
                // One wiped out from a distance is over without being entered.
                // Not the ambushes of the way back, which are empty until met.
                let wiped = encounter.garrisoned
                    && !encounter.returned
                    && !enemies.iter().any(|(e, _)| !e.dead && e.gate == index);
                if !begins && !wiped {
                    continue;
                }
                let seals = matches!(
                    encounter.fight,
                    Fight::Lockdown | Fight::Generator | Fight::Drill
                );
                let room = encounter.room;
                let encounter = &mut mission.encounters[index];
                encounter.state = FightState::Active;
                if let Some(wave) = encounter.waves.pop() {
                    director.release(index, wave);
                }
                // Never shut anything out that would be needed to finish.
                let home = enemies.iter().all(|(e, b)| {
                    e.dead || e.gate != index || room_holds(&arena.rooms[room], b.pos)
                });
                if encounter.fight == Fight::Drill {
                    // The rest come in turns.
                    for (mut enemy, body) in &mut enemies {
                        let waiting = enemy.nap.is_some_and(|n| n != Nap::Closeted);
                        if enemy.gate == index && waiting {
                            let away = !room_holds(&arena.rooms[room], body.pos);
                            let after = if away {
                                body.pos.distance(player.pos) * 0.4
                            } else {
                                0.0
                            };
                            enemy.nap = Some(Nap::Due(after));
                        }
                    }
                }
                if seals && home && room_holds(&arena.rooms[room], player.pos) {
                    seal(&mut arena, room, true);
                    doors_moved = true;
                    events.write(SimEvent::RoomSealed);
                }
            }
            FightState::Active => {
                let alive = enemies.iter().any(|(e, _)| !e.dead && e.gate == index);
                // With only the closet left to fight, it bursts open rather
                // than be searched for.
                let hidden = enemies
                    .iter()
                    .filter(|(e, _)| !e.dead && e.gate == index)
                    .all(|(e, _)| e.nap == Some(Nap::Closeted));
                if alive && hidden && !director.queued(index) {
                    let room = &arena.rooms[mission.encounters[index].room];
                    if let Some(spot) = room.closet {
                        arena.open_closet(spot);
                    }
                }
                if alive || director.queued(index) {
                    continue;
                }
                let encounter = &mut mission.encounters[index];
                if let Some(wave) = encounter.waves.pop() {
                    director.release(index, wave);
                    events.write(SimEvent::GateOpened { wave: index });
                    continue;
                }
                encounter.state = FightState::Done;
                let room = encounter.room;
                if arena.doors.iter().any(|d| d.room == room && d.locked) {
                    seal(&mut arena, room, false);
                    doors_moved = true;
                }
                events.write(SimEvent::RoomCleared);
                // A generator's room, once held, leaves it running.
                if let Some(generator) =
                    mission.generators.iter_mut().find(|g| g.encounter == index)
                    && mission.plan[generator.stage] == Objective::Relight
                {
                    generator.lit = true;
                }
            }
            FightState::Done => {}
        }
    }

    let done = mission.tally_done();
    if done > mission.done {
        events.write(SimEvent::ObjectiveStep);
    }
    mission.done = done;
    let finished = !mission.complete && done >= mission.need();
    // Once per step, however often its core is set down and taken again.
    if finished && mission.stage >= mission.paid {
        mission.paid = mission.stage + 1;
        // The step is paid for and banked, and a recall now comes back here.
        stats.iron += 60 + 30 * mission.config.danger;
        mission.banked = stats.iron;
        let here = player.pos;
        if let Some(spot) = &mut player.recall {
            *spot = here;
        }
    }
    if finished && mission.stage + 1 < mission.plan.len() {
        // A core carried this far has been handed over.
        if mission.config.objective == Objective::Retrieve {
            mission.core = None;
        }
        mission.stage += 1;
        mission.config.objective = mission.plan[mission.stage];
        mission.done = 0;
        mission.carrying = false;
        player.arsenal.laden = false;
        events.write(SimEvent::StageCleared);
    } else if finished {
        mission.complete = true;
        events.write(SimEvent::ObjectiveComplete);
        raise_alarm(mission, &arena);
    }
    // Walking into the open gate is enough; the use key still works.
    let through = mission.complete && crate::base::through_gate(arena.terminal, player.pos);
    if !mission.extracted
        && (through || input.pressed(|b| b.interact) && mission.lift_in_reach(&arena, player.pos))
    {
        mission.extracted = true;
        events.write(SimEvent::Extracted);
    }
    if doors_moved {
        nav.refresh(&arena);
    }
}

/// A little to one side of a spot, so that a pack does not stand as one.
fn spread(arena: &Arena, spot: Vec3, turn: usize) -> Vec3 {
    let angle = turn as f32 * 2.4;
    let off = spot + Vec3::new(angle.cos(), 0.0, angle.sin()) * (0.5 + (turn % 3) as f32 * 0.45);
    let clear = arena.line_of_sight(spot + Vec3::Y, off + Vec3::Y)
        && (arena.floor_at(off) - spot.y).abs() < 0.5;
    if clear { off } else { spot }
}

fn room_holds(room: &Placed, at: Vec3) -> bool {
    room.contains(at, 0.5)
}

/// Picks up the key underfoot, which opens the locked way and springs what
/// was waiting by it.
fn take_key(
    mission: &mut Mission,
    arena: &mut Arena,
    director: &mut Director,
    player: Vec3,
) -> bool {
    let Some(key) = mission.key else {
        return false;
    };
    if (key - player).xz().length() > 1.6 || (key.y - player.y).abs() > 2.0 {
        return false;
    }
    mission.key = None;
    for door in arena.doors.iter_mut().filter(|d| d.keyed) {
        door.keyed = false;
        door.locked = false;
    }
    let Some(room) = arena.key_room else {
        return true;
    };
    if let Some(gate) = mission.fight_in(room) {
        let mut rng = stream(mission.config.seed, "key");
        let budget = 8 + 3 * mission.config.danger;
        let config = &mission.config;
        let wave = squad(
            &mut rng,
            &config.roster,
            budget,
            config.danger,
            gate,
            &arena.rooms[room],
        );
        let encounter = &mut mission.encounters[gate];
        if encounter.state == FightState::Active {
            encounter.waves.push(wave);
        } else {
            encounter.state = FightState::Active;
            director.release(gate, wave);
        }
    }
    true
}

/// Once the work is done, something waits in every other room on the way back.
fn raise_alarm(mission: &mut Mission, arena: &Arena) {
    if mission.alarmed {
        return;
    }
    mission.alarmed = true;
    let mut rng = stream(mission.config.seed, "alarm");
    let done: Vec<usize> = (0..mission.encounters.len())
        .filter(|&i| {
            let e = &mission.encounters[i];
            e.state == FightState::Done && mission.rooms_entered[e.room]
        })
        .collect();
    for &gate in done.iter().step_by(2) {
        let budget = 5 + 2 * mission.config.danger;
        let room = mission.encounters[gate].room;
        let wave = squad(
            &mut rng,
            &mission.config.roster,
            budget,
            mission.config.danger,
            gate,
            &arena.rooms[room],
        );
        let encounter = &mut mission.encounters[gate];
        encounter.fight = Fight::Ambush;
        encounter.state = FightState::Dormant;
        encounter.returned = true;
        encounter.waves = vec![wave];
    }
}

/// Shuts and locks a room's doors, or lets them go.
fn seal(arena: &mut Arena, room: usize, shut: bool) {
    for door in &mut arena.doors {
        if door.room == room {
            door.locked = shut || door.keyed;
            if shut {
                door.open = false;
            }
        }
    }
}

/// Fills the prop spots from what the region keeps, with one locker and one
/// false panel somewhere off the start.
fn furnish(config: &Config, arena: &Arena, mission: &Mission) -> Vec<(Vec3, PropKind)> {
    let mut rng = stream(config.seed, "props");
    let kinds = PropKind::of(config.region);
    let mut spots: Vec<(Vec3, usize)> = arena
        .rooms
        .iter()
        .enumerate()
        .skip(1)
        .flat_map(|(i, room)| room.props.iter().map(move |&p| (p, i)))
        // The lift room stays clear, and nothing stands where the work is.
        .filter(|&(at, i)| i != mission.exit_room && at.distance(arena.rooms[i].objective) > 2.0)
        .collect();
    let mut props = Vec::new();
    for special in [PropKind::Locker, PropKind::Cache] {
        if !spots.is_empty() {
            let (at, _) = spots.swap_remove(rng.usize(..spots.len()));
            props.push((at, special));
        }
    }
    props.extend(
        spots
            .into_iter()
            .map(|(at, _)| (at, kinds[rng.usize(..kinds.len())])),
    );
    props
}

/// An elite's traits, spelled out.
pub fn elite_name(species: Species, traits: Traits) -> String {
    let mut name: Vec<&str> = traits.iter().map(Trait::name).collect();
    name.push(species.spec().name);
    name.join(" ")
}

#[cfg(test)]
mod balance {
    use super::*;

    /// A level holds enough to fight without becoming a slog.
    #[test]
    fn a_level_is_neither_empty_nor_crowded() {
        for danger in 1..=4 {
            for seed in 0..40 {
                let config = Config::new(seed, Objective::Relight, danger);
                let (mut mission, arena) = Mission::new(config);
                let count = mission.residents(&arena).len();
                assert!(
                    (80..=220).contains(&count),
                    "seed {seed} at {danger}: {count}"
                );
            }
        }
    }
}

#[cfg(test)]
mod rules {
    use super::*;
    use crate::{SimPlugin, SimTick};

    /// The ambushes of the way back wait for someone to walk in.
    #[test]
    fn return_ambushes_stay_dormant_until_entered() {
        let mut app = App::new();
        app.add_plugins(SimPlugin);
        let world = app.world_mut();
        crate::start_mission(world, Config::new(3, Objective::Purge, 1));
        let arena = world.resource::<Arena>().clone();
        let mut mission = world.resource_mut::<Mission>();
        mission.rooms_entered.fill(true);
        for encounter in &mut mission.encounters {
            encounter.state = FightState::Done;
        }
        raise_alarm(&mut mission, &arena);
        let all: Vec<Entity> = world
            .query_filtered::<Entity, With<Enemy>>()
            .iter(world)
            .collect();
        for entity in all {
            world.despawn(entity);
        }
        world.run_schedule(SimTick);
        let mission = world.resource::<Mission>();
        let mut back = mission.encounters.iter().filter(|e| e.returned).peekable();
        assert!(back.peek().is_some());
        assert!(back.all(|e| e.state == FightState::Dormant));
    }

    #[test]
    fn rules_elites_keep_the_health_rule() {
        let mut config = Config::new(5, Objective::Purge, 2);
        config.rules.health = 20;
        config.rules.elites = 100;
        let health = config.rules.health_factor();
        let (mut mission, arena) = Mission::new(config);
        for (enemy, _) in mission.residents(&arena) {
            if enemy.traits.is_elite() {
                let due = enemy.species.spec().health * 1.5 * health;
                assert!((enemy.max_health - due).abs() < 0.01);
            }
        }
    }
}
