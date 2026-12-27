//! The one state machine every enemy runs. Species only differ in data.

pub mod attacks;
pub mod species;
pub mod traits;

use std::f32::consts::{PI, TAU};

use bevy::ecs::message::MessageCursor;
use bevy::prelude::*;

pub use attacks::{Attack, AttackSpec};
pub use species::{Movement, Role, Species, SpeciesSpec};
pub use traits::{Trait, Traits};

use crate::{
    SimRng, SimTime, Stats,
    arena::Arena,
    director::Director,
    events::SimEvent,
    hazards::{Blast, Blasts, Bolt, Hazard, HazardKind, Wave},
    nav::NavField,
    physics::{body_aabb, depenetrate, move_body},
    player::Player,
    tuning::{DT, player as pt},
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

/// Bursts corpses that are shot, caught in a blast or bashed.
pub fn gib_corpses(
    player: Res<Player>,
    shots: Query<&Flying>,
    mut corpses: ResMut<Corpses>,
    mut events: ResMut<Messages<SimEvent>>,
    mut cursor: Local<MessageCursor<SimEvent>>,
) {
    for corpse in &mut corpses.0 {
        corpse.age += DT;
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
    /// Seconds still slowed, and still taking extra damage.
    pub slow: f32,
    pub weak: f32,
    /// Spikes stuck in it.
    pub spikes: u32,
    /// Velocity from hits and blasts, decaying.
    pub knock: Vec3,
    /// Damage taken since the last flinch.
    pub wounded: f32,
    /// Still waiting on the ceiling.
    pub perched: bool,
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
            slow: 0.0,
            weak: 0.0,
            spikes: 0,
            knock: Vec3::ZERO,
            wounded: 0.0,
            perched: spec.movement == Movement::Perch,
        }
    }

    /// Adds elite traits and the health that goes with them.
    pub fn elite(mut self, traits: Traits) -> Self {
        self.traits = traits;
        if traits.is_elite() {
            self.max_health = self.species.spec().health * 1.5;
            self.health = self.max_health;
        }
        self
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
            self.flinch = spec.flinch;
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

    /// Picks the attack that suits the species at this distance.
    fn choose_attack(&self, distance: f32, corpses: bool) -> Attack {
        use Attack as A;
        let turn = self.attacks_made;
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
    let mut amount = hit.amount;
    if enemy.weak > 0.0 {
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
    enemy.health -= amount;
    enemy.react(&hit, amount);
    events.write(SimEvent::EnemyHit {
        entity,
        species: enemy.species,
        pos: hit.at,
        dir: hit.dir,
        damage: amount,
    });
    if enemy.health > 0.0 {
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
    let amount = player.vitals.heal(spec.heal * bonus);
    events.write(SimEvent::Healed {
        amount,
        burst: enemy.role != Role::Fodder,
    });
    stats.kills += 1;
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
    let bursts = species == Species::Bloater;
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
                radius: 4.0,
                damage: 60.0,
                hurts: Some(Attack::Burst.cause()),
            });
        }
        if traits.has(Trait::SlagBlooded) {
            world.spawn(Hazard {
                pos,
                radius: 1.8,
                arming: 0.5,
                life: 5.0,
                dps: 10.0,
                kind: HazardKind::Sulfur,
            });
        }
        if traits.has(Trait::Splitting) {
            for x in [-0.7, 0.7] {
                summon(world, Species::Skitter, gate, pos + Vec3::X * x);
            }
        }
    });
}

/// Puts a new enemy into a running fight.
pub fn summon(world: &mut World, species: Species, gate: usize, pos: Vec3) {
    let entity = world
        .spawn((Enemy::new(species, gate, pos, 0.4), Body::new(species, pos)))
        .id();
    world.write_message(SimEvent::EnemySpawned {
        entity,
        species,
        pos,
    });
}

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
    if poll {
        nav.update(player.pos);
    }

    let extra = corpses.0.len().saturating_sub(CORPSES);
    corpses.0.drain(..extra);
    let leaders: Vec<Vec3> = enemies
        .iter()
        .filter(|(_, e, _)| !e.dead && e.traits.has(Trait::PackLeader))
        .map(|(_, _, b)| b.pos)
        .collect();

    for (entity, mut enemy, mut body) in &mut enemies {
        if enemy.dead {
            continue;
        }
        let spec = enemy.species.spec();
        let to_player = (player.pos - body.pos) * Vec3::new(1.0, 0.0, 1.0);
        let distance = to_player.length();
        let toward = to_player.normalize_or_zero();
        body.previous_pos = body.pos;
        let mut wish = Vec3::ZERO;
        let mut speed = spec.speed;
        if enemy.slow > 0.0 {
            speed *= 0.5;
        }
        if enemy.traits.has(Trait::Swift) {
            speed *= 1.35;
        }
        if enemy.role == Role::Fodder && leaders.iter().any(|l| l.distance(body.pos) < PACK_RANGE) {
            speed *= 1.25;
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
                let engaged = director.gate_open(enemy.gate) && distance < spec.detect;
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
                if poll
                    && engaged
                    && player.alive()
                    && enemy.delay <= 0.0
                    && (!spec.needs_sight || arena.line_of_sight(body.center(), player.eye()))
                {
                    enemy.attack = enemy
                        .choose_attack(distance, corpse_near(&arena, &corpses, body.pos).is_some());
                    enemy.enter(AiState::Approach);
                }
            }
            AiState::Approach => {
                // Until the wind-up starts, the attack follows the distance.
                if poll && enemy.windup <= 0.0 {
                    enemy.attack = enemy
                        .choose_attack(distance, corpse_near(&arena, &corpses, body.pos).is_some());
                }
                let attack = enemy.attack.spec();
                if !director.gate_open(enemy.gate) {
                    enemy.enter(AiState::Idle);
                } else if distance <= attack.commit_range || enemy.windup > 0.0 {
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
                        enemy.attack == Attack::Snipe && enemy.windup > attack.windup - 0.3;
                    if enemy.attack == Attack::Snipe && !locked {
                        enemy.aim = (player.center() - body.center()).normalize_or(Vec3::Z);
                    }
                    if enemy.windup >= attack.windup {
                        let origin = body.center();
                        if enemy.attack != Attack::Snipe {
                            enemy.aim = (player.center() - origin).normalize_or(Vec3::Z);
                        }
                        enemy.aim_point = player.pos;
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
                    wish = if room_to_run(&arena, &body, player.pos) {
                        toward
                    } else {
                        // With no way round, wait rather than grind into a wall.
                        nav.direction(body.pos).unwrap_or(if distance < 6.0 {
                            toward
                        } else {
                            Vec3::ZERO
                        })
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
                body.yaw = if enemy.species == Species::Bulwark {
                    let turn = (facing - body.yaw + PI).rem_euclid(TAU) - PI;
                    body.yaw + turn.clamp(-BULWARK_TURN * DT, BULWARK_TURN * DT)
                } else {
                    facing
                };
            }
            AiState::Execution => body.yaw = f32::atan2(-enemy.aim.x, -enemy.aim.z),
            _ => {}
        }

        let body = &mut *body;
        body.velocity.x = wish.x * speed + enemy.knock.x;
        body.velocity.z = wish.z * speed + enemy.knock.z;
        enemy.knock *= 1.0 - 9.0 * DT;
        if spec.movement == Movement::Hover {
            let target = arena.floor_at(body.pos) + HOVER;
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
            };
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
                center: body.pos,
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
                });
            }
        }
        Attack::Raise if first => {
            if let Some(index) = corpse_near(arena, corpses, body.pos) {
                let at = corpses.0.swap_remove(index).pos;
                let gate = enemy.gate;
                events.write(SimEvent::Raised { pos: at });
                commands.queue(move |world: &mut World| summon(world, Species::Gnasher, gate, at));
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
        _ => {}
    }
    // One-off attacks are marked so that they happen once.
    if !matches!(
        attack,
        Attack::Bite | Attack::Lunge | Attack::Charge | Attack::Spit | Attack::Volley
    ) {
        enemy.spent = 1;
    }
}

/// Keeps a swarm from collapsing into one point.
pub fn separate(arena: Res<Arena>, mut enemies: Query<(&Enemy, &mut Body)>) {
    let mut pairs = enemies.iter_combinations_mut();
    while let Some([(a, mut body_a), (b, mut body_b)]) = pairs.fetch_next() {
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
    for (_, mut body) in &mut enemies {
        let body = &mut *body;
        depenetrate(&arena, &mut body.pos, body.radius, body.height);
    }
}
