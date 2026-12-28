//! Things that hurt on their own: bolts, grenades, barrels, ground hazards,
//! shockwaves and the blasts they set off.

use bevy::{
    prelude::*,
    shape::{IntersectsVolume, RayCast3d},
};

use crate::burst::Burst;
use crate::props::Prop;
use crate::weapons::Nade;
use crate::{
    Stats,
    arena::Arena,
    director::{Director, Mutator},
    enemy::{self, Attack, Body, Enemy, Hit, Spoils},
    events::SimEvent,
    gear::Relic,
    input::PlayerInput,
    physics::body_aabb,
    player::Player,
    tuning::{DT, blast, player as pt, slag},
};

/// An enemy projectile in flight.
#[derive(Component, Clone, Debug)]
pub struct Bolt {
    /// The monster that fired it.
    pub owner: Option<Entity>,
    pub pos: Vec3,
    pub previous_pos: Vec3,
    pub velocity: Vec3,
    pub damage: f32,
    pub attack: Attack,
    pub life: f32,
}

/// A thrown grenade waiting to explode.
#[derive(Component, Clone, Debug)]
pub struct Grenade {
    pub pos: Vec3,
    pub velocity: Vec3,
    pub fuse: f32,
    pub kind: Nade,
}

/// Where a ground hazard came from, which decides how it looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HazardKind {
    /// Anchor barrage.
    Sulfur,
    /// Atmospheric venting mutator.
    Vent,
    /// A holed pipe.
    Steam,
    /// Whatever a mutator throws down.
    Rain,
}

/// A patch of floor that hurts whoever stands in it.
#[derive(Component, Clone, Debug)]
pub struct Hazard {
    pub pos: Vec3,
    pub radius: f32,
    /// Seconds of warning before it starts to hurt.
    pub arming: f32,
    pub life: f32,
    pub dps: f32,
    pub kind: HazardKind,
    /// What the death screen says when it kills.
    pub cause: &'static str,
}

/// A ground shockwave. It can be jumped.
#[derive(Component, Clone, Debug)]
pub struct Wave {
    pub center: Vec3,
    pub radius: f32,
    pub max_radius: f32,
    pub speed: f32,
    pub damage: f32,
    pub hit: bool,
}

/// An explosion waiting to be applied this tick.
#[derive(Clone, Copy, Debug)]
pub struct Blast {
    pub at: Vec3,
    pub radius: f32,
    pub damage: f32,
    /// What killed the player if a monster made it; the player's own blasts
    /// only graze.
    pub hurts: Option<&'static str>,
}

/// Explosions gathered from grenades and barrels.
#[derive(Resource, Default)]
pub struct Blasts(pub Vec<Blast>);

/// Flies enemy projectiles until they hit something or expire.
pub fn bolts(
    mut commands: Commands,
    arena: Res<Arena>,
    mut player: ResMut<Player>,
    mut bolts: Query<(Entity, &mut Bolt)>,
    director: Res<Director>,
    mut enemies: Query<(Entity, &mut Enemy, &Body)>,
    mut events: MessageWriter<SimEvent>,
) {
    for (entity, mut bolt) in &mut bolts {
        bolt.previous_pos = bolt.pos;
        bolt.life -= DT;
        if director.mutator == Some(Mutator::Magnetized) {
            let speed = bolt.velocity.length();
            let want = (player.center() - bolt.pos).normalize_or_zero() * speed;
            bolt.velocity = bolt.velocity.lerp(want, 1.6 * DT).normalize_or_zero() * speed;
        }
        let step = bolt.velocity * DT;
        let Ok((dir, length)) = Dir3::new_and_length(step) else {
            commands.entity(entity).despawn();
            continue;
        };
        let wall = arena.raycast(bolt.pos, dir, length);
        let ray = RayCast3d::new(bolt.pos, dir, wall.unwrap_or(length));
        let target = body_aabb(player.pos, pt::RADIUS, player.height);
        if ray.aabb_intersection_at(&target).is_some() {
            events.write(SimEvent::Hurt {
                from: bolt.pos - step * 10.0,
            });
            player.hurt(bolt.damage, bolt.attack.cause(), &mut events);
            commands.entity(entity).despawn();
        } else if let Some(owner) = bolt.owner
            && let Some((_, mut struck, _)) = enemies.iter_mut().find(|(other, e, body)| {
                // Its own kind shrugs it off.
                let kin = bolt.owner == Some(*other);
                let aabb = body_aabb(body.pos, body.radius, body.height);
                !kin && !e.dead && ray.aabb_intersection_at(&aabb).is_some()
            })
        {
            struck.maul(owner, bolt.damage);
            commands.entity(entity).despawn();
        } else if wall.is_some() || bolt.life <= 0.0 {
            commands.entity(entity).despawn();
        } else {
            bolt.pos += step;
        }
    }
}

/// Flies grenades until their fuse runs out or they meet an enemy.
pub fn grenades(
    mut commands: Commands,
    arena: Res<Arena>,
    mut bursts: MessageWriter<Burst>,
    mut grenades: Query<(Entity, &mut Grenade)>,
    enemies: Query<(&Enemy, &Body)>,
    mut events: MessageWriter<SimEvent>,
) {
    for (entity, mut g) in &mut grenades {
        g.velocity.y -= pt::GRAVITY * DT;
        let step = g.velocity * DT;
        if let Ok((dir, length)) = Dir3::new_and_length(step) {
            match arena.surface(g.pos, dir, length + 0.1) {
                // Lose energy and roll to a stop instead of passing through.
                Some((_, normal)) => {
                    let into = g.velocity.dot(normal);
                    if into < -3.0 {
                        events.write(SimEvent::GrenadeBounced { pos: g.pos });
                    }
                    let bounced = g.velocity - normal * into * 1.4;
                    g.velocity = bounced * 0.65;
                }
                None => g.pos += step,
            }
        }
        g.fuse -= DT;
        let touched = enemies.iter().any(|(enemy, body)| {
            let reach = body_aabb(body.pos, body.radius + 0.2, body.height + 0.2);
            let (min, max) = (Vec3::from(reach.min), Vec3::from(reach.max));
            !enemy.dead && g.pos.cmpge(min).all() && g.pos.cmple(max).all()
        });
        if g.fuse > 0.0 && !touched {
            continue;
        }
        commands.entity(entity).despawn();
        bursts.write(Burst {
            kind: g.kind,
            at: g.pos,
        });
    }
}

/// Lets the player shove a barrel with the interact key or the gun-bash.
pub fn shove(
    input: Res<PlayerInput>,
    player: Res<Player>,
    mut barrels: Query<&mut Prop>,
    mut events: MessageWriter<SimEvent>,
) {
    if !(input.pressed(|b| b.interact) || input.pressed(|b| b.melee)) {
        return;
    }
    let look = *player.look();
    let ahead = Vec3::new(look.x, 0.0, look.z).normalize_or_zero();
    for mut drum in &mut barrels {
        let to = (drum.pos - player.pos) * Vec3::new(1.0, 0.0, 1.0);
        if to.length() < 2.6 && to.normalize_or_zero().dot(ahead) > 0.6 {
            drum.shove(ahead);
            events.write(SimEvent::BarrelShoved { pos: drum.pos });
        }
    }
}

/// Applies this tick's explosions to enemies, barrels and the player.
pub fn blasts(
    mut commands: Commands,
    arena: Res<Arena>,
    mut blasts: ResMut<Blasts>,
    mut player: ResMut<Player>,
    mut stats: ResMut<Stats>,
    mut enemies: Query<(Entity, &mut Enemy, &Body)>,
    mut barrels: Query<&mut Prop>,
    mut events: MessageWriter<SimEvent>,
    director: Res<Director>,
) {
    let wide = director.blast_scale();
    for Blast {
        at,
        radius,
        damage,
        hurts,
    } in blasts.0.drain(..)
    {
        events.write(SimEvent::Explosion { pos: at });
        let radius = radius * wide;
        // Lifted so that a blast on the floor is not hidden by the floor.
        let origin = at + Vec3::Y * 0.2;
        let falloff = |target: Vec3, size: f32| {
            let distance = (target.distance(origin) - size).max(0.0);
            (distance < radius && arena.line_of_sight(origin, target))
                .then(|| 1.0 - 0.6 * distance / radius)
        };
        for (entity, mut foe, body) in &mut enemies {
            let Some(share) = falloff(body.center(), body.radius) else {
                continue;
            };
            let hit = Hit {
                amount: damage * share,
                at: body.center(),
                dir: (body.center() - origin).normalize_or(Vec3::Y),
                force: blast::PUSH * share,
                explosive: true,
            };
            enemy::damage(
                &mut commands,
                entity,
                &mut foe,
                body,
                hit,
                Spoils {
                    player: &mut player,
                    stats: &mut stats,
                    events: &mut events,
                },
            );
        }
        for mut drum in &mut barrels {
            if let Some(share) = falloff(drum.center(), drum.kind.spec().radius) {
                drum.strike(damage * share);
            }
        }
        if let Some(share) = falloff(player.center(), pt::RADIUS) {
            let away = (player.center() - origin).normalize_or(Vec3::Y);
            player.velocity += away * blast::PUSH * share;
            player.velocity.y += blast::PUSH * 0.45 * share;
            player.grounded = false;
            events.write(SimEvent::Hurt { from: at });
            let (amount, cause) = match hurts {
                Some(cause) => (damage * 0.5 * share, cause),
                None => (damage * blast::SELF_DAMAGE * share, "OWN BLAST"),
            };
            player.hurt(amount, cause, &mut events);
        }
    }
}

/// Applies damage from ground hazards, slag pools and shockwaves.
pub fn areas(
    mut commands: Commands,
    arena: Res<Arena>,
    mut player: ResMut<Player>,
    mut hazards: Query<(Entity, &mut Hazard)>,
    mut waves: Query<(Entity, &mut Wave)>,
    mut events: MessageWriter<SimEvent>,
) {
    let target = body_aabb(player.pos, pt::RADIUS, player.height);
    // Damage from standing hazards is applied once, however many overlap.
    let mut worst: Option<(f32, &'static str, Vec3)> = None;
    if arena.in_slag(player.pos) {
        worst = Some((slag::DPS, "SLAG BURN", player.pos));
    }
    for (entity, mut hazard) in &mut hazards {
        if hazard.arming > 0.0 {
            hazard.arming -= DT;
            continue;
        }
        hazard.life -= DT;
        if hazard.life <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let zone = body_aabb(hazard.pos, hazard.radius * 0.8, 1.0);
        if zone.intersects(&target) && worst.is_none_or(|(dps, ..)| hazard.dps > dps) {
            worst = Some((hazard.dps, hazard.cause, hazard.pos));
        }
    }
    if let Some((dps, cause, from)) = worst {
        // Announced once as a burn starts rather than every tick.
        // Nothing is announced that does no harm.
        if player.vitals.undamaged > 0.3 && player.alive() && !player.holds(Relic::Aegis) {
            events.write(SimEvent::Hurt { from });
        }
        player.hurt(dps * DT, cause, &mut events);
    }

    for (entity, mut wave) in &mut waves {
        wave.radius += wave.speed * DT;
        let distance = (player.pos - wave.center).xz().length();
        // The first moments also strike anyone standing inside the ring's birth,
        // and only leaving the floor clears it.
        let reached =
            distance < wave.radius + 0.6 && (distance > wave.radius - 0.6 || wave.radius < 1.6);
        // The ring runs along its own floor, not under a ledge or balcony.
        let rise = player.pos.y - wave.center.y;
        let low = rise > -1.4 && (rise < 0.35 || (player.grounded && rise < 1.4));
        // Walls stop it; it is looked for just over the higher of the floors.
        let y = wave.center.y.max(player.pos.y) + 0.5;
        if !wave.hit
            && reached
            && low
            && arena.line_of_sight(wave.center.with_y(y), player.pos.with_y(y))
        {
            wave.hit = true;
            events.write(SimEvent::Hurt { from: wave.center });
            player.hurt(wave.damage, Attack::Shockwave.cause(), &mut events);
        }
        if wave.radius >= wave.max_radius {
            commands.entity(entity).despawn();
        }
    }
}
