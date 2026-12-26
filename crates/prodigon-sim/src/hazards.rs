//! Projectiles, grenades, ground hazards and shockwaves.

use bevy::{
    prelude::*,
    shape::{IntersectsVolume, RayCast3d},
};

use crate::{
    Stats,
    arena::Arena,
    enemy::{Attack, Body, Enemy},
    events::SimEvent,
    physics::body_aabb,
    player::Player,
    tuning::{DT, grenade, player as pt},
};

/// An enemy projectile in flight.
#[derive(Component, Clone, Debug)]
pub struct Bolt {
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
}

/// Where a ground hazard came from, which decides how it looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HazardKind {
    /// Anchor barrage.
    Sulfur,
    /// Atmospheric venting mutator.
    Vent,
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

/// Flies enemy projectiles until they hit something or expire.
pub fn bolts(
    mut commands: Commands,
    arena: Res<Arena>,
    mut player: ResMut<Player>,
    mut bolts: Query<(Entity, &mut Bolt)>,
    mut events: MessageWriter<SimEvent>,
) {
    for (entity, mut bolt) in &mut bolts {
        bolt.previous_pos = bolt.pos;
        bolt.life -= DT;
        let step = bolt.velocity * DT;
        let Ok((dir, length)) = Dir3::new_and_length(step) else {
            commands.entity(entity).despawn();
            continue;
        };
        let wall = arena.raycast(bolt.pos, dir, length);
        let ray = RayCast3d::new(bolt.pos, dir, wall.unwrap_or(length));
        let target = body_aabb(player.pos, pt::RADIUS, player.height);
        if ray.aabb_intersection_at(&target).is_some() {
            player.hurt(bolt.damage, bolt.attack.cause(), &mut events);
            commands.entity(entity).despawn();
        } else if wall.is_some() || bolt.life <= 0.0 {
            commands.entity(entity).despawn();
        } else {
            bolt.pos += step;
        }
    }
}

/// Flies grenades and applies their blast.
pub fn grenades(
    mut commands: Commands,
    arena: Res<Arena>,
    mut player: ResMut<Player>,
    mut stats: ResMut<Stats>,
    mut grenades: Query<(Entity, &mut Grenade)>,
    mut enemies: Query<(Entity, &mut Enemy, &Body)>,
    mut events: MessageWriter<SimEvent>,
) {
    for (entity, mut g) in &mut grenades {
        g.velocity.y -= pt::GRAVITY * DT;
        let step = g.velocity * DT;
        if let Ok((dir, length)) = Dir3::new_and_length(step) {
            match arena.raycast(g.pos, dir, length + 0.1) {
                // Lose energy and roll to a stop instead of passing through.
                Some(_) => {
                    let v = g.velocity;
                    let flat_hit = g.pos.y < 0.3 || v.y.abs() > v.xz().length();
                    g.velocity = if flat_hit {
                        Vec3::new(v.x * 0.6, -v.y * 0.35, v.z * 0.6)
                    } else {
                        Vec3::new(-v.x * 0.35, v.y * 0.6, -v.z * 0.35)
                    };
                }
                None => g.pos += step,
            }
        }
        g.fuse -= DT;
        if g.fuse > 0.0 {
            continue;
        }
        commands.entity(entity).despawn();
        events.write(SimEvent::Explosion { pos: g.pos });
        for (enemy_entity, mut enemy, body) in &mut enemies {
            let distance = (body.center().distance(g.pos) - body.radius).max(0.0);
            if distance >= grenade::RADIUS || !arena.line_of_sight(g.pos, body.center()) {
                continue;
            }
            let amount = grenade::DAMAGE * (1.0 - 0.6 * distance / grenade::RADIUS);
            crate::enemy::damage(
                &mut commands,
                enemy_entity,
                &mut enemy,
                body,
                amount,
                &mut player,
                &mut stats,
                &mut events,
            );
        }
    }
}

/// Applies damage from ground hazards and shockwaves.
pub fn areas(
    mut commands: Commands,
    mut player: ResMut<Player>,
    mut hazards: Query<(Entity, &mut Hazard)>,
    mut waves: Query<(Entity, &mut Wave)>,
    mut events: MessageWriter<SimEvent>,
) {
    let target = body_aabb(player.pos, pt::RADIUS, player.height);
    // Damage from standing hazards is applied once, however many overlap.
    let mut worst: Option<(f32, &'static str)> = None;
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
        if zone.intersects(&target) && worst.is_none_or(|(dps, _)| hazard.dps > dps) {
            let cause = match hazard.kind {
                HazardKind::Sulfur => Attack::Barrage.cause(),
                HazardKind::Vent => "ATMOSPHERIC VENTING",
            };
            worst = Some((hazard.dps, cause));
        }
    }
    if let Some((dps, cause)) = worst {
        player.hurt(dps * DT, cause, &mut events);
    }

    for (entity, mut wave) in &mut waves {
        wave.radius += wave.speed * DT;
        let distance = (player.pos - wave.center).xz().length();
        if !wave.hit && (distance - wave.radius).abs() < 0.6 && player.pos.y < wave.center.y + 0.35
        {
            wave.hit = true;
            player.hurt(wave.damage, Attack::Shockwave.cause(), &mut events);
        }
        if wave.radius >= wave.max_radius {
            commands.entity(entity).despawn();
        }
    }
}
