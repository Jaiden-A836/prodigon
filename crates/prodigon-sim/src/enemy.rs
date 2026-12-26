//! The one state machine every enemy runs. Roles only differ in data.

use bevy::prelude::*;

use crate::{
    SimRng, SimTime, Stats,
    arena::{Arena, HALF},
    director::Director,
    events::SimEvent,
    hazards::{Bolt, Hazard, HazardKind, Wave},
    nav::NavField,
    physics::{body_aabb, move_body},
    player::Player,
    tuning::{DT, heal, player as pt},
};

/// The three kinds of enemy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Fodder,
    Duelist,
    Anchor,
}

/// Every offensive action an enemy can commit to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attack {
    /// Fodder lunge.
    Bite,
    /// Ranged Fodder: a short inaccurate burst.
    Spit,
    /// Duelist heavy projectile.
    Bolt,
    /// Duelist gap closer.
    Lunge,
    /// Anchor expanding shockwave.
    Shockwave,
    /// Anchor hazards dropped where the player stood.
    Barrage,
}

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

/// The fixed body and movement numbers of a role.
pub struct RoleSpec {
    pub health: f32,
    pub radius: f32,
    pub height: f32,
    pub speed: f32,
    pub detect: f32,
    pub cooldown: f32,
    pub heal: f32,
}

/// The fixed range, timing and damage of an attack.
pub struct AttackSpec {
    /// Wind-up starts once the target is this close.
    pub commit_range: f32,
    pub windup: f32,
    pub execute: f32,
    pub recovery: f32,
    pub damage: f32,
}

impl Role {
    /// The tuning for this role.
    pub fn spec(self) -> &'static RoleSpec {
        match self {
            Self::Fodder => &RoleSpec {
                health: 30.0,
                radius: 0.4,
                height: 1.1,
                speed: 7.2,
                detect: 50.0,
                cooldown: 0.5,
                heal: heal::FODDER,
            },
            Self::Duelist => &RoleSpec {
                health: 140.0,
                radius: 0.45,
                height: 2.1,
                speed: 5.0,
                detect: 38.0,
                cooldown: 1.2,
                heal: heal::DUELIST,
            },
            Self::Anchor => &RoleSpec {
                health: 360.0,
                radius: 1.0,
                height: 2.6,
                speed: 1.7,
                detect: 20.0,
                cooldown: 1.4,
                heal: heal::ANCHOR,
            },
        }
    }

    /// The role's label on screen.
    pub fn name(self) -> &'static str {
        match self {
            Self::Fodder => "FODDER",
            Self::Duelist => "DUELIST",
            Self::Anchor => "ANCHOR",
        }
    }
}

impl Attack {
    /// The tuning for this attack.
    pub fn spec(self) -> &'static AttackSpec {
        match self {
            Self::Bite => &AttackSpec {
                commit_range: 4.2,
                windup: 0.24,
                execute: 0.34,
                recovery: 0.45,
                damage: 8.0,
            },
            Self::Spit => &AttackSpec {
                commit_range: 13.0,
                windup: 0.3,
                execute: 0.36,
                recovery: 0.5,
                damage: 4.0,
            },
            Self::Bolt => &AttackSpec {
                commit_range: 18.0,
                windup: 0.9,
                execute: 0.15,
                recovery: 1.5,
                damage: 24.0,
            },
            Self::Lunge => &AttackSpec {
                commit_range: 5.5,
                windup: 0.7,
                execute: 0.3,
                recovery: 1.4,
                damage: 20.0,
            },
            Self::Shockwave => &AttackSpec {
                commit_range: 10.0,
                windup: 1.7,
                execute: 0.7,
                recovery: 2.4,
                damage: 30.0,
            },
            Self::Barrage => &AttackSpec {
                commit_range: 17.0,
                windup: 1.5,
                execute: 0.5,
                recovery: 2.2,
                damage: 14.0,
            },
        }
    }

    /// What the death screen says when this attack kills.
    pub fn cause(self) -> &'static str {
        match self {
            Self::Bite => "FODDER LUNGE",
            Self::Spit => "FODDER SPIT",
            Self::Bolt => "DUELIST BOLT",
            Self::Lunge => "DUELIST STRIKE",
            Self::Shockwave => "ANCHOR SHOCKWAVE",
            Self::Barrage => "ANCHOR BARRAGE",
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
    pub fn new(role: Role, pos: Vec3) -> Self {
        let spec = role.spec();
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
    pub role: Role,
    /// Fodder that shoots instead of biting.
    pub ranged: bool,
    pub gate: usize,
    pub health: f32,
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
    /// Velocity from hits and blasts, decaying.
    pub knock: Vec3,
    /// Damage taken since the last flinch.
    pub wounded: f32,
}

impl Enemy {
    /// An idle enemy at full health holding the given spot.
    pub fn new(role: Role, ranged: bool, gate: usize, pos: Vec3, delay: f32) -> Self {
        Self {
            role,
            ranged,
            gate,
            health: role.spec().health,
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
            knock: Vec3::ZERO,
            wounded: 0.0,
        }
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

    /// A bash or shove. Anchors cannot be interrupted; Duelists only while
    /// winding up. An interrupted attack still pays its recovery.
    pub fn stagger(&mut self) {
        let interruptible = match self.role {
            Role::Fodder => self.state != AiState::Recovery,
            Role::Duelist => self.state == AiState::Approach,
            Role::Anchor => false,
        };
        if interruptible {
            self.enter(AiState::Recovery);
        }
    }

    /// Takes a hit's push and, past the role's threshold, flinches.
    fn react(&mut self, hit: &Hit) {
        let (mass, threshold, flinch) = match self.role {
            Role::Fodder => (1.0, 8.0, 0.18),
            Role::Duelist => (2.0, 45.0, 0.28),
            Role::Anchor => (7.0, 140.0, 0.3),
        };
        self.knock += Vec3::new(hit.dir.x, 0.0, hit.dir.z).normalize_or_zero() * hit.force / mass;
        self.wounded += hit.amount;
        if self.wounded >= threshold {
            self.wounded = 0.0;
            self.flinch = flinch;
        }
    }

    /// Fraction of the current phase that has elapsed, for telegraphs.
    pub fn progress(&self) -> f32 {
        let spec = self.attack.spec();
        let (value, total) = match self.state {
            AiState::Approach => (self.windup, spec.windup),
            AiState::Execution => (self.timer, spec.execute),
            AiState::Recovery => (self.timer, spec.recovery),
            AiState::Cooldown => (self.timer, self.role.spec().cooldown),
            AiState::Idle => (0.0, 1.0),
        };
        (value / total).clamp(0.0, 1.0)
    }

    /// Picks the attack that suits the role at this distance.
    fn choose_attack(&self, distance: f32) -> Attack {
        match self.role {
            Role::Fodder if self.ranged => Attack::Spit,
            Role::Fodder => Attack::Bite,
            Role::Duelist if distance < Attack::Lunge.spec().commit_range => Attack::Lunge,
            Role::Duelist => Attack::Bolt,
            Role::Anchor if distance < Attack::Shockwave.spec().commit_range => Attack::Shockwave,
            Role::Anchor if self.attacks_made % 3 == 2 => Attack::Shockwave,
            Role::Anchor => Attack::Barrage,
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
    enemy.health -= hit.amount;
    enemy.react(&hit);
    events.write(SimEvent::EnemyHit {
        entity,
        role: enemy.role,
        pos: hit.at,
        dir: hit.dir,
        damage: hit.amount,
    });
    if enemy.health > 0.0 {
        return;
    }
    enemy.dead = true;
    commands.entity(entity).despawn();
    let overkill = -enemy.health;
    let limit = match enemy.role {
        Role::Fodder => 14.0,
        Role::Duelist => 45.0,
        Role::Anchor => 80.0,
    };
    events.write(SimEvent::EnemyKilled {
        entity,
        role: enemy.role,
        pos: body.pos,
        dir: hit.dir,
        gib: overkill >= limit || (hit.explosive && overkill >= limit * 0.25),
    });
    let amount = player.vitals.heal(enemy.role.spec().heal);
    events.write(SimEvent::Healed {
        amount,
        burst: enemy.role != Role::Fodder,
    });
    stats.score_kill(enemy.role, events);
}

/// Preferred distance band of a strafing Duelist.
const DUELIST_BAND: (f32, f32) = (9.0, 15.0);
const ANCHOR_PATIENCE: f32 = 8.0;

/// Runs every enemy's state machine and moves it.
pub fn think(
    mut commands: Commands,
    time: Res<SimTime>,
    arena: Res<Arena>,
    director: Res<Director>,
    mut player: ResMut<Player>,
    mut nav: ResMut<NavField>,
    mut rng: ResMut<SimRng>,
    mut enemies: Query<(Entity, &mut Enemy, &mut Body)>,
    mut events: MessageWriter<SimEvent>,
) {
    let poll = time.is_poll();
    if poll {
        nav.update(player.pos);
    }

    for (entity, mut enemy, mut body) in &mut enemies {
        if enemy.dead {
            continue;
        }
        let spec = enemy.role.spec();
        let to_player = (player.pos - body.pos) * Vec3::new(1.0, 0.0, 1.0);
        let distance = to_player.length();
        let toward = to_player.normalize_or_zero();
        body.previous_pos = body.pos;
        let mut wish = Vec3::ZERO;
        let mut speed = spec.speed;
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
                    Role::Duelist if engaged => {
                        // Orbit, correcting toward the preferred band.
                        let side =
                            if (entity.index_u32() + time.tick as u32 / 150).is_multiple_of(2) {
                                1.0
                            } else {
                                -1.0
                            };
                        let radial = if distance < DUELIST_BAND.0 {
                            -toward
                        } else if distance > DUELIST_BAND.1 {
                            toward
                        } else {
                            Vec3::ZERO
                        };
                        wish = (toward.cross(Vec3::Y) * side + radial).normalize_or_zero();
                    }
                    Role::Anchor => {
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
                let needs_sight = enemy.role == Role::Duelist || enemy.ranged;
                if poll
                    && engaged
                    && player.alive()
                    && enemy.delay <= 0.0
                    && (!needs_sight || arena.line_of_sight(body.center(), player.eye()))
                {
                    enemy.attack = enemy.choose_attack(distance);
                    enemy.enter(AiState::Approach);
                }
            }
            AiState::Approach => {
                // Until the wind-up starts, the attack follows the distance.
                if poll && enemy.windup <= 0.0 {
                    enemy.attack = enemy.choose_attack(distance);
                }
                let attack = enemy.attack.spec();
                if !director.gate_open(enemy.gate) {
                    enemy.enter(AiState::Idle);
                } else if distance <= attack.commit_range || enemy.windup > 0.0 {
                    if enemy.windup <= 0.0 {
                        events.write(SimEvent::EnemyWindup {
                            entity,
                            role: enemy.role,
                            attack: enemy.attack,
                            pos: body.center(),
                        });
                    }
                    enemy.windup += DT;
                    if enemy.attack == Attack::Bolt && distance < DUELIST_BAND.0 {
                        wish = -toward;
                        speed *= 0.4;
                    }
                    if enemy.windup >= attack.windup {
                        let origin = body.center();
                        enemy.aim = (player.center() - origin).normalize_or(Vec3::Z);
                        enemy.aim_point = player.pos;
                        enemy.attacks_made += 1;
                        enemy.enter(AiState::Execution);
                        // Fodder pounces.
                        if enemy.attack == Attack::Bite {
                            body.velocity.y = 4.6;
                        }
                        events.write(SimEvent::EnemyExecute {
                            entity,
                            role: enemy.role,
                            attack: enemy.attack,
                            pos: origin,
                        });
                    }
                } else {
                    wish = if arena.line_of_sight(body.center(), player.center()) {
                        toward
                    } else {
                        nav.direction(body.pos).unwrap_or(toward)
                    };
                }
            }
            AiState::Execution => {
                let attack = enemy.attack.spec();
                execute(
                    &mut commands,
                    &mut enemy,
                    &mut body,
                    &mut player,
                    &mut rng,
                    &mut events,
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
                if enemy.timer >= spec.cooldown {
                    enemy.enter(AiState::Idle);
                }
            }
        }

        // Face the target except while committed to a locked trajectory.
        match enemy.state {
            AiState::Idle | AiState::Approach | AiState::Cooldown if toward != Vec3::ZERO => {
                body.yaw = f32::atan2(-toward.x, -toward.z);
            }
            AiState::Execution => body.yaw = f32::atan2(-enemy.aim.x, -enemy.aim.z),
            _ => {}
        }

        let body = &mut *body;
        body.velocity.x = wish.x * speed + enemy.knock.x;
        body.velocity.z = wish.z * speed + enemy.knock.z;
        enemy.knock *= 1.0 - 9.0 * DT;
        body.velocity.y -= pt::GRAVITY * DT;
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
        let edge = HALF - body.radius;
        body.pos.x = body.pos.x.clamp(-edge, edge);
        body.pos.z = body.pos.z.clamp(-edge, edge);
    }
}

/// Carries out the committed attack.
fn execute(
    commands: &mut Commands,
    enemy: &mut Enemy,
    body: &mut Body,
    player: &mut Player,
    rng: &mut SimRng,
    events: &mut MessageWriter<SimEvent>,
    wish: &mut Vec3,
    speed: &mut f32,
) {
    let spec = enemy.attack.spec();
    let origin = body.center();
    match enemy.attack {
        Attack::Bite | Attack::Lunge => {
            *wish = (enemy.aim * Vec3::new(1.0, 0.0, 1.0)).normalize_or_zero();
            *speed = if enemy.attack == Attack::Bite {
                11.0
            } else {
                18.0
            };
            let reach = body_aabb(body.pos, body.radius + 0.35, body.height);
            let target = body_aabb(player.pos, pt::RADIUS, player.height);
            use bevy::shape::IntersectsVolume;
            if enemy.spent == 0 && reach.intersects(&target) {
                enemy.spent = 1;
                events.write(SimEvent::Hurt { from: body.pos });
                player.hurt(spec.damage, enemy.attack.cause(), events);
            }
        }
        Attack::Spit => {
            let shots = 3;
            if enemy.spent < shots
                && enemy.timer >= enemy.spent as f32 * spec.execute / shots as f32
            {
                enemy.spent += 1;
                let jitter = Vec3::new(rng.0.f32() - 0.5, rng.0.f32() - 0.5, rng.0.f32() - 0.5);
                commands.spawn(Bolt {
                    pos: origin,
                    previous_pos: origin,
                    velocity: (enemy.aim + jitter * 0.16).normalize_or_zero() * 16.0,
                    damage: spec.damage,
                    attack: enemy.attack,
                    life: 2.0,
                });
            }
        }
        Attack::Bolt => {
            if enemy.spent == 0 {
                enemy.spent = 1;
                commands.spawn(Bolt {
                    pos: origin,
                    previous_pos: origin,
                    velocity: enemy.aim * 30.0,
                    damage: spec.damage,
                    attack: enemy.attack,
                    life: 2.0,
                });
            }
        }
        Attack::Shockwave => {
            if enemy.spent == 0 {
                enemy.spent = 1;
                commands.spawn(Wave {
                    center: body.pos,
                    radius: body.radius,
                    max_radius: spec.commit_range + 1.0,
                    speed: (spec.commit_range + 1.0) / spec.execute,
                    damage: spec.damage,
                    hit: false,
                });
            }
        }
        Attack::Barrage => {
            if enemy.spent == 0 {
                enemy.spent = 1;
                let side = enemy.aim.cross(Vec3::Y).normalize_or_zero() * 3.6;
                for offset in [Vec3::ZERO, side, -side] {
                    commands.spawn(Hazard {
                        pos: (enemy.aim_point + offset) * Vec3::new(1.0, 0.0, 1.0),
                        radius: 2.0,
                        arming: 0.6,
                        life: 3.0,
                        dps: spec.damage,
                        kind: HazardKind::Sulfur,
                    });
                }
            }
        }
    }
}

/// Keeps a swarm from collapsing into one point.
pub fn separate(mut enemies: Query<(&Enemy, &mut Body)>) {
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
}
