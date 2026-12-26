//! Three static weapons, the gun-bash and the grenade. No ammunition.

use bevy::{prelude::*, shape::RayCast3d};

use crate::{
    SimRng, Stats,
    arena::Arena,
    enemy::{self, AiState, Body, Enemy, Hit, Role, Spoils},
    events::SimEvent,
    hazards::{Barrel, Grenade},
    input::PlayerInput,
    physics::body_aabb,
    player::Player,
    tuning::{DT, barrel, chain, grenade, melee},
};

/// The three static weapons the Vanguard carries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Weapon {
    /// Mid range, fast rivets. Secondary: three rivet volley.
    #[default]
    Riveter,
    /// Close range spread. Secondary: staggering shove.
    Boiler,
    /// Long range piercing lance. Secondary: sight zoom.
    Lance,
}

/// The fixed numbers that set one weapon apart.
pub struct WeaponSpec {
    pub name: &'static str,
    pub damage: f32,
    pub pellets: u32,
    /// Cone half angle in radians.
    pub spread: f32,
    pub range: f32,
    pub cooldown: f32,
    pub secondary_cooldown: f32,
    pub pierce: bool,
    /// Knockback speed per pellet against a Fodder-sized body.
    pub force: f32,
}

impl Weapon {
    pub const ALL: [Self; 3] = [Self::Riveter, Self::Boiler, Self::Lance];

    /// The tuning for this weapon.
    pub fn spec(self) -> &'static WeaponSpec {
        match self {
            Self::Riveter => &WeaponSpec {
                name: "RIVETER",
                damage: 14.0,
                pellets: 1,
                spread: 0.014,
                range: 45.0,
                cooldown: 0.11,
                secondary_cooldown: 0.8,
                pierce: false,
                force: 3.0,
            },
            Self::Boiler => &WeaponSpec {
                name: "BOILER",
                damage: 10.0,
                pellets: 11,
                spread: 0.1,
                range: 20.0,
                cooldown: 0.75,
                secondary_cooldown: 2.0,
                pierce: false,
                force: 1.7,
            },
            Self::Lance => &WeaponSpec {
                name: "LANCE",
                damage: 120.0,
                pellets: 1,
                spread: 0.0,
                range: 80.0,
                cooldown: 1.2,
                secondary_cooldown: 0.0,
                pierce: true,
                force: 12.0,
            },
        }
    }
}

/// Which weapon is out and how long each action still has to cool down.
#[derive(Clone, Copy, Debug, Default)]
pub struct Arsenal {
    pub weapon: Weapon,
    /// Remaining cooldown of each weapon.
    pub cooldowns: [f32; 3],
    pub secondary: [f32; 3],
    pub melee: f32,
    pub grenade: f32,
    /// True while the Lance sight is up.
    pub zoomed: bool,
    /// A Duelist or Anchor is inside gun-bash reach.
    pub execution_in_reach: bool,
}

type Targets<'w, 's> = Query<'w, 's, (Entity, &'static mut Enemy, &'static Body)>;

/// What one pellet ran into first.
#[derive(Clone, Copy)]
enum Struck {
    Enemy(Entity),
    Barrel(Entity),
}

/// Handles switching, firing, gun-bash and grenades.
pub fn arsenal(
    mut commands: Commands,
    input: Res<PlayerInput>,
    arena: Res<Arena>,
    mut player: ResMut<Player>,
    mut enemies: Targets,
    mut barrels: Query<(Entity, &mut Barrel)>,
    mut rng: ResMut<SimRng>,
    mut stats: ResMut<Stats>,
    mut events: MessageWriter<SimEvent>,
) {
    let player = &mut *player;
    let arsenal = &mut player.arsenal;
    for timer in arsenal
        .cooldowns
        .iter_mut()
        .chain(&mut arsenal.secondary)
        .chain([&mut arsenal.melee, &mut arsenal.grenade])
    {
        *timer = (*timer - DT).max(0.0);
    }

    for (slot, weapon) in Weapon::ALL.into_iter().enumerate() {
        if input.pressed(|b| b.weapon[slot]) && arsenal.weapon != weapon {
            arsenal.weapon = weapon;
            events.write(SimEvent::WeaponSwitched);
        }
    }

    let slot = arsenal.weapon as usize;
    let weapon = arsenal.weapon;
    let spec = weapon.spec();
    arsenal.zoomed = weapon == Weapon::Lance && input.held.secondary;
    let eye = player.eye();
    let look = player.look();
    // Damage gathered per enemy, so a spread lands as one blow.
    let mut blows: Vec<(Entity, Hit)> = Vec::new();
    let mut add = |entity: Entity, hit: Hit| match blows.iter_mut().find(|(e, _)| *e == entity) {
        Some((_, total)) => {
            total.amount += hit.amount;
            total.force += hit.force;
        }
        None => blows.push((entity, hit)),
    };
    let haste = if stats.overdrive() { chain::HASTE } else { 1.0 };

    let mut volley = 0;
    // The bash is a commitment: no firing during the first part of its cooldown.
    let free = player.arsenal.melee < melee::COOLDOWN * 0.4;
    if free && input.held.fire && player.arsenal.cooldowns[slot] <= 0.0 {
        player.arsenal.cooldowns[slot] = spec.cooldown * haste;
        volley = 1;
    } else if free
        && input.pressed(|b| b.secondary)
        && player.arsenal.secondary[slot] <= 0.0
        && player.arsenal.cooldowns[slot] <= 0.0
    {
        match weapon {
            Weapon::Riveter => {
                player.arsenal.secondary[slot] = spec.secondary_cooldown * haste;
                player.arsenal.cooldowns[slot] = spec.cooldown * 2.0;
                volley = 3;
            }
            Weapon::Boiler => {
                player.arsenal.secondary[slot] = spec.secondary_cooldown * haste;
                for (entity, _, body) in &enemies {
                    let to = body.center() - eye;
                    if to.length() < 5.0
                        && to.normalize_or_zero().dot(*look) > 0.6
                        && arena.line_of_sight(eye, body.center())
                    {
                        add(
                            entity,
                            Hit {
                                amount: 4.0,
                                at: body.center(),
                                dir: *look,
                                force: 22.0,
                                explosive: false,
                            },
                        );
                    }
                }
                events.write(SimEvent::Melee { hit: false });
            }
            Weapon::Lance => {}
        }
    }

    // Firing the Boiler in the air throws the shooter backwards.
    if volley > 0 && weapon == Weapon::Boiler && !player.grounded {
        player.velocity -= *look * 4.5;
    }

    for _ in 0..volley {
        for _ in 0..spec.pellets {
            let dir = scatter(look, spec.spread, &mut rng);
            let struck_level = arena.surface(eye, dir, spec.range);
            let wall = struck_level.map_or(spec.range, |(d, _)| d);
            let ray = RayCast3d::new(eye, dir, wall);
            let mut hits: Vec<(f32, Struck)> = enemies
                .iter()
                .filter_map(|(entity, _, body)| {
                    let aabb = body_aabb(body.pos, body.radius, body.height);
                    ray.aabb_intersection_at(&aabb)
                        .map(|d| (d, Struck::Enemy(entity)))
                })
                .chain(barrels.iter().filter_map(|(entity, drum)| {
                    let aabb = body_aabb(drum.pos, barrel::RADIUS, barrel::HEIGHT);
                    ray.aabb_intersection_at(&aabb)
                        .map(|d| (d, Struck::Barrel(entity)))
                }))
                .collect();
            hits.sort_by(|a, b| a.0.total_cmp(&b.0));
            if !spec.pierce {
                hits.truncate(1);
            }
            let (end, surface) = match hits.first() {
                Some(&(d, _)) if !spec.pierce => (d, None),
                _ => (wall, struck_level.map(|(_, n)| n)),
            };
            for (d, struck) in hits {
                match struck {
                    Struck::Enemy(entity) => add(
                        entity,
                        Hit {
                            amount: spec.damage,
                            at: eye + *dir * d,
                            dir: *dir,
                            force: spec.force,
                            explosive: false,
                        },
                    ),
                    Struck::Barrel(entity) => {
                        if let Ok((_, mut drum)) = barrels.get_mut(entity) {
                            drum.strike(spec.damage);
                        }
                    }
                }
            }
            events.write(SimEvent::Shot {
                weapon,
                from: eye,
                to: eye + *dir * end,
                surface,
            });
        }
    }

    let forward = Vec3::new(-player.yaw.sin(), 0.0, -player.yaw.cos());
    let in_reach = |body: &Body| {
        let to = (body.pos - player.pos) * Vec3::new(1.0, 0.0, 1.0);
        to.length() - body.radius < melee::RANGE
            && to.normalize_or_zero().dot(forward) > melee::CONE_COS
            && (body.pos.y - player.pos.y).abs() < 2.0
            && arena.line_of_sight(eye, body.center())
    };

    if input.pressed(|b| b.melee) && player.arsenal.melee <= 0.0 {
        player.arsenal.melee = melee::COOLDOWN;
        let mut hit = false;
        for (entity, foe, body) in &enemies {
            if !in_reach(body) {
                continue;
            }
            hit = true;
            let punish = if foe.state == AiState::Recovery {
                melee::PUNISH
            } else {
                1.0
            };
            add(
                entity,
                Hit {
                    amount: melee::DAMAGE * punish,
                    at: body.center(),
                    dir: forward,
                    force: 14.0,
                    explosive: false,
                },
            );
        }
        for (entity, mut foe, body) in &mut enemies {
            if in_reach(body) && blows.iter().any(|(e, _)| *e == entity) {
                foe.stagger();
            }
        }
        events.write(SimEvent::Melee { hit });
    } else if volley == 0 {
        // The Boiler's shove staggers whoever it caught.
        for &(entity, _) in &blows {
            if let Ok((_, mut foe, _)) = enemies.get_mut(entity) {
                foe.stagger();
            }
        }
    }

    player.arsenal.execution_in_reach = enemies
        .iter()
        .any(|(_, e, body)| e.role != Role::Fodder && in_reach(body));

    if input.pressed(|b| b.grenade) && player.arsenal.grenade <= 0.0 {
        player.arsenal.grenade = grenade::COOLDOWN;
        // Never spawn beyond a wall the thrower is pressed against.
        let ahead = arena
            .raycast(eye, look, 0.65)
            .map_or(0.5, |hit| (hit - 0.15).max(0.0));
        commands.spawn(Grenade {
            pos: eye + *look * ahead,
            velocity: *look * grenade::SPEED + Vec3::Y * grenade::LIFT,
            fuse: grenade::FUSE,
        });
        events.write(SimEvent::GrenadeThrown);
    }

    for (entity, hit) in blows {
        if let Ok((_, mut foe, body)) = enemies.get_mut(entity) {
            enemy::damage(
                &mut commands,
                entity,
                &mut foe,
                body,
                hit,
                Spoils {
                    player,
                    stats: &mut stats,
                    events: &mut events,
                },
            );
        }
    }
}

fn scatter(look: Dir3, spread: f32, rng: &mut SimRng) -> Dir3 {
    if spread <= 0.0 {
        return look;
    }
    let (right, up) = look.any_orthonormal_pair();
    let angle = rng.0.f32() * std::f32::consts::TAU;
    let radius = rng.0.f32().sqrt() * spread;
    Dir3::new(*look + (right * angle.cos() + up * angle.sin()) * radius).unwrap_or(look)
}
