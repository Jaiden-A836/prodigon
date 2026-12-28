//! The one state machine every enemy runs. Species only differ in data.

pub mod attacks;
pub mod limbs;
pub mod species;
pub mod support;
pub mod traits;

use crate::gear::{Curse, Relic};
use std::f32::consts::{PI, TAU};

use bevy::ecs::message::MessageCursor;
use bevy::prelude::*;

pub use attacks::{Attack, AttackSpec};
pub use species::{Movement, Role, Species, SpeciesSpec};
pub use support::{Aura, Rider, Strain};
pub use traits::{Trait, Traits};

use crate::world::Rules;
use crate::{
    SimRng, SimTime, Stats,
    arena::Arena,
    director::Director,
    events::SimEvent,
    hazards::{Blast, Blasts, Bolt, Hazard, HazardKind, Wave},
    nav::NavField,
    physics::{body_aabb, depenetrate, move_body},
    player::Player,
    tuning::{DT, POLL_EVERY, player as pt},
    weapons::CRUCIBLE_CHARGE,
    weapons::shots::Shot as Flying,
};

/// The phase of the one state machine all enemies share.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AiState {
    /// Idle, hold or strafe.
    #[default]
    Idle,
    /// Approach and wind-up.
    Approach,
    Execution,
    Recovery,
    Cooldown,
}

/// A body left lying, which can still be blown apart.
#[derive(Clone, Copy, Debug)]
pub struct Corpse {
    pub pos: Vec3,
    pub radius: f32,
    pub species: Species,
    /// Whether it can be made to get up again.
    pub raisable: bool,
    /// Seconds it has lain there.
    pub age: f32,
}

/// Where the fallen lie.
#[derive(Resource, Default)]
pub struct Corpses(pub Vec<Corpse>);

/// How long a body lies before it can be gibbed, so that the shot which killed
/// does not also burst it.
const SETTLE: f32 = 0.4;
/// Reach of the blast a bursting body leaves.
pub const BURST_RADIUS: f32 = 4.0;
/// Seconds before firing that a sniper's aim stops following.
pub const SNIPE_LOCK: f32 = 0.3;

/// Bursts corpses that are shot, caught in a blast or bashed.
pub fn gib_corpses(
    arena: Res<Arena>,
    player: Res<Player>,
    shots: Query<&Flying>,
    mut corpses: ResMut<Corpses>,
    mut events: ResMut<Messages<SimEvent>>,
    mut cursor: Local<MessageCursor<SimEvent>>,
) {
    for corpse in &mut corpses.0 {
        corpse.age += DT;
        // One killed in the air comes down to whatever is under it.
        let floor = arena.floor_at(corpse.pos);
        if corpse.pos.y > floor {
            corpse.pos.y = (corpse.pos.y - pt::GRAVITY * corpse.age * DT).max(floor);
        }
    }
    // Everything that struck this tick, as line segments with a reach.
    let mut strikes: Vec<(Vec3, Vec3, f32)> =
        shots.iter().map(|s| (s.previous, s.pos, 0.0)).collect();
    for &event in cursor.read(&events) {
        match event {
            SimEvent::Shot { from, to, .. } => strikes.push((from, to, 0.0)),
            SimEvent::Explosion { pos } => strikes.push((pos, pos, 3.0)),
            SimEvent::Melee { .. } => {
                let (eye, ahead) = (player.eye(), *player.look());
                strikes.push((
                    eye + ahead * 0.5 - Vec3::Y,
                    eye + ahead * 2.0 - Vec3::Y,
                    0.4,
                ));
            }
            _ => {}
        }
    }
    corpses.0.retain(|corpse| {
        let middle = corpse.pos + Vec3::Y * 0.3;
        let burst = corpse.age > SETTLE
            && strikes.iter().any(|&(a, b, reach)| {
                let along = b - a;
                let t =
                    ((middle - a).dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0);
                middle.distance(a + along * t) < corpse.radius + 0.25 + reach
            });
        if burst {
            events.write(SimEvent::CorpseGibbed {
                pos: corpse.pos,
                species: corpse.species,
            });
        }
        !burst
    });
}

/// What a monster is doing before it knows the player is there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Nap {
    /// Slow to notice anything.
    Asleep,
    Idle,
    /// Paces round its post.
    Patrol,
    /// Called for, and on its way after this many seconds.
    Due(f32),
    /// Waiting in a closet, deaf and blind until its panel slides away.
    Closeted,
}

impl Nap {
    /// How far it sees, and how far off it hears a shot.
    fn senses(self) -> (f32, f32) {
        match self {
            Self::Asleep => (9.0, 14.0),
            Self::Idle | Self::Patrol => (22.0, 28.0),
            Self::Due(_) => (3.0, 0.0),
            Self::Closeted => (0.0, 0.0),
        }
    }
}

/// How far a waking monster's cry carries, and how long a neighbour takes.
const CRY_RANGE: f32 = 7.0;
const CRY_DELAY: f32 = 0.35;
/// How long a monster may be stranded before it is put back where it started.
const STRANDED: f32 = 8.0;
/// How long a monster stays angry at whoever hit it.
pub const GRUDGE: f32 = 6.0;

/// Wakes monsters that see, hear or feel something.
pub fn stir(
    time: Res<SimTime>,
    arena: Res<Arena>,
    player: Res<Player>,
    mut director: ResMut<Director>,
    mut enemies: Query<(&mut Enemy, &mut Body)>,
    mut heard: Local<u32>,
) {
    let shots = player.arsenal.shots;
    let quiet = player.arsenal.gun().frame == crate::weapons::Frame::Arbalest;
    let noise = shots > *heard && !quiet;
    *heard = shots;
    let mut cries = Vec::new();
    for (mut enemy, body) in &mut enemies {
        let Some(nap) = enemy.nap else {
            continue;
        };
        if enemy.dead {
            continue;
        }
        let sprung = nap == Nap::Closeted && arena.closet_open(body.pos);
        if nap == Nap::Closeted && !sprung {
            continue;
        }
        let (sight, hearing) = nap.senses();
        let distance = (player.pos - body.pos).xz().length();
        let level = (player.pos.y - body.pos.y).abs() < 8.0;
        let seen = time.is_poll()
            && player.alive()
            && !player.holds(Relic::Veil)
            && level
            && distance < sight
            && arena.line_of_sight(body.center(), player.eye());
        let due = match nap {
            Nap::Due(left) => {
                enemy.nap = Some(Nap::Due(left - DT));
                left <= DT
            }
            _ => false,
        };
        if sprung || due || seen || enemy.health < enemy.max_health || (noise && distance < hearing)
        {
            enemy.nap = None;
            enemy.roused = true;
            enemy.delay = 0.5;
            director.release(enemy.gate, []);
            // A called one says nothing; the rest rouse their neighbours.
            if !due {
                cries.push(body.center());
            }
        }
    }
    if cries.is_empty() {
        return;
    }
    for (mut enemy, body) in &mut enemies {
        if matches!(enemy.nap, Some(Nap::Asleep | Nap::Idle | Nap::Patrol))
            && cries.iter().any(|&cry| {
                cry.distance(body.center()) < CRY_RANGE && arena.line_of_sight(cry, body.center())
            })
        {
            enemy.nap = Some(Nap::Due(CRY_DELAY));
        }
    }
}

/// Where an enemy is and how much room it takes.
#[derive(Component, Clone, Debug)]
pub struct Body {
    pub pos: Vec3,
    pub previous_pos: Vec3,
    pub velocity: Vec3,
    pub yaw: f32,
    pub radius: f32,
    pub height: f32,
}

impl Body {
    pub fn new(species: Species, pos: Vec3) -> Self {
        let spec = species.spec();
        Self {
            pos,
            previous_pos: pos,
            velocity: Vec3::ZERO,
            yaw: 0.0,
            radius: spec.radius,
            height: spec.height,
        }
    }

    /// The middle of the body, where shots come from.
    pub fn center(&self) -> Vec3 {
        self.pos + Vec3::Y * (self.height * 0.5)
    }
}

/// One enemy's health and place in its attack cycle.
#[derive(Component, Clone, Debug)]
pub struct Enemy {
    pub species: Species,
    pub role: Role,
    pub traits: Traits,
    /// The encounter it belongs to, which lets it engage.
    pub gate: usize,
    pub health: f32,
    pub max_health: f32,
    pub state: AiState,
    pub attack: Attack,
    /// Seconds spent in the current state.
    pub timer: f32,
    /// Wind-up progress; advances only inside commit range.
    pub windup: f32,
    /// Locked at the start of execution.
    pub aim: Vec3,
    pub aim_point: Vec3,
    /// The current execution already hit, or fired its shots up to this count.
    pub spent: u32,
    /// Seconds before an idle enemy may engage.
    pub delay: f32,
    /// Anchor: where it holds, and how long the player has been away.
    pub post: Vec3,
    pub away: f32,
    pub attacks_made: u32,
    pub dead: bool,
    /// Seconds left of a pain flinch, which stalls movement and wind-up.
    pub flinch: f32,
    /// Seconds still alight, and what each bite of the flame takes.
    pub burn: f32,
    pub burn_damage: f32,
    /// Seconds since the flame last bit.
    pub burn_tick: f32,
    /// Seconds still slowed, and still taking extra damage.
    pub slow: f32,
    pub weak: f32,
    /// Its plate is gone for good, so it takes extra damage from then on.
    pub shed: bool,
    /// Spikes stuck in it.
    pub spikes: u32,
    /// Holes punched in it, waiting to be cashed.
    pub holes: u32,
    /// Breaths of frost taken towards freezing solid.
    pub chill: u32,
    /// Seconds it stays marked for a forking beam.
    pub marked: f32,
    /// Velocity from hits and blasts, decaying.
    pub knock: Vec3,
    /// Damage taken since the last flinch.
    pub wounded: f32,
    /// Still waiting on the ceiling.
    pub perched: bool,
    /// Unaware of the player until something stirs it.
    pub nap: Option<Nap>,
    /// It was woken, so it comes looking however far off the player is.
    pub roused: bool,
    /// Seconds it has had neither sight of the player nor a way there.
    pub lost: f32,
    /// Another monster it has turned on, and for how much longer.
    pub grudge: Option<(Entity, f32)>,
    /// What has been shot off it.
    pub limbs: limbs::Limbs,
    /// Which variety of its kind it is.
    pub strain: Option<Strain>,
    /// Ice or plate still to be broken.
    pub shell: f32,
    /// The parasite on its back.
    pub rider: Option<Rider>,
    /// It has already got up once.
    pub risen: bool,
    /// Seconds still behind another's shield, and still driven on.
    pub shielded: f32,
    pub haste: f32,
    /// A parasite making for a host.
    pub crawling: bool,
    /// How fast the war has made it.
    pub drive: f32,
    /// A ruler's four attacks, taken in turn.
    pub deck: Option<[Attack; 4]>,
    /// The share of a hit that gets through while a ruler's trick holds.
    pub guard: f32,
    /// Only its back is soft.
    pub rear: bool,
    /// It has taken to the air.
    pub aloft: bool,
    /// The one that took the player's gun.
    pub nemesis: bool,
    /// Stands guard for a ruler.
    pub keeper: bool,
    /// It barely pauses between attacks.
    pub hurry: bool,
}

impl Enemy {
    /// An idle enemy at full health holding the given spot.
    pub fn new(species: Species, gate: usize, pos: Vec3, delay: f32) -> Self {
        let spec = species.spec();
        Self {
            species,
            role: spec.role,
            traits: Traits::default(),
            gate,
            health: spec.health,
            max_health: spec.health,
            state: AiState::Idle,
            attack: Attack::Bite,
            timer: 0.0,
            windup: 0.0,
            aim: Vec3::Z,
            aim_point: pos,
            spent: 0,
            delay,
            post: pos,
            away: 0.0,
            attacks_made: 0,
            dead: false,
            flinch: 0.0,
            burn: 0.0,
            burn_damage: 0.0,
            burn_tick: 0.0,
            slow: 0.0,
            weak: 0.0,
            shed: false,
            spikes: 0,
            holes: 0,
            chill: 0,
            marked: 0.0,
            knock: Vec3::ZERO,
            wounded: 0.0,
            perched: spec.movement == Movement::Perch,
            nap: None,
            roused: false,
            lost: 0.0,
            grudge: None,
            limbs: limbs::Limbs::default(),
            strain: None,
            shell: 0.0,
            rider: None,
            risen: false,
            shielded: 0.0,
            haste: 0.0,
            crawling: false,
            drive: 1.0,
            deck: None,
            guard: 1.0,
            rear: false,
            aloft: false,
            keeper: false,
            nemesis: false,
            hurry: false,
        }
    }

    /// Adds elite traits and the health that goes with them.
    pub fn elite(mut self, traits: Traits) -> Self {
        self.traits = traits;
        if traits.is_elite() {
            // On top of whatever has already scaled it.
            self.max_health *= 1.5;
            self.health = self.max_health;
            self.shell = self.max_health * self.strain.map_or(0.0, Strain::shell);
        }
        self
    }

    /// Makes it one of a strain, with the shell that goes with it.
    pub fn strained(mut self, strain: Option<Strain>) -> Self {
        self.strain = strain;
        self.shell = self.max_health * strain.map_or(0.0, Strain::shell);
        self
    }

    /// A parasite takes hold.
    pub fn ridden(&mut self, rider: Rider, body: &mut Body) {
        self.rider = Some(rider);
        match rider {
            Rider::Swellworm => {
                self.max_health *= 1.6;
                self.health *= 1.6;
                body.radius *= 1.2;
                body.height *= 1.2;
            }
            Rider::Splitlouse => {
                self.max_health *= 0.5;
                self.health = self.health.min(self.max_health);
            }
            Rider::Skullcap | Rider::Spinegraft => {}
        }
    }

    /// Whether it is past half dead and wild with it.
    pub fn frenzied(&self) -> bool {
        self.strain == Some(Strain::Frenzied) && self.health < self.max_health * 0.5
    }

    /// Switches to a phase and restarts its clock.
    pub fn enter(&mut self, state: AiState) {
        self.state = state;
        self.timer = 0.0;
        if state == AiState::Approach {
            self.windup = 0.0;
        }
        if state == AiState::Execution {
            self.spent = 0;
        }
    }

    /// Hurt by another monster, which it then goes for. Never a killing blow:
    /// only the player finishes anything off.
    pub fn maul(&mut self, by: Entity, amount: f32) {
        if self.dead {
            return;
        }
        self.health = (self.health - amount).max(1.0);
        self.grudge = Some((by, GRUDGE));
    }

    /// A bash or shove. Anchors cannot be interrupted; Duelists and Supports
    /// only while winding up. An interrupted attack still pays its recovery.
    /// It also breaks a ward.
    pub fn stagger(&mut self) {
        self.traits = self.traits.without(Trait::Warded);
        let interruptible = match self.role {
            Role::Fodder => self.state != AiState::Recovery,
            Role::Duelist | Role::Support => self.state == AiState::Approach,
            Role::Anchor => false,
        };
        if interruptible {
            self.enter(AiState::Recovery);
        }
    }

    /// Cancels a wind-up whatever the role, except for a boss.
    pub fn silence(&mut self) {
        if self.state == AiState::Approach && !self.species.is_boss() {
            self.enter(AiState::Recovery);
        }
    }

    /// Takes a hit's push and, past the species' threshold, flinches.
    fn react(&mut self, hit: &Hit, amount: f32) {
        let spec = self.species.spec();
        self.knock +=
            Vec3::new(hit.dir.x, 0.0, hit.dir.z).normalize_or_zero() * hit.force / spec.mass;
        self.wounded += amount;
        if self.wounded >= spec.flinch_at {
            self.wounded = 0.0;
            self.flinch = self.flinch.max(spec.flinch);
        }
    }

    /// Fraction of the current phase that has elapsed, for telegraphs.
    pub fn progress(&self) -> f32 {
        let spec = self.attack.spec();
        let (value, total) = match self.state {
            AiState::Approach => (self.windup, spec.windup),
            AiState::Execution => (self.timer, spec.execute),
            AiState::Recovery => (self.timer, spec.recovery),
            AiState::Cooldown => (self.timer, self.species.spec().cooldown),
            AiState::Idle => (0.0, 1.0),
        };
        (value / total).clamp(0.0, 1.0)
    }

    /// How far through a boss fight this is: 0, 1 or 2.
    pub fn stage(&self) -> u32 {
        let left = self.health / self.max_health;
        if left > 0.66 {
            0
        } else if left > 0.33 {
            1
        } else {
            2
        }
    }

    /// What is left to do once the arm an attack needs has been shot off.
    fn with_what_is_left(&self, attack: Attack) -> Attack {
        use Attack as A;
        if limbs::Build::of(self.species) != limbs::Build::Upright {
            return attack;
        }
        // The right arm shoots and the left one strikes.
        let gun = !self.limbs.lost(limbs::Part::ArmR);
        let blade = !self.limbs.lost(limbs::Part::ArmL);
        let trooper = self.species == Species::Warden;
        match attack {
            A::Bolt | A::Snipe | A::Hook if !gun && trooper && blade => A::Lunge,
            A::Lunge if !blade && trooper && gun => A::Bolt,
            A::Bolt | A::Snipe | A::Hook if !gun => A::Charge,
            A::Lunge | A::Slam if !blade => A::Charge,
            A::Shockwave | A::Barrage if !gun && !blade => A::Charge,
            other => other,
        }
    }

    /// With nothing to raise, a gravecaller holds back rather than walking up
    /// to strike.
    fn holds_back(&self, attack: Attack, distance: f32) -> bool {
        self.species == Species::Gravecaller
            && attack != Attack::Raise
            && distance > attack.spec().commit_range
    }

    /// Picks the attack that suits the species at this distance.
    fn choose_attack(&self, distance: f32, corpses: bool) -> Attack {
        use Attack as A;
        let turn = self.attacks_made;
        if self.rider == Some(Rider::Spinegraft) && turn % 2 == 1 {
            return A::Bolt;
        }
        if let Some(deck) = self.deck {
            let at = turn as usize % deck.len();
            // The next card that reaches, or failing that the next card.
            return (0..deck.len())
                .map(|i| deck[(at + i) % deck.len()])
                .find(|&a| (corpses || a != A::Raise) && distance <= a.spec().commit_range)
                .unwrap_or_else(|| {
                    let skip = usize::from(!corpses && deck[at] == A::Raise);
                    deck[(at + skip) % deck.len()]
                });
        }
        match self.species {
            Species::Gnasher | Species::Skitter | Species::Creeper => A::Bite,
            Species::Retcher => A::Spit,
            Species::Warden if distance < A::Lunge.spec().commit_range => A::Lunge,
            Species::Warden => A::Bolt,
            Species::Hulk if distance < A::Shockwave.spec().commit_range => A::Shockwave,
            Species::Hulk if turn % 3 == 2 => A::Shockwave,
            Species::Hulk => A::Barrage,
            Species::Bloater => A::Burst,
            Species::Shrike => A::Glob,
            Species::Tether if distance < A::Lunge.spec().commit_range => A::Lunge,
            Species::Tether => A::Hook,
            Species::Sightline => A::Snipe,
            Species::Bulwark => A::Slam,
            Species::Stitcher if corpses => A::Raise,
            Species::Stitcher => A::Spit,
            Species::Nest => A::Hatch,
            // Bosses work through a fixed deck, so their rhythm can be learnt.
            Species::FurnaceTitan => {
                [A::Barrage, A::Charge, A::Shockwave, A::Volley][turn as usize % 4]
            }
            Species::DrownedEngine => {
                [A::Volley, A::Barrage, A::Volley, A::Hatch, A::Shockwave][turn as usize % 5]
            }
            Species::MotherStitch if corpses && turn.is_multiple_of(2) => A::Raise,
            Species::MotherStitch => [A::Volley, A::Hatch, A::Barrage][turn as usize % 3],
            Species::Bellkeeper => {
                [A::Shockwave, A::Snipe, A::Volley, A::Shockwave, A::Barrage][turn as usize % 5]
            }
            other => {
                let [far, near] = other.spec().moves;
                if distance < near.spec().commit_range || (far == A::Raise && !corpses) {
                    near
                } else {
                    far
                }
            }
        }
    }
}

/// One blow against an enemy.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub amount: f32,
    /// Where it struck.
    pub at: Vec3,
    /// The way it was travelling.
    pub dir: Vec3,
    /// Knockback speed against a Fodder-sized body.
    pub force: f32,
    /// Blasts tear bodies apart more readily.
    pub explosive: bool,
}

/// Everything a kill touches besides the enemy itself.
pub struct Spoils<'a, 'w> {
    pub player: &'a mut Player,
    pub stats: &'a mut Stats,
    pub events: &'a mut MessageWriter<'w, SimEvent>,
}

/// How much of a blow gets through shields, plate and wards.
fn soak(enemy: &Enemy, body: &Body, hit: &Hit) -> f32 {
    if enemy.traits.has(Trait::Warded) {
        return 0.0;
    }
    let mut amount = hit.amount * enemy.guard;
    if enemy.rear && !hit.explosive {
        let forward = Quat::from_rotation_y(body.yaw) * Vec3::NEG_Z;
        if forward.dot(hit.dir.with_y(0.0).normalize_or_zero()) < -0.3 {
            amount *= 0.4;
        }
    }
    if enemy.shielded > 0.0 {
        amount *= 0.5;
    }
    if enemy.weak > 0.0 || enemy.shed {
        amount *= 1.25;
    }
    if enemy.species == Species::Bulwark && !hit.explosive {
        let forward = Quat::from_rotation_y(body.yaw) * Vec3::NEG_Z;
        if forward.dot(hit.dir.with_y(0.0).normalize_or_zero()) < -0.45 {
            amount *= 0.1;
        }
    }
    if enemy.traits.has(Trait::Plated) && !hit.explosive {
        amount *= 0.65;
    }
    amount
}

/// Applies damage and, on the killing blow, the kill heal and chain.
pub fn damage(
    commands: &mut Commands,
    entity: Entity,
    enemy: &mut Enemy,
    body: &Body,
    hit: Hit,
    spoils: Spoils,
) {
    if enemy.dead {
        return;
    }
    let Spoils {
        player,
        stats,
        events,
    } = spoils;
    // A blast tears a ward off but does no harm through it.
    let amount = soak(enemy, body, &hit);
    if hit.explosive {
        enemy.traits = enemy.traits.without(Trait::Warded);
    }
    // Ice shatters under anything heavy; plate only wears down.
    let mut amount = amount;
    if enemy.shell > 0.0 && amount > 0.0 {
        let rimed = enemy.strain == Some(Strain::Rimed);
        if rimed && (hit.explosive || amount >= 40.0) {
            enemy.shell = 0.0;
            events.write(SimEvent::Reaction {
                pos: hit.at,
                name: "SHATTER",
            });
        } else {
            enemy.shell = (enemy.shell - amount).max(0.0);
            amount *= 0.3;
        }
    }
    enemy.health -= amount;
    enemy.react(&hit, amount);
    events.write(SimEvent::EnemyHit {
        entity,
        species: enemy.species,
        pos: hit.at,
        dir: hit.dir,
        damage: amount,
    });
    // Blasts rip at whatever they reach twice as hard.
    let tearing = amount * if hit.explosive { 2.0 } else { 1.0 };
    // An area blast reports the middle of the body, which names no part.
    let part = if hit.explosive && hit.at.distance_squared(body.center()) < 1e-4 {
        limbs::blasted(enemy.species, body, hit.dir)
    } else {
        limbs::struck(enemy.species, body, hit.at)
    };
    if let Some(part) = part
        && tearing > 0.0
        && enemy.limbs.wear(part, tearing, enemy.max_health)
    {
        events.write(SimEvent::PartLost {
            entity,
            species: enemy.species,
            part,
            pos: hit.at,
            dir: hit.dir,
        });
        if part == limbs::Part::Head {
            enemy.health = enemy.health.min(0.0);
        }
    }
    if enemy.health > 0.0 {
        return;
    }
    // A skullcap stands its host up once more.
    if enemy.rider == Some(Rider::Skullcap) && !enemy.risen {
        enemy.risen = true;
        enemy.health = enemy.max_health * 0.4;
        return;
    }
    enemy.dead = true;
    commands.entity(entity).despawn();
    let spec = enemy.species.spec();
    let gib =
        -enemy.health >= spec.gib_at || (hit.explosive && -enemy.health >= spec.gib_at * 0.25);
    events.write(SimEvent::EnemyKilled {
        entity,
        species: enemy.species,
        pos: body.pos,
        dir: hit.dir,
        gib,
    });
    leave_behind(commands, enemy, body, gib);
    let bonus = if enemy.traits.is_elite() { 2.0 } else { 1.0 };
    let mend = Rules::factor(player.rules.mend);
    let mend = if player.curse() == Some(Curse::Glutton) {
        0.0
    } else {
        mend
    };
    let amount = player.vitals.heal(spec.heal * bonus * mend);
    events.write(SimEvent::Healed {
        amount,
        burst: enemy.role != Role::Fodder,
    });
    player.rush = crate::tuning::player::RUSH_TIME * Rules::factor(player.rules.rush);
    stats.kills += 1;
    player.arsenal.crucible = (player.arsenal.crucible + 1).min(CRUCIBLE_CHARGE);
}

/// What a death leaves in the world: a corpse, and whatever a trait does.
fn leave_behind(commands: &mut Commands, enemy: &Enemy, body: &Body, gib: bool) {
    let (pos, centre, gate, traits) = (body.pos, body.center(), enemy.gate, enemy.traits);
    let species = enemy.species;
    let corpse = (!gib && species != Species::Nest).then_some(Corpse {
        pos,
        radius: body.radius,
        species,
        raisable: species.role() != Role::Anchor && species != Species::Skitter,
        age: 0.0,
    });
    let bursts = matches!(species, Species::Bloater | Species::Gasbag);
    let (strain, risen) = (enemy.strain, enemy.risen);
    let linked = species.spec().aura == Aura::Link;
    commands.queue(move |world: &mut World| {
        if let Some(corpse) = corpse
            && let Some(mut corpses) = world.get_resource_mut::<Corpses>()
        {
            corpses.0.push(corpse);
        }
        if (bursts || traits.has(Trait::Volatile))
            && let Some(mut blasts) = world.get_resource_mut::<Blasts>()
        {
            blasts.0.push(Blast {
                at: centre,
                radius: BURST_RADIUS,
                damage: 60.0,
                hurts: Some(Attack::Burst.cause()),
            });
        }
        // What it leaves burning lies on the floor, even under a flier.
        let ground = world
            .get_resource::<Arena>()
            .map_or(pos, |arena| pos.with_y(arena.floor_at(pos)));
        if traits.has(Trait::SlagBlooded) {
            world.spawn(Hazard {
                pos: ground,
                radius: 1.8,
                arming: 0.5,
                life: 5.0,
                dps: 10.0,
                kind: HazardKind::Sulfur,
                cause: "BURNING BLOOD",
            });
        }
        let foul = match strain {
            Some(Strain::Rotten) => Some((2.6, 5.0, "ROTTEN GAS")),
            Some(Strain::Scorched) => Some((1.6, 3.0, "SCORCHED EARTH")),
            _ => None,
        };
        if let Some((radius, life, cause)) = foul {
            world.spawn(Hazard {
                pos: ground,
                radius,
                arming: 0.5,
                life,
                dps: 10.0,
                kind: HazardKind::Sulfur,
                cause,
            });
        }
        // The rider crawls off the body to find another.
        if risen {
            summon(world, Species::Skullcap, gate, pos);
        }
        if linked {
            let mut others = world.query::<(&mut Enemy, &Body)>();
            for (mut other, body) in others.iter_mut(world) {
                if body.pos.distance(pos) < Aura::Link.reach() {
                    other.flinch = other.flinch.max(1.5);
                }
            }
        }
        if traits.has(Trait::Splitting) {
            for x in [-0.7, 0.7] {
                summon(world, Species::Skitter, gate, pos + Vec3::X * x);
            }
        }
    });
}

/// Puts a new enemy into a running fight.
pub fn summon(world: &mut World, species: Species, gate: usize, mut pos: Vec3) -> Entity {
    // Nothing is ever called up inside a ledge or a stair.
    if let Some(arena) = world.get_resource::<Arena>() {
        pos.y = pos.y.max(arena.floor_at(pos + Vec3::Y * CLIMB));
    }
    let entity = world
        .spawn((Enemy::new(species, gate, pos, 0.4), Body::new(species, pos)))
        .id();
    world.write_message(SimEvent::EnemySpawned {
        entity,
        species,
        pos,
    });
    entity
}

/// How far above a spot a summoned monster looks for the floor to stand on.
const CLIMB: f32 = 3.5;
/// Preferred distance band of a strafing Duelist.
const DUELIST_BAND: (f32, f32) = (9.0, 15.0);
const ANCHOR_PATIENCE: f32 = 8.0;
const HOVER: f32 = 2.6;
/// Creepers let go once the player is this close.
const DROP_RANGE: f32 = 7.0;
/// Most corpses remembered.
const CORPSES: usize = 32;
const RAISE_RANGE: f32 = 12.0;
const PERCH_HEIGHT: f32 = 5.0;
/// Radians a second a Bulwark can turn.
const BULWARK_TURN: f32 = 1.4;
/// Pack leaders speed up fodder within this range.
const PACK_RANGE: f32 = 9.0;

/// Whether a species fights from range, and so wants height over its mark.
pub fn shoots(species: Species) -> bool {
    let probe = Enemy::new(species, 0, Vec3::ZERO, 0.0);
    !species.is_boss() && probe.choose_attack(14.0, false).spec().commit_range >= 14.0
}

/// Runs every enemy's state machine and moves it.
pub fn think(
    mut commands: Commands,
    time: Res<SimTime>,
    arena: Res<Arena>,
    director: Res<Director>,
    mut player: ResMut<Player>,
    mut nav: ResMut<NavField>,
    mut rng: ResMut<SimRng>,
    mut corpses: ResMut<Corpses>,
    mut enemies: Query<(Entity, &mut Enemy, &mut Body)>,
    mut events: MessageWriter<SimEvent>,
) {
    let poll = time.is_poll();
    // The routes are only worked out while something awake may follow them.
    if poll && enemies.iter().any(|(_, e, _)| !e.dead && e.nap.is_none()) {
        nav.update(player.pos);
    }

    let extra = corpses.0.len().saturating_sub(CORPSES);
    corpses.0.drain(..extra);
    let leaders: Vec<Vec3> = enemies
        .iter()
        .filter(|(_, e, _)| !e.dead && e.traits.has(Trait::PackLeader))
        .map(|(_, _, b)| b.pos)
        .collect();

    // Where everyone stands, for those who have turned on each other.
    let standing: Vec<(Entity, Vec3, f32)> = enemies
        .iter()
        .filter(|(_, e, _)| !e.dead)
        .map(|(entity, _, b)| (entity, b.pos, b.height))
        .collect();
    let mut mauled = Vec::new();

    for (entity, mut enemy, mut body) in &mut enemies {
        if enemy.species == Species::Keystone {
            continue;
        }
        if enemy.dead {
            continue;
        }
        enemy.shielded = (enemy.shielded - DT).max(0.0);
        enemy.haste = (enemy.haste - DT).max(0.0);
        // A parasite on its way to a host is moved elsewhere.
        if enemy.crawling {
            continue;
        }
        let spec = enemy.species.spec();
        if let Some(nap) = enemy.nap {
            pace(&arena, &time, entity, &enemy, &mut body, nap);
            continue;
        }
        enemy.grudge = enemy.grudge.and_then(|(foe, left)| {
            let alive = standing.iter().any(|&(e, ..)| e == foe);
            (alive && left > DT).then_some((foe, left - DT))
        });
        let foe = enemy
            .grudge
            .and_then(|(foe, _)| standing.iter().find(|&&(e, ..)| e == foe).copied());
        // What it is after: the player, unless something else has its blood up.
        let (goal, goal_middle) = match foe {
            Some((_, pos, height)) => (pos, pos + Vec3::Y * (height * 0.5)),
            None => (player.pos, player.center()),
        };
        let to_player = (goal - body.pos) * Vec3::new(1.0, 0.0, 1.0);
        let distance = to_player.length();
        let toward = to_player.normalize_or_zero();
        body.previous_pos = body.pos;
        let mut wish = Vec3::ZERO;
        let mut speed = spec.speed * enemy.limbs.pace() * enemy.drive;
        if enemy.slow > 0.0 {
            speed *= 0.5;
        }
        if enemy.traits.has(Trait::Swift) {
            speed *= 1.35;
        }
        if enemy.haste > 0.0 {
            speed *= 1.35;
        }
        if enemy.frenzied() {
            speed *= 1.5;
        }
        if enemy.role == Role::Fodder && leaders.iter().any(|l| l.distance(body.pos) < PACK_RANGE) {
            speed *= 1.25;
        }
        if arena.water_depth(body.pos) > crate::tuning::water::WADE {
            speed *= crate::tuning::water::WADE_PACE;
        }
        if enemy.perched {
            // It hangs until the player comes under it, or something hits it.
            if director.gate_open(enemy.gate)
                && (distance < DROP_RANGE || enemy.health < enemy.max_health)
            {
                enemy.perched = false;
                enemy.delay = 0.35;
            } else {
                body.pos.y =
                    (arena.floor_at(body.pos) + PERCH_HEIGHT).min(arena.tile(body.pos).ceil - 1.0);
                body.previous_pos = body.pos;
            }
            continue;
        }
        // Pain stalls an enemy that has not committed yet; a committed attack
        // and its recovery play out regardless.
        enemy.flinch = (enemy.flinch - DT).max(0.0);
        let stunned =
            enemy.flinch > 0.0 && matches!(enemy.state, AiState::Idle | AiState::Approach);
        if !stunned {
            enemy.timer += DT;
        }

        // Fallen somewhere it cannot climb out of, and out of sight: it goes
        // back to where it stood, so that a room can always be cleared.
        if poll && enemy.roused && spec.movement == Movement::Walk {
            let stranded = nav.direction(body.pos).is_none()
                && distance > 3.0
                && !arena.line_of_sight(body.center(), player.eye());
            enemy.lost = if stranded {
                enemy.lost + POLL_EVERY as f32 * DT
            } else {
                0.0
            };
            if enemy.lost > STRANDED {
                enemy.lost = 0.0;
                body.pos = enemy.post;
                body.previous_pos = body.pos;
                body.velocity = Vec3::ZERO;
            }
        }

        // Sliding into Fodder breaks its attack.
        if enemy.role == Role::Fodder
            && player.slide > 0.0
            && distance < body.radius + pt::RADIUS + 0.8
            && matches!(enemy.state, AiState::Approach | AiState::Execution)
        {
            enemy.stagger();
        }

        match enemy.state {
            _ if stunned => {}
            AiState::Idle => {
                enemy.delay = (enemy.delay - DT).max(0.0);
                let engaged = foe.is_some()
                    || director.gate_open(enemy.gate) && (enemy.roused || distance < spec.detect);
                match enemy.role {
                    Role::Duelist | Role::Support if engaged => {
                        // Orbit, correcting toward the preferred band.
                        let side =
                            if (entity.index_u32() + time.tick as u32 / 150).is_multiple_of(2) {
                                1.0
                            } else {
                                -1.0
                            };
                        let radial = if distance < DUELIST_BAND.0 || enemy.role == Role::Support {
                            -toward
                        } else if distance > DUELIST_BAND.1 {
                            toward
                        } else {
                            Vec3::ZERO
                        };
                        wish = (toward.cross(Vec3::Y) * side + radial).normalize_or_zero();
                    }
                    Role::Anchor if spec.movement == Movement::Walk => {
                        if distance > spec.detect {
                            enemy.away += DT;
                        } else {
                            enemy.away = 0.0;
                        }
                        if enemy.away > ANCHOR_PATIENCE {
                            enemy.away = 0.0;
                            if let Some(post) = arena.anchor_posts.iter().min_by(|a, b| {
                                a.distance(player.pos).total_cmp(&b.distance(player.pos))
                            }) {
                                enemy.post = *post;
                            }
                        }
                        let home = (enemy.post - body.pos) * Vec3::new(1.0, 0.0, 1.0);
                        if home.length() > 0.3 {
                            wish = home.normalize_or_zero();
                        }
                    }
                    _ => {}
                }
                // With nothing in sight, an engaged one goes to find it.
                if engaged
                    && spec.movement != Movement::Rooted
                    && enemy.role != Role::Support
                    && !arena.line_of_sight(body.center(), goal_middle)
                {
                    wish = nav.direction_for(body.pos, body.radius).unwrap_or(wish);
                }
                if poll
                    && engaged
                    // Those who help the others only strike what comes close.
                    && (spec.aura == Aura::None || distance < 5.0)
                    && player.alive()
                    && !player.holds(Relic::Veil)
                    && enemy.delay <= 0.0
                    && (!spec.needs_sight || arena.line_of_sight(body.center(), goal_middle))
                {
                    enemy.attack = enemy.with_what_is_left(enemy.choose_attack(
                        distance,
                        corpse_near(&arena, &corpses, body.pos).is_some(),
                    ));
                    if !enemy.holds_back(enemy.attack, distance) {
                        enemy.enter(AiState::Approach);
                    }
                }
            }
            AiState::Approach => {
                // Until the wind-up starts, the attack follows the distance.
                if poll && enemy.windup <= 0.0 {
                    enemy.attack = enemy.with_what_is_left(enemy.choose_attack(
                        distance,
                        corpse_near(&arena, &corpses, body.pos).is_some(),
                    ));
                }
                let attack = enemy.attack.spec();
                if !director.gate_open(enemy.gate)
                    || (enemy.windup <= 0.0 && enemy.holds_back(enemy.attack, distance))
                {
                    enemy.enter(AiState::Idle);
                } else if enemy.windup > 0.0
                    || distance <= attack.commit_range
                        && (!spec.needs_sight || arena.line_of_sight(body.center(), goal_middle))
                {
                    if enemy.windup <= 0.0 {
                        events.write(SimEvent::EnemyWindup {
                            entity,
                            species: enemy.species,
                            attack: enemy.attack,
                            pos: body.center(),
                        });
                    }
                    enemy.windup += DT;
                    if matches!(enemy.attack, Attack::Bolt | Attack::Snipe)
                        && distance < DUELIST_BAND.0
                    {
                        wish = -toward;
                        speed *= 0.4;
                    }
                    // A sniper's aim stops following shortly before it fires.
                    let locked =
                        enemy.attack == Attack::Snipe && enemy.windup > attack.windup - SNIPE_LOCK;
                    if enemy.attack == Attack::Snipe && !locked {
                        enemy.aim = (goal_middle - body.center()).normalize_or(Vec3::Z);
                    }
                    if enemy.windup >= attack.windup {
                        let origin = body.center();
                        if enemy.attack != Attack::Snipe {
                            enemy.aim = (goal_middle - origin).normalize_or(Vec3::Z);
                        }
                        enemy.aim_point = goal;
                        enemy.attacks_made += 1;
                        enemy.enter(AiState::Execution);
                        // Fodder pounces.
                        if enemy.attack == Attack::Bite {
                            body.velocity.y = 4.6;
                        }
                        events.write(SimEvent::EnemyExecute {
                            entity,
                            species: enemy.species,
                            attack: enemy.attack,
                            pos: origin,
                        });
                    }
                } else {
                    // A straight run needs room for the whole body, or it
                    // snags on corners and crates the eye sees past.
                    wish = if room_to_run(&arena, &body, goal) {
                        toward
                    } else {
                        // With no way round, wait rather than grind into a wall.
                        // The routes lead to the player alone.
                        nav.direction_for(body.pos, body.radius)
                            .filter(|_| foe.is_none())
                            .unwrap_or(if distance < 6.0 { toward } else { Vec3::ZERO })
                    };
                }
            }
            AiState::Execution => {
                let attack = enemy.attack.spec();
                execute(
                    &mut commands,
                    Scene {
                        arena: &arena,
                        player: &mut player,
                        rng: &mut rng,
                        corpses: &mut corpses,
                        events: &mut events,
                    },
                    entity,
                    &mut enemy,
                    &mut body,
                    &mut wish,
                    &mut speed,
                );
                // A rush or a bite lands on a monster it was meant for.
                if matches!(
                    enemy.attack,
                    Attack::Bite | Attack::Lunge | Attack::Charge | Attack::Leap
                ) && enemy.spent == 0
                    && let Some((target, pos, _)) = foe
                    && pos.distance(body.pos) < body.radius + 1.0
                {
                    enemy.spent = 1;
                    mauled.push((target, entity, attack.damage));
                }
                if enemy.timer >= attack.execute {
                    enemy.enter(AiState::Recovery);
                }
            }
            AiState::Recovery => {
                if enemy.timer >= enemy.attack.spec().recovery {
                    enemy.enter(AiState::Cooldown);
                }
            }
            AiState::Cooldown => {
                // Bosses press harder as they are worn down.
                let haste = if enemy.species.is_boss() {
                    1.0 - 0.3 * enemy.stage() as f32
                } else {
                    1.0
                };
                let haste = if enemy.frenzied() { 0.5 } else { haste };
                let haste = if enemy.hurry { 0.4 } else { haste };
                if enemy.timer >= spec.cooldown * haste {
                    enemy.enter(AiState::Idle);
                }
            }
        }

        // Face the target except while committed to a locked trajectory.
        match enemy.state {
            AiState::Idle | AiState::Approach | AiState::Cooldown if toward != Vec3::ZERO => {
                let facing = f32::atan2(-toward.x, -toward.z);
                // A shield is heavy to swing round, so it can be flanked.
                body.yaw = if enemy.species == Species::Bulwark || enemy.rear {
                    let turn = (facing - body.yaw + PI).rem_euclid(TAU) - PI;
                    body.yaw + turn.clamp(-BULWARK_TURN * DT, BULWARK_TURN * DT)
                } else {
                    facing
                };
            }
            AiState::Execution => body.yaw = f32::atan2(-enemy.aim.x, -enemy.aim.z),
            _ => {}
        }

        // A shooter holding high ground keeps it while it can see its mark.
        if body.pos.y - player.pos.y > 1.2
            && enemy.state != AiState::Execution
            && shoots(enemy.species)
            && arena.line_of_sight(body.center(), goal_middle)
        {
            wish = Vec3::ZERO;
        }
        let body = &mut *body;
        body.velocity.x = wish.x * speed + enemy.knock.x;
        body.velocity.z = wish.z * speed + enemy.knock.z;
        enemy.knock *= 1.0 - 9.0 * DT;
        // A leap is a real jump, even for what flies.
        let leaping = enemy.state == AiState::Execution && enemy.attack == Attack::Leap;
        if (spec.movement == Movement::Hover || enemy.aloft) && !leaping {
            // A swooping one comes down to where it can bite.
            let swoop = enemy.state == AiState::Execution
                && matches!(enemy.attack, Attack::Bite | Attack::Lunge | Attack::Charge);
            let height = if swoop { 0.4 } else { HOVER };
            let target = arena.floor_at(body.pos) + height;
            body.velocity.y = (target - body.pos.y) * 4.0;
        } else {
            body.velocity.y -= pt::GRAVITY * DT;
        }
        let moved = move_body(
            &arena,
            &mut body.pos,
            &mut body.velocity,
            body.radius,
            body.height,
            DT,
        );
        // Deterministic sidestep around corners.
        if moved.blocked && wish != Vec3::ZERO && enemy.state != AiState::Execution {
            let side = if entity.index_u32().is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            body.pos += wish.cross(Vec3::Y) * side * speed * DT * 0.5;
        }
        let (low, high) = (arena.min + body.radius, arena.max - body.radius);
        body.pos.x = body.pos.x.clamp(low.x, high.x);
        body.pos.z = body.pos.z.clamp(low.y, high.y);
    }
    for (target, by, amount) in mauled {
        if let Ok((_, mut enemy, _)) = enemies.get_mut(target) {
            enemy.maul(by, amount);
        }
    }
}

/// A monster that has not noticed anything: still, or walking its beat.
fn pace(arena: &Arena, time: &SimTime, entity: Entity, enemy: &Enemy, body: &mut Body, nap: Nap) {
    body.previous_pos = body.pos;
    if nap != Nap::Patrol {
        return;
    }
    let spec = enemy.species.spec();
    let turn = time.tick as f32 * DT * 0.4 + entity.index_u32() as f32;
    let beat = enemy.post + Vec3::new(turn.cos(), 0.0, turn.sin()) * 2.0;
    let wish = ((beat - body.pos) * Vec3::new(1.0, 0.0, 1.0)).normalize_or_zero();
    body.velocity.x = wish.x * spec.speed * 0.3;
    body.velocity.z = wish.z * spec.speed * 0.3;
    body.velocity.y -= pt::GRAVITY * DT;
    body.yaw = f32::atan2(-wish.x, -wish.z);
    move_body(
        arena,
        &mut body.pos,
        &mut body.velocity,
        body.radius,
        body.height,
        DT,
    );
}

/// Whether a body could walk straight to a spot without catching a shoulder.
fn room_to_run(arena: &Arena, body: &Body, to: Vec3) -> bool {
    let along = ((to - body.pos) * Vec3::new(1.0, 0.0, 1.0)).normalize_or_zero();
    let side = along.cross(Vec3::Y) * body.radius;
    let knee = Vec3::Y * 0.6;
    [side, -side]
        .into_iter()
        .all(|off| arena.line_of_sight(body.pos + off + knee, to + off + knee))
}

/// What an attack can reach and change besides the attacker.
struct Scene<'a, 'w> {
    arena: &'a Arena,
    player: &'a mut Player,
    rng: &'a mut SimRng,
    corpses: &'a mut Corpses,
    events: &'a mut MessageWriter<'w, SimEvent>,
}

/// A corpse close enough and in sight to be raised.
fn corpse_near(arena: &Arena, corpses: &Corpses, from: Vec3) -> Option<usize> {
    let eye = from + Vec3::Y;
    corpses.0.iter().position(|corpse| {
        let c = corpse.pos;
        if !corpse.raisable {
            return false;
        }
        c.distance(from) < RAISE_RANGE && arena.line_of_sight(eye, c + Vec3::Y * 0.5)
    })
}

/// Carries out the committed attack.
fn execute(
    commands: &mut Commands,
    scene: Scene,
    entity: Entity,
    enemy: &mut Enemy,
    body: &mut Body,
    wish: &mut Vec3,
    speed: &mut f32,
) {
    let Scene {
        arena,
        player,
        rng,
        corpses,
        events,
    } = scene;
    let spec = enemy.attack.spec();
    let origin = body.center();
    let attack = enemy.attack;
    let bolt = |velocity: Vec3, damage: f32| Bolt {
        owner: Some(entity),
        pos: origin,
        previous_pos: origin,
        velocity,
        damage,
        attack,
        life: 3.0,
    };
    let first = enemy.spent == 0;
    match enemy.attack {
        Attack::Bite | Attack::Lunge | Attack::Charge => {
            *wish = (enemy.aim * Vec3::new(1.0, 0.0, 1.0)).normalize_or_zero();
            *speed = match enemy.attack {
                Attack::Bite => 11.0,
                Attack::Charge => 14.0,
                _ => 18.0,
            } * enemy.limbs.pace();
            let reach = body_aabb(body.pos, body.radius + 0.35, body.height);
            let target = body_aabb(player.pos, pt::RADIUS, player.height);
            use bevy::shape::IntersectsVolume;
            if enemy.spent == 0 && reach.intersects(&target) {
                enemy.spent = 1;
                events.write(SimEvent::Hurt { from: body.pos });
                player.hurt(spec.damage, attack.cause(), events);
                if enemy.traits.has(Trait::Leech) {
                    enemy.health = (enemy.health + 30.0).min(enemy.max_health);
                }
            }
        }
        Attack::Spit => {
            let shots = 3;
            if enemy.spent < shots
                && enemy.timer >= enemy.spent as f32 * spec.execute / shots as f32
            {
                enemy.spent += 1;
                let jitter = Vec3::new(rng.0.f32() - 0.5, rng.0.f32() - 0.5, rng.0.f32() - 0.5);
                commands.spawn(bolt(
                    (enemy.aim + jitter * 0.16).normalize_or_zero() * 16.0,
                    spec.damage,
                ));
            }
        }
        Attack::Bolt if first => {
            commands.spawn(bolt(enemy.aim * 30.0, spec.damage));
        }
        Attack::Snipe if first => {
            commands.spawn(bolt(enemy.aim * 90.0, spec.damage));
        }
        Attack::Glob if first => {
            // Slow enough to step around.
            commands.spawn(bolt(enemy.aim * 9.0, spec.damage));
        }
        Attack::Volley => {
            let waves = 3;
            if enemy.spent < waves
                && enemy.timer >= enemy.spent as f32 * spec.execute / waves as f32
            {
                let shift = 0.08 * enemy.spent as f32;
                enemy.spent += 1;
                for i in -3..=3 {
                    let turn = Quat::from_rotation_y(i as f32 * 0.16 + shift - 0.08);
                    commands.spawn(bolt(turn * enemy.aim * 18.0, spec.damage));
                }
            }
        }
        Attack::Hook if first => {
            if arena.line_of_sight(origin, player.center()) {
                let pull = (body.pos - player.pos).with_y(0.0);
                player.velocity = pull.normalize_or_zero() * (pull.length() * 2.2).min(22.0);
                player.velocity.y = 5.0;
                player.grounded = false;
                events.write(SimEvent::Hurt { from: body.pos });
                events.write(SimEvent::Hooked { from: origin });
                player.hurt(spec.damage, attack.cause(), events);
            }
        }
        Attack::Burst if first => {
            // The body is spent in the blast.
            enemy.dead = true;
            commands.entity(entity).despawn();
            events.write(SimEvent::EnemyKilled {
                entity,
                species: enemy.species,
                pos: body.pos,
                dir: Vec3::Y,
                gib: true,
            });
            leave_behind(commands, enemy, body, true);
        }
        Attack::Shockwave | Attack::Slam if first => {
            let range = spec.commit_range + 1.0;
            commands.spawn(Wave {
                center: body.pos.with_y(arena.floor_at(body.pos)),
                radius: body.radius,
                max_radius: range,
                speed: range / spec.execute,
                damage: spec.damage,
                hit: false,
            });
        }
        Attack::Barrage if first => {
            let side = enemy.aim.cross(Vec3::Y).normalize_or_zero() * 3.6;
            for offset in [Vec3::ZERO, side, -side] {
                let at = enemy.aim_point + offset;
                commands.spawn(Hazard {
                    pos: at.with_y(arena.floor_at(at)),
                    radius: 2.0,
                    arming: 0.6,
                    life: 3.0,
                    dps: spec.damage,
                    kind: HazardKind::Sulfur,
                    cause: attack.cause(),
                });
            }
        }
        Attack::Raise if first => {
            if let Some(index) = corpse_near(arena, corpses, body.pos) {
                let at = corpses.0.swap_remove(index).pos;
                let gate = enemy.gate;
                events.write(SimEvent::Raised {
                    pos: at,
                    corpse: true,
                });
                commands.queue(move |world: &mut World| {
                    summon(world, Species::Gnasher, gate, at);
                });
            }
        }
        Attack::Hatch if first => {
            let gate = enemy.gate;
            let side = body.radius + 0.4;
            let spots = [body.pos + Vec3::X * side, body.pos - Vec3::X * side];
            commands.queue(move |world: &mut World| {
                let young = world
                    .query::<&Enemy>()
                    .iter(world)
                    .filter(|e| e.species == Species::Skitter && e.gate == gate)
                    .count();
                // A nest never floods the room.
                for at in spots.into_iter().take(6usize.saturating_sub(young)) {
                    summon(world, Species::Skitter, gate, at);
                }
            });
        }
        Attack::Spiral => {
            let shots = 18;
            if enemy.spent < shots
                && enemy.timer >= enemy.spent as f32 * spec.execute / shots as f32
            {
                let turn = Quat::from_rotation_y(enemy.spent as f32 * 0.52);
                enemy.spent += 1;
                for way in [turn * enemy.aim, turn.inverse() * enemy.aim] {
                    commands.spawn(bolt(way * 13.0, spec.damage));
                }
            }
        }
        Attack::Sweep => {
            let shots = 11;
            if enemy.spent < shots
                && enemy.timer >= enemy.spent as f32 * spec.execute / shots as f32
            {
                let turn = Quat::from_rotation_y((enemy.spent as f32 - 5.0) * 0.14);
                enemy.spent += 1;
                commands.spawn(bolt(turn * enemy.aim * 20.0, spec.damage));
            }
        }
        Attack::Rain | Attack::Flood if first => {
            let rain = enemy.attack == Attack::Rain;
            for i in 0..if rain { 7 } else { 12 } {
                let turn = i as f32 * 2.4;
                let (centre, reach, radius) = if rain {
                    (enemy.aim_point, (i as f32).sqrt() * 2.6, 1.4)
                } else {
                    let ring = if i < 5 { 2.5 } else { 5.5 };
                    (body.pos, body.radius + ring, 1.3)
                };
                let turn = if rain {
                    turn
                } else {
                    i as f32 * std::f32::consts::TAU / if i < 5 { 5.0 } else { 7.0 }
                };
                let at = centre + Vec3::new(turn.cos(), 0.0, turn.sin()) * reach;
                commands.spawn(Hazard {
                    pos: at.with_y(arena.floor_at(at)),
                    radius,
                    arming: 0.8,
                    life: 2.0,
                    dps: spec.damage,
                    kind: if rain {
                        HazardKind::Rain
                    } else {
                        HazardKind::Sulfur
                    },
                    cause: attack.cause(),
                });
            }
        }
        Attack::Leap => {
            if first {
                enemy.spent = 1;
                body.velocity.y = 9.0;
            }
            let toward = (enemy.aim_point - body.pos).with_y(0.0);
            *wish = toward.normalize_or_zero();
            *speed = (toward.length() * 2.5).min(14.0);
            if enemy.spent == 1 && enemy.timer >= spec.execute * 0.9 {
                enemy.spent = 2;
                commands.spawn(Wave {
                    center: body.pos.with_y(arena.floor_at(body.pos)),
                    radius: body.radius,
                    max_radius: 7.0,
                    speed: 14.0,
                    damage: spec.damage,
                    hit: false,
                });
            }
        }
        Attack::Summon if first => {
            let gate = enemy.gate;
            let side = body.radius + 1.0;
            let spots = [body.pos + Vec3::Z * side, body.pos - Vec3::Z * side];
            commands.queue(move |world: &mut World| {
                let called = world
                    .query::<&Enemy>()
                    .iter(world)
                    .filter(|e| e.species == Species::Ramhound && e.gate == gate)
                    .count();
                for at in spots.into_iter().take(3usize.saturating_sub(called)) {
                    summon(world, Species::Ramhound, gate, at);
                }
            });
        }
        _ => {}
    }
    // One-off attacks are marked so that they happen once.
    if !matches!(
        attack,
        Attack::Bite
            | Attack::Lunge
            | Attack::Charge
            | Attack::Spit
            | Attack::Volley
            | Attack::Spiral
            | Attack::Sweep
            | Attack::Leap
    ) {
        enemy.spent = 1;
    }
}

/// Moves a body whose box reaches into the player's back out to touching.
fn keep_off(player: &Player, body: &mut Body) {
    let level =
        body.pos.y < player.pos.y + player.height && player.pos.y < body.pos.y + body.height;
    let delta = (body.pos - player.pos) * Vec3::new(1.0, 0.0, 1.0);
    let overlap = body.radius + pt::RADIUS - delta.length();
    if level && overlap > 0.0 {
        body.pos += delta.normalize_or(Vec3::X) * overlap;
    }
}

/// Keeps a swarm from collapsing into one point, and off the player.
pub fn separate(arena: Res<Arena>, player: Res<Player>, mut enemies: Query<(&Enemy, &mut Body)>) {
    let mut pairs = enemies.iter_combinations_mut();
    while let Some([(a, mut body_a), (b, mut body_b)]) = pairs.fetch_next() {
        // One overhead or on a ledge above is not in the way.
        if body_a.pos.y >= body_b.pos.y + body_b.height
            || body_b.pos.y >= body_a.pos.y + body_a.height
        {
            continue;
        }
        let delta = (body_b.pos - body_a.pos) * Vec3::new(1.0, 0.0, 1.0);
        let overlap = body_a.radius + body_b.radius - delta.length();
        if overlap <= 0.0 {
            continue;
        }
        let push = delta.normalize_or(Vec3::X) * overlap.min(0.1);
        // Anchors are terrain: others move around them.
        let share_a = match (a.role, b.role) {
            (Role::Anchor, Role::Anchor) => 0.5,
            (Role::Anchor, _) => 0.0,
            (_, Role::Anchor) => 1.0,
            _ => 0.5,
        };
        body_a.pos -= push * share_a;
        body_b.pos += push * (1.0 - share_a);
    }
    // Neither the crowd nor a sidestep may leave anyone inside a wall.
    for (enemy, mut body) in &mut enemies {
        let body = &mut *body;
        // Nests and keystones stay put; the rest give ground to the player.
        if !enemy.dead
            && enemy.species != Species::Keystone
            && enemy.species.spec().movement != Movement::Rooted
        {
            keep_off(&player, body);
        }
        depenetrate(&arena, &mut body.pos, body.radius, body.height);
    }
}
