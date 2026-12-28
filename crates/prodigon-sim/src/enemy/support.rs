//! What monsters do for, and to, each other: strains, riding parasites and the
//! auras of those that hang back.

use bevy::prelude::*;
use fastrand::Rng;

use super::{Body, Enemy, Movement, Nap, Species, summon};
use crate::{
    SimTime,
    arena::Arena,
    events::SimEvent,
    hazards::{Hazard, HazardKind},
    physics::move_body,
    tuning::{DT, POLL_EVERY},
};

/// A variety of any kind of monster: one look, one change in how it fights.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Strain {
    /// Leaves fire behind.
    Scorched,
    /// Wet: a shock jumps from it to the others.
    Drowned,
    /// Ice over everything, until something heavy breaks it.
    Rimed,
    /// Leaves gas where it falls.
    Rotten,
    /// Plates to shoot through first.
    Ironclad,
    /// Wild once half dead.
    Frenzied,
}

impl Strain {
    pub const ALL: [Self; 6] = [
        Self::Scorched,
        Self::Drowned,
        Self::Rimed,
        Self::Rotten,
        Self::Ironclad,
        Self::Frenzied,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Scorched => "SCORCHED",
            Self::Drowned => "DROWNED",
            Self::Rimed => "RIMED",
            Self::Rotten => "ROTTEN",
            Self::Ironclad => "IRONCLAD",
            Self::Frenzied => "FRENZIED",
        }
    }

    /// The share of its health a shell of ice or plate is worth.
    pub fn shell(self) -> f32 {
        match self {
            Self::Rimed => 0.3,
            Self::Ironclad => 0.5,
            _ => 0.0,
        }
    }

    /// Which strain, if any, a monster arrives with. The region's own is the
    /// most common, and danger makes them likelier.
    pub fn roll(rng: &mut Rng, native: Self, danger: u32, bonus: i32) -> Option<Self> {
        let chance = (10 + 5 * danger.min(8)).saturating_add_signed(bonus);
        if rng.u32(..100) >= chance {
            return None;
        }
        Some(match rng.u32(..10) {
            0..6 => native,
            6 | 7 if danger >= 3 => Self::Ironclad,
            _ if danger >= 2 => Self::Frenzied,
            _ => native,
        })
    }
}

/// A parasite that has taken hold of a host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rider {
    /// The host gets up again after death.
    Skullcap,
    /// The host grows a gun.
    Spinegraft,
    /// The host swells.
    Swellworm,
    /// The host becomes two.
    Splitlouse,
}

/// What a monster does for the others around it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Aura {
    #[default]
    None,
    /// Closes wounds along a beam that walls break.
    Heal,
    /// Halves what the others take.
    Shield,
    /// Drives them faster.
    Drum,
    /// Wakes every sleeper near.
    Wake,
    /// Fouls the ground it walks.
    Smoke,
    /// Gives back what was shot off.
    Mend,
    /// Strings them together: they rush, and stagger when it dies.
    Link,
}

impl Aura {
    pub fn reach(self) -> f32 {
        match self {
            Self::None => 0.0,
            Self::Shield => 7.0,
            Self::Heal | Self::Mend | Self::Drum => 9.0,
            Self::Link => 12.0,
            Self::Wake => 15.0,
            Self::Smoke => 1.6,
        }
    }
}

/// Seconds a shield or a drum lasts after its source stops renewing it.
const LINGER: f32 = 0.5;
/// How far a parasite can scent a host.
const SCENT: f32 = 14.0;

/// Applies every support monster's aura.
pub fn auras(
    mut commands: Commands,
    time: Res<SimTime>,
    arena: Res<Arena>,
    mut enemies: Query<(Entity, &mut Enemy, &Body)>,
    mut events: MessageWriter<SimEvent>,
) {
    if !time.is_poll() {
        return;
    }
    let step = POLL_EVERY as f32 * DT;
    let sources: Vec<(Entity, Aura, Vec3, Vec3)> = enemies
        .iter()
        .filter(|(_, e, _)| !e.dead && e.nap.is_none() && e.flinch <= 0.0)
        .map(|(entity, e, b)| (entity, e.species.spec().aura, b.pos, b.center()))
        .filter(|(_, aura, ..)| *aura != Aura::None)
        .collect();
    for (source, aura, feet, center) in sources {
        if aura == Aura::Smoke {
            if time.tick.is_multiple_of(POLL_EVERY * 8) {
                commands.spawn(Hazard {
                    pos: feet.with_y(arena.floor_at(feet)),
                    radius: aura.reach(),
                    arming: 0.6,
                    life: 4.0,
                    dps: 8.0,
                    kind: HazardKind::Sulfur,
                    cause: "FOUL SMOKE",
                });
            }
            continue;
        }
        // A limb comes back now and then rather than at once.
        let mending = time.tick.is_multiple_of(POLL_EVERY * 24);
        let mut beamed = false;
        for (entity, mut enemy, body) in &mut enemies {
            if entity == source || enemy.dead || body.pos.distance(feet) > aura.reach() {
                continue;
            }
            match aura {
                Aura::Heal if !beamed && enemy.health < enemy.max_health => {
                    if arena.line_of_sight(center, body.center()) {
                        beamed = true;
                        enemy.health = (enemy.health + 25.0 * step).min(enemy.max_health);
                        events.write(SimEvent::Arc {
                            from: center,
                            to: body.center(),
                        });
                    }
                }
                Aura::Shield => enemy.shielded = LINGER,
                Aura::Drum | Aura::Link => enemy.haste = LINGER,
                Aura::Wake if enemy.nap.is_some_and(|n| n != Nap::Closeted) => {
                    enemy.nap = None;
                    enemy.roused = true;
                }
                Aura::Mend if mending => enemy.limbs = Default::default(),
                _ => {}
            }
        }
    }
}

/// Parasites make for a host and take hold of it.
pub fn parasites(
    mut commands: Commands,
    arena: Res<Arena>,
    mut enemies: Query<(Entity, &mut Enemy, &mut Body)>,
    mut events: MessageWriter<SimEvent>,
) {
    let hosts: Vec<(Entity, Vec3, f32)> = enemies
        .iter()
        .filter(|(_, e, _)| {
            let spec = e.species.spec();
            !e.dead
                && e.rider.is_none()
                && spec.rides.is_none()
                && spec.aura == Aura::None
                && !e.species.is_boss()
                && e.species != Species::Nest
                // A crawler cannot climb onto what flies.
                && spec.movement == Movement::Walk
        })
        .map(|(entity, _, b)| (entity, b.pos, b.radius))
        .collect();
    let mut taken: Vec<(Entity, Rider)> = Vec::new();
    for (entity, mut enemy, mut body) in &mut enemies {
        let Some(rider) = enemy.species.spec().rides else {
            continue;
        };
        enemy.crawling = false;
        if enemy.dead || enemy.nap.is_some() {
            continue;
        }
        let near = hosts
            .iter()
            .filter(|(host, pos, _)| {
                pos.distance(body.pos) < SCENT
                    && (pos.y - body.pos.y).abs() < 1.5
                    && taken.iter().all(|(t, _)| t != host)
                    && arena.line_of_sight(body.center(), *pos + Vec3::Y * 0.5)
            })
            .min_by(|a, b| {
                a.1.distance_squared(body.pos)
                    .total_cmp(&b.1.distance_squared(body.pos))
            });
        let Some(&(host, pos, radius)) = near else {
            continue;
        };
        enemy.crawling = true;
        // think() leaves a crawler alone, so its flinch and knockback run here.
        enemy.flinch = (enemy.flinch - DT).max(0.0);
        let to = (pos - body.pos).with_y(0.0);
        if to.length() < radius + body.radius + 0.2 {
            taken.push((host, rider));
            enemy.dead = true;
            commands.entity(entity).despawn();
            continue;
        }
        let dir = to.normalize_or_zero();
        body.previous_pos = body.pos;
        body.yaw = f32::atan2(-dir.x, -dir.z);
        let speed = if enemy.flinch > 0.0 {
            0.0
        } else {
            enemy.species.spec().speed
        };
        let run = dir * speed + enemy.knock;
        enemy.knock *= 1.0 - 9.0 * DT;
        body.velocity = Vec3::new(run.x, body.velocity.y - 20.0 * DT, run.z);
        let body = &mut *body;
        move_body(
            &arena,
            &mut body.pos,
            &mut body.velocity,
            body.radius,
            body.height,
            DT,
        );
    }
    for (host, rider) in taken {
        let Ok((_, mut enemy, mut body)) = enemies.get_mut(host) else {
            continue;
        };
        enemy.ridden(rider, &mut body);
        events.write(SimEvent::Ridden {
            entity: host,
            rider,
            pos: body.center(),
        });
        if rider == Rider::Splitlouse {
            let (species, gate) = (enemy.species, enemy.gate);
            let beside = body.pos + Vec3::X * (body.radius * 2.0);
            let half = enemy.max_health;
            commands.queue(move |world: &mut World| {
                // Beside it if there is room, on top of it if not.
                let open = world
                    .resource::<Arena>()
                    .line_of_sight(beside + Vec3::Y, beside + Vec3::Y * 0.1);
                let at = if open {
                    beside
                } else {
                    beside - Vec3::X * 0.01
                };
                let twin = summon(world, species, gate, at);
                if let Some(mut twin) = world.get_mut::<Enemy>(twin) {
                    twin.max_health = half;
                    twin.health = half;
                }
            });
        }
    }
}

/// Scorched monsters leave fire where they walk.
pub fn trails(
    mut commands: Commands,
    time: Res<SimTime>,
    arena: Res<Arena>,
    enemies: Query<(&Enemy, &Body)>,
) {
    if !time.tick.is_multiple_of(POLL_EVERY * 6) {
        return;
    }
    for (enemy, body) in &enemies {
        let moving = body.pos.distance_squared(body.previous_pos) > 1e-4;
        if enemy.strain == Some(Strain::Scorched) && !enemy.dead && moving {
            commands.spawn(Hazard {
                pos: body.pos.with_y(arena.floor_at(body.pos)),
                radius: 0.8,
                arming: 0.3,
                life: 2.5,
                dps: 8.0,
                kind: HazardKind::Sulfur,
                cause: "SCORCHED EARTH",
            });
        }
    }
}
