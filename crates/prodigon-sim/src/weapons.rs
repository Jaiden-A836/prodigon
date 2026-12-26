//! Three static weapons, the gun-bash and the grenade. No ammunition.

use bevy::{prelude::*, shape::RayCast3d};

use crate::{
    SimRng, Stats,
    arena::Arena,
    enemy::{AiState, Body, Enemy, Role},
    events::SimEvent,
    hazards::Grenade,
    input::PlayerInput,
    physics::body_aabb,
    player::Player,
    tuning::{DT, grenade, melee},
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
}

impl Weapon {
    pub const ALL: [Self; 3] = [Self::Riveter, Self::Boiler, Self::Lance];

    /// The tuning for this weapon.
    pub fn spec(self) -> &'static WeaponSpec {
        match self {
            Self::Riveter => &WeaponSpec {
                name: "RIVETER",
                damage: 12.0,
                pellets: 1,
                spread: 0.012,
                range: 45.0,
                cooldown: 0.14,
                secondary_cooldown: 0.9,
                pierce: false,
            },
            Self::Boiler => &WeaponSpec {
                name: "BOILER",
                damage: 9.0,
                pellets: 9,
                spread: 0.09,
                range: 16.0,
                cooldown: 0.85,
                secondary_cooldown: 2.0,
                pierce: false,
            },
            Self::Lance => &WeaponSpec {
                name: "LANCE",
                damage: 90.0,
                pellets: 1,
                spread: 0.0,
                range: 80.0,
                cooldown: 1.3,
                secondary_cooldown: 0.0,
                pierce: true,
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

/// Handles switching, firing, gun-bash and grenades.
pub fn arsenal(
    mut commands: Commands,
    input: Res<PlayerInput>,
    arena: Res<Arena>,
    mut player: ResMut<Player>,
    mut enemies: Targets,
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
    let mut damaged: Vec<(Entity, f32, Vec3)> = Vec::new();

    let mut volley = 0;
    // The bash is a commitment: no firing during the first part of its cooldown.
    let free = player.arsenal.melee < melee::COOLDOWN * 0.4;
    if free && input.held.fire && player.arsenal.cooldowns[slot] <= 0.0 {
        player.arsenal.cooldowns[slot] = spec.cooldown;
        volley = 1;
    }
    if free && input.pressed(|b| b.secondary) && player.arsenal.secondary[slot] <= 0.0 {
        match weapon {
            Weapon::Riveter => {
                player.arsenal.secondary[slot] = spec.secondary_cooldown;
                player.arsenal.cooldowns[slot] = spec.cooldown * 2.0;
                volley = 3;
            }
            Weapon::Boiler => {
                player.arsenal.secondary[slot] = spec.secondary_cooldown;
                for (_, mut enemy, body) in &mut enemies {
                    let to = body.center() - eye;
                    if to.length() < 5.0 && to.normalize_or_zero().dot(*look) > 0.6 {
                        enemy.stagger();
                    }
                }
                events.write(SimEvent::Melee { hit: false });
            }
            Weapon::Lance => {}
        }
    }

    for _ in 0..volley {
        for _ in 0..spec.pellets {
            let dir = scatter(look, spec.spread, &mut rng);
            let wall = arena.raycast(eye, dir, spec.range).unwrap_or(spec.range);
            let ray = RayCast3d::new(eye, dir, wall);
            let mut hits: Vec<(f32, Entity)> = enemies
                .iter()
                .filter_map(|(entity, _, body)| {
                    let aabb = body_aabb(body.pos, body.radius, body.height);
                    ray.aabb_intersection_at(&aabb).map(|d| (d, entity))
                })
                .collect();
            hits.sort_by(|a, b| a.0.total_cmp(&b.0));
            if !spec.pierce {
                hits.truncate(1);
            }
            let end = match hits.first() {
                Some(&(d, _)) if !spec.pierce => d,
                _ => wall,
            };
            for (d, entity) in hits {
                damaged.push((entity, spec.damage, eye + *dir * d));
            }
            events.write(SimEvent::Shot {
                weapon,
                from: eye,
                to: eye + *dir * end,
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
        for (entity, mut enemy, body) in &mut enemies {
            if !in_reach(body) {
                continue;
            }
            hit = true;
            let punish = if enemy.state == AiState::Recovery {
                melee::PUNISH
            } else {
                1.0
            };
            damaged.push((entity, melee::DAMAGE * punish, body.center()));
            enemy.stagger();
        }
        events.write(SimEvent::Melee { hit });
    }

    player.arsenal.execution_in_reach = enemies
        .iter()
        .any(|(_, e, body)| e.role != Role::Fodder && in_reach(body));

    if input.pressed(|b| b.grenade) && player.arsenal.grenade <= 0.0 {
        player.arsenal.grenade = grenade::COOLDOWN;
        commands.spawn(Grenade {
            pos: eye + *look * 0.5,
            velocity: *look * grenade::SPEED + Vec3::Y * grenade::LIFT,
            fuse: grenade::FUSE,
        });
        events.write(SimEvent::GrenadeThrown);
    }

    for (entity, amount, at) in damaged {
        if let Ok((_, mut enemy, body)) = enemies.get_mut(entity) {
            events.write(SimEvent::EnemyHit { pos: at });
            crate::enemy::damage(
                &mut commands,
                entity,
                &mut enemy,
                body,
                amount,
                player,
                &mut stats,
                &mut events,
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
