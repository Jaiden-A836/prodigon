//! Everything a weapon launches that takes time to arrive.

use bevy::{prelude::*, shape::RayCast3d};

use super::{
    gun::{Barrel, Frame, Gun, Twist},
    resolve::{Blows, Patch, PatchKind},
};
use crate::props::Prop;
use crate::{
    arena::Arena,
    enemy::{Body, Enemy, Hit},
    events::SimEvent,
    hazards::Bolt,
    physics::body_aabb,
    player::Player,
    tuning::{DT, blast},
};

/// Seconds a saw blade flies at most, coming back included.
const SAW_LIMIT: f32 = 6.0;

/// What a launched thing does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotKind {
    Spike,
    Slag,
    Saw,
    Harpoon,
    Scrap,
    Limpet,
    Skull,
    Orb,
    Flare,
    Dart,
    Rocket,
    Weight,
}

/// One projectile of the player's.
#[derive(Component, Clone, Debug)]
pub struct Shot {
    pub kind: ShotKind,
    pub gun: Gun,
    pub pos: Vec3,
    pub previous: Vec3,
    pub velocity: Vec3,
    pub damage: f32,
    pub life: f32,
    pub age: f32,
    pub bounces: u32,
    /// Enemies already struck by something that passes through.
    pub struck: Vec<Entity>,
    /// Where a charge has stuck, and to whom.
    pub stuck: Option<Option<Entity>>,
    pub returning: bool,
    /// Seconds what it hits is held still.
    pub stun: f32,
}

impl Shot {
    pub fn new(kind: ShotKind, gun: Gun, pos: Vec3, velocity: Vec3, damage: f32) -> Self {
        use ShotKind::*;
        let life = match kind {
            Limpet => 10.0,
            Skull => 6.0,
            Saw => 3.0,
            _ => (gun.range() / velocity.length().max(1.0)).max(0.5),
        };
        let extra = u32::from(gun.twist == Some(Twist::Ricochet));
        Self {
            kind,
            gun,
            pos,
            previous: pos,
            velocity,
            damage,
            life,
            age: 0.0,
            bounces: extra + if kind == Saw { 3 } else { 0 },
            struck: Vec::new(),
            stuck: None,
            returning: false,
            stun: 0.0,
        }
    }

    fn gravity(&self) -> f32 {
        match self.kind {
            ShotKind::Slag => 16.0,
            ShotKind::Limpet | ShotKind::Scrap => 9.0,
            _ => 0.0,
        }
    }

    /// Size for hit tests.
    pub fn radius(&self) -> f32 {
        match self.kind {
            ShotKind::Orb => 0.9,
            ShotKind::Saw => 0.35,
            _ => 0.12,
        }
    }
}

type Foes<'w, 's> = Query<'w, 's, (Entity, &'static mut Enemy, &'static Body)>;

/// Damage to everything in reach of a point, with sight of it.
pub fn explode(
    at: Vec3,
    reach: f32,
    damage: f32,
    gun: Gun,
    arena: &Arena,
    enemies: &Foes,
    drums: &mut Query<(Entity, &mut Prop)>,
    player: &mut Player,
    blows: &mut Blows,
    events: &mut MessageWriter<SimEvent>,
) {
    events.write(SimEvent::Explosion { pos: at });
    for (entity, _, body) in enemies {
        let to = body.center() - at;
        let gap = (to.length() - body.radius).max(0.0);
        if gap < reach && arena.line_of_sight(at, body.center()) {
            let falloff = 1.0 - 0.5 * gap / reach;
            blows.add(
                entity,
                Hit {
                    amount: damage * falloff,
                    at: body.center(),
                    dir: to.normalize_or_zero(),
                    force: 12.0 * falloff,
                    explosive: true,
                },
                gun,
            );
        }
    }
    for (_, mut drum) in drums {
        if !drum.kind.is_flat() && drum.center().distance(at) < reach {
            drum.strike(damage);
        }
    }
    let gap = player.center().distance(at);
    if gap < reach && arena.line_of_sight(at, player.center()) {
        let share = 1.0 - gap / reach;
        player.velocity += (player.center() - at).normalize_or_zero() * blast::PUSH * share;
        player.hurt(
            damage * blast::SELF_DAMAGE * share * 0.5,
            "OWN BLAST",
            events,
        );
    }
}

/// Moves every projectile and settles what it meets.
pub fn fly(
    mut commands: Commands,
    mut shots: Query<(Entity, &mut Shot)>,
    enemies: Foes,
    mut drums: Query<(Entity, &mut Prop)>,
    bolts: Query<(Entity, &Bolt)>,
    arena: Res<Arena>,
    mut player: ResMut<Player>,
    mut blows: ResMut<Blows>,
    mut events: MessageWriter<SimEvent>,
) {
    let player = &mut *player;
    for (entity, mut shot) in &mut shots {
        shot.age += DT;
        shot.life -= DT;
        shot.previous = shot.pos;

        if let Some(host) = shot.stuck {
            if let Some((_, _, body)) = host.and_then(|h| enemies.get(h).ok()) {
                shot.pos = body.center();
            }
            if shot.life <= 0.0 {
                let (pos, damage, gun) = (shot.pos, shot.damage, shot.gun);
                commands.entity(entity).despawn();
                explode(
                    pos,
                    3.5,
                    damage,
                    gun,
                    &arena,
                    &enemies,
                    &mut drums,
                    player,
                    &mut blows,
                    &mut events,
                );
            }
            continue;
        }

        steer(&mut shot, &enemies, player, &arena);
        let drop = shot.gravity() * DT;
        shot.velocity.y -= drop;
        let step = shot.velocity * DT;
        let length = step.length();
        let dir = Dir3::new(step).unwrap_or(Dir3::NEG_Z);

        // A skull that is guarding swallows enemy fire.
        if shot.kind == ShotKind::Skull && shot.returning {
            for (bolt_entity, bolt) in &bolts {
                if bolt.pos.distance(shot.pos) < 0.9 {
                    commands.entity(bolt_entity).despawn();
                }
            }
        }

        let wall = arena.surface(shot.pos, dir, length + shot.radius() * 0.3);
        let reach = wall.map_or(length, |(d, _)| d.min(length));
        let ray = RayCast3d::new(shot.pos, dir, reach.max(0.001));
        let grow = shot.radius();
        let mut met: Vec<(f32, Entity)> = enemies
            .iter()
            .filter(|(e, foe, _)| !foe.dead && !shot.struck.contains(e))
            .filter_map(|(e, _, body)| {
                let aabb = body_aabb(
                    body.pos - Vec3::Y * grow,
                    body.radius + grow,
                    body.height + 2.0 * grow,
                );
                ray.aabb_intersection_at(&aabb).map(|d| (d, e))
            })
            .collect();
        met.sort_by(|a, b| a.0.total_cmp(&b.0));

        let mut struck_drum = false;
        for (_, mut drum) in &mut drums {
            let spec = drum.kind.spec();
            let aabb = body_aabb(drum.pos, spec.radius, spec.height);
            if !drum.kind.is_flat() && ray.aabb_intersection_at(&aabb).is_some() {
                drum.strike(shot.damage);
                struck_drum = true;
            }
        }

        let mut spent = struck_drum && !matches!(shot.kind, ShotKind::Orb | ShotKind::Saw);
        for (distance, foe) in met {
            if spent {
                break;
            }
            let Ok((_, enemy, body)) = enemies.get(foe) else {
                continue;
            };
            let at = shot.pos + *dir * distance;
            let hit = Hit {
                amount: shot.damage,
                at,
                dir: *dir,
                force: shot.gun.frame.spec().force,
                explosive: false,
            };
            match shot.kind {
                ShotKind::Slag => {
                    shot.pos = at;
                    spent = true;
                }
                ShotKind::Limpet => {
                    shot.pos = body.center();
                    shot.stuck = Some(Some(foe));
                    break;
                }
                ShotKind::Saw | ShotKind::Orb => {
                    shot.struck.push(foe);
                    blows.add_aimed(foe, hit, shot.gun, enemy, body);
                }
                ShotKind::Spike => {
                    shot.struck.push(foe);
                    blows.add_aimed(foe, hit, shot.gun, enemy, body);
                    // Small things are pinned where they stand.
                    if enemy.species.spec().cost <= 2
                        && let Some(blow) = blows.0.last_mut()
                    {
                        blow.stun = 1.6;
                    }
                    spent = true;
                }
                ShotKind::Harpoon => {
                    blows.add_aimed(foe, hit, shot.gun, enemy, body);
                    player.arsenal.tethered = Some(foe);
                    spent = true;
                }
                ShotKind::Skull => {
                    blows.add_aimed(foe, hit, shot.gun, enemy, body);
                    shot.struck.push(foe);
                    // It backs off to bite again.
                    shot.velocity = -shot.velocity * 0.6 + Vec3::Y * 4.0;
                    break;
                }
                ShotKind::Scrap => {
                    blows.add_aimed(foe, hit, shot.gun, enemy, body);
                    spent = true;
                }
                ShotKind::Flare | ShotKind::Dart => {
                    blows.add_aimed(foe, hit, shot.gun, enemy, body);
                    if let Some(blow) = blows.0.last_mut() {
                        blow.stun = shot.stun;
                    }
                    spent = true;
                }
                ShotKind::Rocket | ShotKind::Weight => {
                    shot.pos = at;
                    spent = true;
                }
            }
        }

        // The orb burns all it can see as it goes.
        if shot.kind == ShotKind::Orb
            && ((shot.age * 4.0) as u32) != (((shot.age - DT) * 4.0) as u32)
        {
            for (foe, enemy, body) in &enemies {
                if !enemy.dead
                    && body.center().distance(shot.pos) < 9.0
                    && arena.line_of_sight(shot.pos, body.center())
                {
                    events.write(SimEvent::Arc {
                        from: shot.pos,
                        to: body.center(),
                    });
                    let hit = Hit {
                        amount: shot.damage * player.potency(&shot.gun),
                        at: body.center(),
                        dir: (body.center() - shot.pos).normalize_or_zero(),
                        force: 1.0,
                        explosive: false,
                    };
                    blows.spill(foe, hit, shot.gun);
                }
            }
        }

        if !spent && shot.stuck.is_none() {
            match wall {
                Some((distance, normal)) if distance <= length + 0.05 => {
                    let at = shot.pos + *dir * distance;
                    if shot.bounces > 0 {
                        shot.bounces -= 1;
                        shot.velocity = shot.velocity.reflect(normal);
                        shot.pos = at + normal * 0.06;
                        shot.struck.clear();
                        events.write(SimEvent::GrenadeBounced { pos: at });
                    } else {
                        shot.pos = at + normal * 0.05;
                        match shot.kind {
                            ShotKind::Limpet => shot.stuck = Some(None),
                            ShotKind::Skull => shot.velocity = shot.velocity.reflect(normal),
                            ShotKind::Saw => shot.returning = true,
                            _ => spent = true,
                        }
                    }
                }
                _ => shot.pos += step,
            }
        }

        if shot.kind == ShotKind::Saw && shot.returning && shot.pos.distance(player.eye()) < 1.2 {
            spent = true;
        }
        // A blade walled off from its thrower gives up.
        if shot.kind == ShotKind::Saw && shot.age > SAW_LIMIT {
            spent = true;
        }
        if shot.life <= 0.0 && shot.stuck.is_none() {
            spent = true;
        }
        if spent {
            commands.entity(entity).despawn();
            if matches!(shot.kind, ShotKind::Rocket | ShotKind::Weight) {
                explode(
                    shot.pos,
                    3.2,
                    shot.damage,
                    shot.gun,
                    &arena,
                    &enemies,
                    &mut drums,
                    player,
                    &mut blows,
                    &mut events,
                );
            }
            if shot.kind == ShotKind::Slag {
                let (pos, damage, gun) = (shot.pos, shot.damage, shot.gun);
                explode(
                    pos,
                    3.0,
                    damage,
                    gun,
                    &arena,
                    &enemies,
                    &mut drums,
                    player,
                    &mut blows,
                    &mut events,
                );
                commands.spawn(Patch {
                    pos: pos.with_y(arena.floor_at(pos)),
                    radius: 2.4,
                    life: 5.0,
                    damage: damage * 0.5 * player.potency(&gun),
                    kind: PatchKind::Slag,
                    gun,
                    tick: 0.25,
                });
            }
        }
    }
}

/// Homing, returning and the skulls' hunting.
fn steer(shot: &mut Shot, enemies: &Foes, player: &Player, arena: &Arena) {
    let speed = shot.velocity.length();
    if shot.kind == ShotKind::Rocket && player.arsenal.guiding {
        let want = *player.look() * speed;
        shot.velocity = shot.velocity.lerp(want, (DT * 5.0).min(1.0));
        return;
    }
    if shot.kind == ShotKind::Saw && (shot.returning || shot.age > 0.7) {
        if !shot.returning {
            shot.returning = true;
            shot.struck.clear();
        }
        let home = (player.eye() - Vec3::Y * 0.4 - shot.pos).normalize_or_zero() * speed.max(24.0);
        shot.velocity = shot.velocity.lerp(home, (DT * 9.0).min(1.0));
        shot.life = shot.life.max(0.5);
        return;
    }
    let seek = match shot.kind {
        ShotKind::Skull => 6.0,
        _ if shot.gun.barrel == Some(Barrel::Crooked) => 4.0,
        _ => return,
    };
    if shot.kind == ShotKind::Skull && shot.returning {
        let turn = shot.age * 4.0;
        let goal = player.center() + Vec3::new(turn.cos(), 0.3, turn.sin()) * 1.6;
        shot.velocity = (goal - shot.pos) * 6.0;
        return;
    }
    let target = enemies
        .iter()
        .filter(|(e, foe, b)| {
            !foe.dead
                && !shot.struck.contains(e)
                && b.center().distance(shot.pos) < 14.0
                && arena.line_of_sight(shot.pos, b.center())
        })
        .min_by(|a, b| {
            let d = |body: &Body| body.center().distance_squared(shot.pos);
            d(a.2).total_cmp(&d(b.2))
        });
    match target {
        Some((_, _, body)) => {
            let want = (body.center() - shot.pos).normalize_or_zero() * speed.max(12.0);
            shot.velocity = shot.velocity.lerp(want, (DT * seek).min(1.0));
        }
        // With nothing left it has not bitten, it may bite again.
        None if shot.kind == ShotKind::Skull && shot.age.fract() < DT => shot.struck.clear(),
        None => {}
    }
}

/// Speed each kind leaves the muzzle at.
pub fn speed(frame: Frame) -> f32 {
    match frame {
        Frame::Spiker => 45.0,
        Frame::Mortar => 26.0,
        Frame::Ripsaw => 28.0,
        Frame::Harpoon => 55.0,
        Frame::Lodestone => 30.0,
        Frame::Limpet => 24.0,
        Frame::Choir => 12.0,
        Frame::Crucible => 9.0,
        Frame::Flare => 26.0,
        Frame::Arbalest => 48.0,
        Frame::Stovepipe => 20.0,
        Frame::Anvil => 22.0,
        _ => 30.0,
    }
}
