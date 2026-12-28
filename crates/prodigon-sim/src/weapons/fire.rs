//! Triggers: what each weapon type does on its primary and secondary fire.

use bevy::{ecs::system::SystemParam, prelude::*, shape::RayCast3d};

use super::kit::{COMBO_TIME, Melee};
use super::{
    Arsenal, SLOTS,
    gun::{Action, Barrel as Muzzle, CRUCIBLE_CHARGE, Delivery, Frame, Gun, Twist},
    resolve::{Blows, Patch, PatchKind},
    shots::{self, Shot, ShotKind, explode},
};
use crate::props::Prop;
use crate::world::Rules;
use crate::{
    SimRng,
    arena::Arena,
    enemy::{AiState, Body, Enemy, Hit, Role},
    events::SimEvent,
    gear::Relic,
    hazards::{Bolt, Grenade},
    input::PlayerInput,
    physics::body_aabb,
    player::Player,
    tuning::{DT, grenade, melee},
};

/// Seconds between the rounds of a burst.
const BURST_GAP: f32 = 0.06;

/// Rounds a fanned pistol throws.
const FAN: u32 = 6;

type Targets<'w, 's> = Query<'w, 's, (Entity, &'static mut Enemy, &'static Body)>;

/// Everything in the world a weapon can touch.
#[derive(SystemParam)]
pub struct Rack<'w, 's> {
    commands: Commands<'w, 's>,
    enemies: Targets<'w, 's>,
    drums: Query<'w, 's, (Entity, &'static mut Prop)>,
    shots: Query<'w, 's, (Entity, &'static mut Shot)>,
    patches: Query<'w, 's, &'static mut Patch>,
    bolts: Query<'w, 's, (Entity, &'static Bolt)>,
    blows: ResMut<'w, Blows>,
    rng: ResMut<'w, SimRng>,
    events: MessageWriter<'w, SimEvent>,
}

/// Where the shot is coming from.
#[derive(Clone, Copy)]
struct Aim {
    eye: Vec3,
    look: Dir3,
    /// Level direction of the body.
    forward: Vec3,
}

/// What one line ran into first.
#[derive(Clone, Copy)]
enum Struck {
    Enemy(Entity),
    Barrel(Entity),
}

/// Handles switching, firing, gun-bash and grenades.
pub fn arsenal(
    input: Res<PlayerInput>,
    arena: Res<Arena>,
    mut player: ResMut<Player>,
    mut rack: Rack,
) {
    let player = &mut *player;
    tick(&mut player.arsenal);

    for slot in 0..SLOTS {
        let arsenal = &mut player.arsenal;
        if input.pressed(|b| b.weapon[slot])
            && arsenal.current != slot
            && arsenal.guns[slot].is_some()
        {
            arsenal.current = slot;
            // A clumsy weapon takes longer to bring up.
            let swap = arsenal.gun().swap_time();
            arsenal.cooldowns[slot] = arsenal.cooldowns[slot].max(swap);
            arsenal.queued = 0;
            arsenal.wind = 0.0;
            arsenal.pressure = 0.0;
            arsenal.tethered = None;
            arsenal.caught = 0;
            arsenal.patience = 0;
            rack.events.write(SimEvent::WeaponSwitched);
        }
    }

    let slot = player.arsenal.current;
    let gun = player.arsenal.gun();
    let spec = gun.frame.spec();
    player.arsenal.zoomed =
        matches!(gun.frame, Frame::Lance | Frame::Longnail) && input.held.secondary;
    player.arsenal.guiding = gun.frame == Frame::Stovepipe && input.held.secondary;
    // Rotary guns cool once left alone.
    if !input.held.fire {
        player.arsenal.heat = (player.arsenal.heat - DT * 0.6).max(0.0);
    }
    let aim = Aim {
        eye: player.eye(),
        look: player.look(),
        forward: Vec3::new(-player.yaw.sin(), 0.0, -player.yaw.cos()),
    };
    let mut haste = 1.0;
    if player.arsenal.haste > 0.0 {
        haste *= 0.5;
    }
    if gun.twist == Some(Twist::Slider) && player.slide > 0.0 {
        haste *= 0.6;
    }
    // The bash is a commitment: no firing during the first part of its cooldown.
    let free = !player.arsenal.holstered
        && player.arsenal.melee < player.arsenal.blade.spec().cooldown * 0.6;

    if player.arsenal.queued > 0 {
        player.arsenal.queue_timer -= DT;
        if player.arsenal.queue_timer <= 0.0 {
            player.arsenal.queued -= 1;
            player.arsenal.queue_timer = BURST_GAP;
            let spread = player.arsenal.queue_spread;
            round(&mut rack, &arena, player, gun, aim, 1.0, spread);
        }
    }

    let held = free && input.held.fire;
    let wound = gun.action == Some(Action::WindUp);
    player.arsenal.wind = if wound && held {
        (player.arsenal.wind + DT / 1.5).min(1.0)
    } else {
        0.0
    };

    let ready = player.arsenal.cooldowns[slot] <= 0.0;
    let charged = gun.frame != Frame::Crucible || player.arsenal.crucible >= CRUCIBLE_CHARGE;
    let mut fired = None;
    if gun.frame.charges() {
        // Held to drive it, and let go to fire.
        if held && ready {
            player.arsenal.pressure = (player.arsenal.pressure + DT).min(1.2);
        }
        let pressure = player.arsenal.pressure;
        if ready && pressure > 0.0 && !input.held.fire {
            fired = Some(1.0 + 1.5 * pressure / 1.2);
            player.arsenal.pressure = 0.0;
        }
    } else if gun.action == Some(Action::Pressure) {
        // Builds while held and lets go when released or full.
        if held && ready {
            player.arsenal.pressure += DT;
        }
        let full = gun.cooldown();
        let pressure = player.arsenal.pressure;
        if ready && pressure > 0.0 && (!input.held.fire || pressure >= full) {
            fired = Some(0.8 + 1.2 * (pressure / full).min(1.0));
            player.arsenal.pressure = 0.0;
        }
    } else if held && ready && charged {
        fired = Some(1.0);
    }
    // A boiling drill has to cool before it bites again.
    if gun.frame == Frame::Drill && player.arsenal.heat >= 1.0 {
        fired = None;
    }

    if let Some(mut power) = fired
        && charged
    {
        let mut cooldown = gun.cooldown() * haste;
        if wound {
            cooldown *= 1.4 - 0.6 * player.arsenal.wind;
        }
        if matches!(gun.frame, Frame::Thresher | Frame::Drill) {
            // The hotter the rotor, the faster it turns.
            if gun.frame == Frame::Thresher {
                cooldown *= 1.6 - player.arsenal.heat;
                player.velocity.x *= 0.93;
                player.velocity.z *= 0.93;
            }
            player.arsenal.heat = (player.arsenal.heat + gun.cooldown() * 0.35).min(1.0);
        }
        if gun.frame == Frame::Hopper {
            // Loaded with the fallen it hits half again as hard.
            if player.arsenal.chunks > 0 {
                player.arsenal.chunks -= 1;
                power *= 1.5;
            }
        }
        player.arsenal.cooldowns[slot] = cooldown;
        player.arsenal.shots += 1;
        let count = player.arsenal.shots;
        if gun.twist == Some(Twist::Patience) {
            // Five misses, and the pull that hits.
            player.arsenal.patience = (player.arsenal.patience + 1).min(6);
        }
        if gun.action == Some(Action::Alternating) {
            power *= if count.is_multiple_of(2) { 1.5 } else { 0.5 };
        }
        round(&mut rack, &arena, player, gun, aim, power, 0.0);
        let stutter = gun.twist == Some(Twist::Stutter) && count.is_multiple_of(10);
        if gun.action == Some(Action::Burst) || stutter {
            player.arsenal.queued = 2;
            player.arsenal.queue_timer = BURST_GAP;
            player.arsenal.queue_spread = 0.0;
        }
        if gun.twist == Some(Twist::FinalWord) && count.is_multiple_of(5) {
            let at = aimed(&rack, &arena, aim, gun.range());
            explode(
                at,
                3.0,
                gun.damage() * 1.5,
                gun,
                &arena,
                &rack.enemies,
                &mut rack.drums,
                player,
                &mut rack.blows,
                &mut rack.events,
            );
        }
        if gun.twist == Some(Twist::Airborne) && !player.grounded {
            player.velocity -= *aim.look * 3.0;
        }
        if gun.frame == Frame::Crucible {
            player.arsenal.crucible = 0;
        }
    }

    let secondary_ready = free && !player.arsenal.laden && player.arsenal.secondary[slot] <= 0.0;
    let again = spec.secondary_cooldown * haste;
    if gun.frame == Frame::Lodestone && !player.arsenal.laden {
        catch(&mut rack, player, gun, aim, input.held.secondary && free);
    } else if secondary_ready
        && (input.pressed(|b| b.secondary) || gun.frame == Frame::Twinspit && input.held.secondary)
        && secondary(&mut rack, &arena, player, gun, aim)
    {
        player.arsenal.secondary[slot] = again;
    }

    bash(&mut rack, &arena, &input, player, gun, aim);

    player.arsenal.execution_in_reach = rack
        .enemies
        .iter()
        .any(|(_, e, body)| e.role != Role::Fodder && reaches(&arena, player, aim, body));

    if free
        && input.pressed(|b| b.grenade)
        && player.arsenal.grenade <= 0.0
        && let Some(kind) = player.arsenal.nade
    {
        // Upgrades shorten the wait by a fixed amount for every kind.
        let quick = grenade::COOLDOWN - player.arsenal.grenade_wait;
        player.arsenal.grenade = (kind.cooldown() - quick) * Rules::factor(player.rules.nade);
        // Never spawn beyond a wall the thrower is pressed against.
        let ahead = arena
            .raycast(aim.eye, aim.look, 0.65)
            .map_or(0.5, |hit| (hit - 0.15).max(0.0));
        rack.commands.spawn(Grenade {
            pos: aim.eye + *aim.look * ahead,
            velocity: *aim.look * grenade::SPEED + Vec3::Y * grenade::LIFT,
            fuse: grenade::FUSE,
            kind,
        });
        rack.events.write(SimEvent::GrenadeThrown);
    }
}

fn tick(arsenal: &mut Arsenal) {
    arsenal.combo_left = (arsenal.combo_left - DT).max(0.0);
    for timer in arsenal
        .cooldowns
        .iter_mut()
        .chain(&mut arsenal.secondary)
        .chain([&mut arsenal.melee, &mut arsenal.grenade, &mut arsenal.haste])
    {
        *timer = (*timer - DT).max(0.0);
    }
}

/// One discharge of the weapon.
fn round(
    rack: &mut Rack,
    arena: &Arena,
    player: &mut Player,
    gun: Gun,
    aim: Aim,
    power: f32,
    spread: f32,
) {
    rack.events.write(SimEvent::Fired { frame: gun.frame });
    let spread = gun.spread() + spread;
    match gun.frame.spec().delivery {
        Delivery::Ray => {
            // These two throw the shooter as well as what is shot.
            if gun.frame == Frame::Doorknocker {
                player.velocity -= *aim.look * 9.0;
            }
            // Firing the Boiler in the air throws the shooter backwards.
            if gun.frame == Frame::Boiler && !player.grounded {
                player.velocity -= *aim.look * 4.5;
            }
            for _ in 0..gun.pellets() {
                let mut dir = scatter(aim.look, spread, &mut rack.rng);
                // The fan is flat: wide across, thin up and down.
                if gun.frame == Frame::Fan {
                    let flat = Vec3::new(dir.x, dir.y * 0.2 + aim.look.y * 0.8, dir.z);
                    dir = Dir3::new(flat).unwrap_or(dir);
                }
                if gun.barrel == Some(Muzzle::Crooked) {
                    dir = bent(rack, arena, aim.eye, dir, gun.range());
                }
                line(rack, arena, gun, aim.eye, dir, power);
            }
        }
        Delivery::Shot => {
            let count = gun
                .pellets()
                .max(if gun.frame == Frame::Choir { 1 } else { 0 });
            for i in 0..count {
                let extra = if i > 0 { 0.04 } else { 0.0 };
                let dir = scatter(aim.look, spread + extra, &mut rack.rng);
                launch(rack, arena, gun, aim.eye, dir, gun.damage() * power);
            }
        }
        Delivery::Chain => arc(rack, arena, gun, aim, power),
        Delivery::Cone => sweep(rack, arena, player, gun, aim, power),
    }
}

fn launch(rack: &mut Rack, arena: &Arena, gun: Gun, eye: Vec3, dir: Dir3, damage: f32) {
    let kind = match gun.frame {
        Frame::Spiker => ShotKind::Spike,
        Frame::Mortar => ShotKind::Slag,
        Frame::Ripsaw => ShotKind::Saw,
        Frame::Harpoon => ShotKind::Harpoon,
        Frame::Limpet => ShotKind::Limpet,
        Frame::Choir => ShotKind::Skull,
        Frame::Crucible => ShotKind::Orb,
        Frame::Flare => ShotKind::Flare,
        Frame::Arbalest => ShotKind::Dart,
        Frame::Stovepipe => ShotKind::Rocket,
        Frame::Anvil => ShotKind::Weight,
        _ => ShotKind::Scrap,
    };
    let lift = match kind {
        ShotKind::Slag => 3.0,
        ShotKind::Limpet => 2.0,
        ShotKind::Scrap => 1.0,
        _ => 0.0,
    };
    // Never start beyond a wall the shooter is pressed against.
    let ahead = arena
        .raycast(eye, dir, 0.8)
        .map_or(0.6, |hit| (hit - 0.2).max(0.0));
    let mut velocity = *dir * shots::speed(gun.frame) + Vec3::Y * lift;
    let mut from = eye + *dir * ahead - Vec3::Y * 0.15;
    if kind == ShotKind::Weight {
        // It appears above the spot looked at and drops straight down.
        let spot = aimed(
            rack,
            arena,
            Aim {
                eye,
                look: dir,
                forward: *dir,
            },
            gun.range(),
        );
        let room = arena
            .raycast(spot + Vec3::Y * 0.3, Dir3::Y, 9.0)
            .unwrap_or(9.0);
        from = spot + Vec3::Y * (room - 0.2).max(0.3);
        velocity = Vec3::Y * -shots::speed(gun.frame);
    }
    let mut shot = Shot::new(kind, gun, from, velocity, damage);
    if matches!(kind, ShotKind::Slag | ShotKind::Rocket) {
        shot.life = 3.0;
    }
    rack.commands.spawn(shot);
}

/// An instant line, which a twist may let bounce once.
fn line(rack: &mut Rack, arena: &Arena, gun: Gun, eye: Vec3, dir: Dir3, power: f32) {
    let spec = gun.frame.spec();
    let pierce = gun.frame == Frame::Lance;
    let mut from = eye;
    let mut dir = dir;
    let mut range = gun.range();
    let bounces = u32::from(gun.twist == Some(Twist::Ricochet));
    for _ in 0..=bounces {
        let level = arena.surface(from, dir, range);
        let wall = level.map_or(range, |(d, _)| d);
        let ray = RayCast3d::new(from, dir, wall.max(0.001));
        let mut hits: Vec<(f32, Struck)> = rack
            .enemies
            .iter()
            .filter_map(|(entity, _, body)| {
                let aabb = body_aabb(body.pos, body.radius, body.height);
                ray.aabb_intersection_at(&aabb)
                    .map(|d| (d, Struck::Enemy(entity)))
            })
            .chain(rack.drums.iter().filter_map(|(entity, drum)| {
                if drum.kind.is_flat() {
                    return None;
                }
                let spec = drum.kind.spec();
                let aabb = body_aabb(drum.pos, spec.radius, spec.height);
                ray.aabb_intersection_at(&aabb)
                    .map(|d| (d, Struck::Barrel(entity)))
            }))
            .collect();
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        if !pierce {
            hits.truncate(1);
        }
        let stopped = !pierce && !hits.is_empty();
        let (end, surface) = match hits.first() {
            Some(&(d, _)) if !pierce => (d, None),
            _ => (wall, level.map(|(_, n)| n)),
        };
        for (d, struck) in hits {
            match struck {
                Struck::Enemy(entity) => {
                    if let Ok((_, enemy, body)) = rack.enemies.get(entity) {
                        let hit = Hit {
                            amount: gun.damage() * power,
                            at: from + *dir * d,
                            dir: *dir,
                            force: spec.force,
                            explosive: false,
                        };
                        rack.blows.add_aimed(entity, hit, gun, enemy, body);
                    }
                }
                Struck::Barrel(entity) => {
                    if let Ok((_, mut drum)) = rack.drums.get_mut(entity) {
                        drum.strike(gun.damage() * power);
                    }
                }
            }
        }
        let to = from + *dir * end;
        rack.events.write(SimEvent::Shot {
            frame: gun.frame,
            from,
            to,
            surface,
        });
        let Some(normal) = surface.filter(|_| !stopped) else {
            break;
        };
        range -= end;
        from = to + normal * 0.03;
        match Dir3::new(dir.reflect(normal)) {
            Ok(reflected) if range > 1.0 => dir = reflected,
            _ => break,
        }
    }
}

/// Lightning to the enemy nearest the aim, then on to its neighbours.
fn arc(rack: &mut Rack, arena: &Arena, gun: Gun, aim: Aim, power: f32) {
    let first = rack
        .enemies
        .iter()
        .filter(|(_, e, b)| {
            let to = b.center() - aim.eye;
            !e.dead
                && to.length() < gun.range()
                && to.normalize_or_zero().dot(*aim.look) > 0.93
                && arena.line_of_sight(aim.eye, b.center())
        })
        .max_by(|a, b| {
            let score = |body: &Body| (body.center() - aim.eye).normalize_or_zero().dot(*aim.look);
            score(a.2).total_cmp(&score(b.2))
        })
        .map(|(e, _, b)| (e, b.center()));
    let muzzle = aim.eye + *aim.look * 0.6 - Vec3::Y * 0.2;
    let Some(mut link) = first else {
        let miss = aim.eye + *aim.look * 4.0;
        rack.events.write(SimEvent::Arc {
            from: muzzle,
            to: miss,
        });
        return;
    };
    let mut from = muzzle;
    let mut struck = Vec::new();
    let mut amount = gun.damage() * power;
    for _ in 0..4 {
        let (entity, at) = link;
        struck.push(entity);
        rack.events.write(SimEvent::Arc { from, to: at });
        let hit = Hit {
            amount,
            at,
            dir: (at - from).normalize_or_zero(),
            force: gun.frame.spec().force,
            explosive: false,
        };
        rack.blows.add(entity, hit, gun);
        from = at;
        amount *= 0.6;
        let next = rack
            .enemies
            .iter()
            .filter(|(e, foe, b)| {
                !foe.dead
                    && !struck.contains(e)
                    && b.center().distance(at) < 6.0
                    && arena.line_of_sight(at, b.center())
            })
            .min_by(|a, b| {
                let d = |body: &Body| body.center().distance_squared(at);
                d(a.2).total_cmp(&d(b.2))
            });
        let Some((e, _, b)) = next else { break };
        link = (e, b.center());
    }
}

/// Every enemy in a cone in front.
fn sweep(rack: &mut Rack, arena: &Arena, player: &mut Player, gun: Gun, aim: Aim, power: f32) {
    let range = gun.range();
    let (cone, stun) = match gun.frame {
        Frame::Toll => (0.6, 0.6),
        Frame::Ram => (0.6, 0.3),
        Frame::Drill => (0.9, 0.0),
        _ => (0.86, 0.0),
    };
    let inside = |at: Vec3, radius: f32| {
        let to = at - aim.eye;
        to.length() - radius < range
            && (to.normalize_or_zero().dot(*aim.look) > cone || to.length() < radius + 1.0)
            && arena.line_of_sight(aim.eye, at)
    };
    for (entity, foe, body) in &rack.enemies {
        if foe.dead || !inside(body.center(), body.radius) {
            continue;
        }
        let mut amount = gun.damage() * power;
        // A punch into a wall hurts more.
        if gun.frame == Frame::Ram && arena.raycast(body.center(), aim.look, 2.5).is_some() {
            amount *= 1.5;
        }
        let hit = Hit {
            amount,
            at: body.center(),
            dir: *aim.look,
            force: gun.frame.spec().force,
            // A drill goes through shields and plate.
            explosive: gun.frame == Frame::Drill,
        };
        rack.blows.add(entity, hit, gun);
        if stun > 0.0
            && let Some(blow) = rack.blows.0.last_mut()
        {
            blow.stun = stun;
        }
    }
    for (_, mut drum) in &mut rack.drums {
        if !drum.kind.is_flat() && inside(drum.center(), drum.kind.spec().radius) {
            drum.strike(gun.damage() * power);
        }
    }
    match gun.frame {
        Frame::Furnace => {
            // The flame lights spilled fuel.
            for mut patch in &mut rack.patches {
                if patch.kind == PatchKind::Fuel && inside(patch.pos + Vec3::Y * 0.3, patch.radius)
                {
                    patch.kind = PatchKind::Slag;
                    patch.life = 5.0;
                    patch.tick = 0.0;
                }
            }
        }
        Frame::Ram => {
            player.velocity += aim.forward * 3.0;
        }
        _ => {}
    }
}

/// The secondary fire. False if there was nothing for it to do.
fn secondary(rack: &mut Rack, arena: &Arena, player: &mut Player, gun: Gun, aim: Aim) -> bool {
    match gun.frame {
        Frame::Stub => {
            player.arsenal.queued = FAN;
            player.arsenal.queue_timer = 0.0;
            player.arsenal.queue_spread = 0.07;
            player.arsenal.cooldowns[player.arsenal.current] = BURST_GAP * FAN as f32 + 0.2;
        }
        Frame::Riveter => {
            player.arsenal.cooldowns[player.arsenal.current] = gun.cooldown() * 2.0;
            for _ in 0..3 {
                round(rack, arena, player, gun, aim, 1.0, 0.0);
            }
        }
        Frame::Boiler => {
            for (entity, foe, body) in &rack.enemies {
                let to = body.center() - aim.eye;
                if !foe.dead
                    && to.length() < 5.0
                    && to.normalize_or_zero().dot(*aim.look) > 0.6
                    && arena.line_of_sight(aim.eye, body.center())
                {
                    let hit = Hit {
                        amount: 4.0,
                        at: body.center(),
                        dir: *aim.look,
                        force: 22.0,
                        explosive: false,
                    };
                    rack.blows.add(entity, hit, gun);
                    if let Some(blow) = rack.blows.0.last_mut() {
                        blow.stun = 0.5;
                    }
                }
            }
            rack.events.write(SimEvent::Melee { hit: false });
        }
        Frame::Spiker => {
            let mut any = false;
            for (entity, mut foe, body) in &mut rack.enemies {
                if foe.spikes == 0 || foe.dead {
                    continue;
                }
                any = true;
                let hit = Hit {
                    amount: gun.damage() * foe.spikes.min(8) as f32 * player.potency(&gun),
                    at: body.center(),
                    dir: (aim.eye - body.center()).normalize_or_zero(),
                    force: 6.0,
                    explosive: false,
                };
                foe.spikes = 0;
                rack.blows.spill(entity, hit, gun);
            }
            return any;
        }
        Frame::Mortar | Frame::Limpet | Frame::Ripsaw | Frame::Choir => {
            let mut any = false;
            for (_, mut shot) in &mut rack.shots {
                if shot.gun.frame != gun.frame {
                    continue;
                }
                any = true;
                match shot.kind {
                    // Burst where it is.
                    ShotKind::Slag => shot.life = 0.0,
                    ShotKind::Limpet => {
                        shot.life = 0.0;
                        shot.stuck = shot.stuck.or(Some(None));
                    }
                    _ => {
                        // Only the first recall buys a skull more time.
                        if shot.kind == ShotKind::Skull && !shot.returning {
                            shot.life = 6.0;
                        }
                        shot.returning = true;
                        shot.struck.clear();
                    }
                }
            }
            return any;
        }
        Frame::ArcCoil => {
            let at = aimed(rack, arena, aim, gun.range());
            let pos = at.with_y(arena.floor_at(at + Vec3::Y * 0.2));
            rack.commands.spawn(Patch {
                pos,
                radius: 8.0,
                life: 8.0,
                damage: gun.damage() * player.potency(&gun),
                kind: PatchKind::Rod,
                gun,
                tick: 0.2,
            });
        }
        Frame::Furnace => {
            let at = aimed(rack, arena, aim, 9.0);
            let pos = at.with_y(arena.floor_at(at + Vec3::Y * 0.2));
            rack.commands.spawn(Patch {
                pos,
                radius: 2.6,
                life: 12.0,
                damage: 40.0 * gun.damage_scale() * player.potency(&gun),
                kind: PatchKind::Fuel,
                gun,
                tick: 0.0,
            });
        }
        Frame::Harpoon => {
            let Some((_, foe, body)) = player
                .arsenal
                .tethered
                .and_then(|t| rack.enemies.get(t).ok())
                .filter(|(_, foe, _)| !foe.dead)
            else {
                return false;
            };
            let entity = player.arsenal.tethered.unwrap_or(Entity::PLACEHOLDER);
            let to = player.pos - body.pos;
            if foe.species.spec().mass <= 1.2 {
                let hit = Hit {
                    amount: 10.0 * player.potency(&gun),
                    at: body.center(),
                    dir: to.normalize_or_zero(),
                    force: (to.length() * 3.0).min(30.0),
                    explosive: false,
                };
                rack.blows.spill(entity, hit, gun);
                if let Some(blow) = rack.blows.0.last_mut() {
                    blow.stun = 0.8;
                }
            } else {
                player.velocity += -to.normalize_or_zero() * 22.0 + Vec3::Y * 4.0;
            }
            player.arsenal.tethered = None;
        }
        Frame::Ram => {
            player.velocity += aim.forward * 24.0;
        }
        Frame::Toll => {
            for (entity, mut foe, body) in &mut rack.enemies {
                let away = body.center() - player.center();
                if foe.dead || away.length() > 7.0 || !arena.line_of_sight(aim.eye, body.center()) {
                    continue;
                }
                foe.stagger();
                let hit = Hit {
                    amount: 8.0 * player.potency(&gun),
                    at: body.center(),
                    dir: away.normalize_or_zero(),
                    force: 26.0,
                    explosive: false,
                };
                rack.blows.spill(entity, hit, gun);
            }
            rack.events.write(SimEvent::Explosion {
                pos: player.center(),
            });
        }
        Frame::Twinspit => round(rack, arena, player, gun, aim, 1.0, 0.01),
        Frame::Flare => {
            // Everything marked goes up at once.
            let mut any = false;
            for (entity, mut foe, body) in &mut rack.enemies {
                if foe.dead || foe.marked <= 0.0 {
                    continue;
                }
                any = true;
                foe.marked = 0.0;
                foe.burn = 3.0;
                foe.burn_damage = 6.0;
                let hit = Hit {
                    amount: 45.0 * gun.damage_scale() * player.potency(&gun),
                    at: body.center(),
                    dir: Vec3::Y,
                    force: 4.0,
                    explosive: true,
                };
                rack.blows.spill(entity, hit, gun);
                rack.events
                    .write(SimEvent::Explosion { pos: body.center() });
            }
            return any;
        }
        Frame::Coachlock => {
            player.arsenal.cooldowns[player.arsenal.current] = gun.cooldown();
            round(rack, arena, player, gun, aim, 1.3, 0.05);
            player.velocity -= *aim.look * 14.0;
        }
        Frame::Punch => {
            let mut any = false;
            for (entity, mut foe, body) in &mut rack.enemies {
                if foe.holes == 0 || foe.dead {
                    continue;
                }
                any = true;
                // Worth far more for a full card than for a few.
                let holes = foe.holes.min(10) as f32;
                foe.holes = 0;
                let hit = Hit {
                    amount: 4.0 * holes * holes * gun.damage_scale() * player.potency(&gun),
                    at: body.center(),
                    dir: (body.center() - aim.eye).normalize_or_zero(),
                    force: holes,
                    explosive: true,
                };
                rack.blows.spill(entity, hit, gun);
            }
            return any;
        }
        Frame::Thresher => {
            let heat = player.arsenal.heat;
            if heat < 0.2 {
                return false;
            }
            player.arsenal.heat = 0.0;
            for (entity, foe, body) in &rack.enemies {
                let away = body.center() - aim.eye;
                if foe.dead
                    || away.length() > 6.0
                    || away.normalize_or_zero().dot(*aim.look) < 0.6
                    || !arena.line_of_sight(aim.eye, body.center())
                {
                    continue;
                }
                let hit = Hit {
                    amount: 90.0 * heat * gun.damage_scale() * player.potency(&gun),
                    at: body.center(),
                    dir: away.normalize_or_zero(),
                    force: 14.0 * heat,
                    explosive: false,
                };
                rack.blows.spill(entity, hit, gun);
            }
            rack.events.write(SimEvent::Melee { hit: false });
        }
        Frame::Drill => player.velocity += aim.forward * 18.0,
        Frame::Doorknocker => {
            player.arsenal.cooldowns[player.arsenal.current] = gun.cooldown() * 1.5;
            round(rack, arena, player, gun, aim, 1.0, 0.0);
            round(rack, arena, player, gun, aim, 1.0, 0.06);
        }
        Frame::Fan => {
            for (entity, foe, body) in &rack.enemies {
                let away = body.center() - player.center();
                if foe.dead || away.length() > 8.0 || !arena.line_of_sight(aim.eye, body.center()) {
                    continue;
                }
                let hit = Hit {
                    amount: 40.0 * gun.damage_scale() * player.potency(&gun),
                    at: body.center(),
                    dir: away.normalize_or_zero(),
                    force: 8.0,
                    explosive: false,
                };
                rack.blows.spill(entity, hit, gun);
            }
            rack.events.write(SimEvent::Explosion {
                pos: player.center(),
            });
        }
        Frame::Bellows => {
            let mut any = false;
            for (entity, mut foe, body) in &mut rack.enemies {
                let to = body.center() - aim.eye;
                if foe.dead
                    || foe.slow <= 0.0
                    || to.length() > 10.0
                    || !arena.line_of_sight(aim.eye, body.center())
                {
                    continue;
                }
                any = true;
                foe.slow = 0.0;
                let hit = Hit {
                    amount: 75.0 * gun.damage_scale() * player.potency(&gun),
                    at: body.center(),
                    dir: to.normalize_or_zero(),
                    force: 10.0,
                    explosive: true,
                };
                rack.blows.spill(entity, hit, gun);
            }
            return any;
        }
        Frame::Hopper => {
            let count = std::mem::take(&mut player.arsenal.chunks);
            for _ in 0..count {
                let dir = scatter(aim.look, 0.12, &mut rack.rng);
                launch(rack, arena, gun, aim.eye, dir, gun.damage());
            }
            return count > 0;
        }
        Frame::Arbalest => {
            let dir = scatter(aim.look, 0.0, &mut rack.rng);
            let velocity = *dir * shots::speed(gun.frame);
            let mut shot = Shot::new(ShotKind::Dart, gun, aim.eye + *dir * 0.6, velocity, 20.0);
            shot.stun = 2.5;
            rack.commands.spawn(shot);
        }
        Frame::Prism => {
            // Marks whatever is nearest the aim for the beam to fork onto.
            let found = rack
                .enemies
                .iter()
                .filter(|(_, e, b)| {
                    !e.dead
                        && e.marked <= 0.0
                        && (b.center() - aim.eye).normalize_or_zero().dot(*aim.look) > 0.95
                        && arena.line_of_sight(aim.eye, b.center())
                })
                .map(|(e, _, _)| e)
                .next();
            let Some(Ok((_, mut foe, _))) = found.map(|e| rack.enemies.get_mut(e)) else {
                return false;
            };
            foe.marked = 6.0;
        }
        Frame::Anvil => {
            let flat = Vec3::new(aim.look.x, 0.0, aim.look.z).normalize_or_zero();
            for i in 0..3 {
                let along = *aim.look + flat * 0.25 * i as f32;
                let dir = Dir3::new(along).unwrap_or(aim.look);
                launch(rack, arena, gun, aim.eye, dir, gun.damage());
            }
        }
        Frame::Lance | Frame::Lodestone | Frame::Crucible | Frame::Longnail | Frame::Stovepipe => {
            return false;
        }
    }
    true
}

/// The Lodestone holds enemy fire while the button is down and throws it back.
fn catch(rack: &mut Rack, player: &mut Player, gun: Gun, aim: Aim, holding: bool) {
    if holding {
        for (entity, bolt) in &rack.bolts {
            let to = bolt.pos - aim.eye;
            if player.arsenal.caught < 8
                && to.length() < 3.0
                && to.normalize_or_zero().dot(*aim.look) > 0.3
            {
                player.arsenal.caught += 1;
                rack.commands.entity(entity).despawn();
                rack.events.write(SimEvent::BoltCaught);
            }
        }
        return;
    }
    let count = std::mem::take(&mut player.arsenal.caught);
    if count > 0 {
        rack.events.write(SimEvent::Fired { frame: gun.frame });
    }
    for _ in 0..count {
        let dir = scatter(aim.look, 0.05, &mut rack.rng);
        let velocity = *dir * 34.0;
        let damage = gun.damage() * 1.6;
        let shot = Shot::new(ShotKind::Scrap, gun, aim.eye + *dir * 0.6, velocity, damage);
        rack.commands.spawn(shot);
    }
}

/// Where a gun-bash or a dash would land.
fn reaches(arena: &Arena, player: &Player, aim: Aim, body: &Body) -> bool {
    let to = (body.pos - player.pos) * Vec3::new(1.0, 0.0, 1.0);
    to.length() - body.radius < player.arsenal.blade.spec().range
        && to.normalize_or_zero().dot(aim.forward) > melee::CONE_COS
        && (body.pos.y - player.pos.y).abs() < 2.0
        && arena.line_of_sight(aim.eye, body.center())
}

fn bash(
    rack: &mut Rack,
    arena: &Arena,
    input: &PlayerInput,
    player: &mut Player,
    gun: Gun,
    aim: Aim,
) {
    if !input.pressed(|b| b.melee) || player.arsenal.melee > 0.0 {
        return;
    }
    let blade = player.arsenal.blade;
    let spec = blade.spec();
    player.arsenal.melee = spec.cooldown;
    let count = if player.arsenal.combo_left > 0.0 {
        player.arsenal.combo + 1
    } else {
        1
    };
    let finisher = count >= 3;
    player.arsenal.combo = if finisher { 0 } else { count };
    player.arsenal.combo_left = spec.cooldown + COMBO_TIME;
    // The hammer's last blow lands all round.
    let quake = finisher && blade == Melee::Hammer;
    let mut hit = false;
    for (entity, mut foe, body) in &mut rack.enemies {
        let near = quake && body.pos.distance(player.pos) < 4.0;
        if foe.dead || !(near || reaches(arena, player, aim, body)) {
            continue;
        }
        hit = true;
        let punish = if foe.state == AiState::Recovery {
            melee::PUNISH
        } else {
            1.0
        };
        let deep = match blade {
            Melee::Cleaver if finisher => 3.0,
            _ if finisher => 1.5,
            _ => 1.0,
        };
        let throw = if finisher && blade == Melee::Fists {
            2.0
        } else {
            1.0
        };
        let away = if quake {
            (body.pos - player.pos).normalize_or_zero()
        } else {
            aim.forward
        };
        // A hook drags, but never past the one holding it.
        let pull = (body.pos.distance(player.pos) * 4.0).min(spec.force.abs());
        let (dir, force) = if spec.force < 0.0 {
            (-away, pull)
        } else {
            (away, spec.force * throw)
        };
        // The blow is its own: no part or twist of the gun rides on it.
        let wrath = if player.holds(Relic::Wrath) { 3.0 } else { 1.0 };
        rack.blows.spill(
            entity,
            Hit {
                amount: spec.damage * punish * deep * wrath * Rules::factor(player.rules.brawn),
                at: body.center(),
                dir,
                force,
                explosive: false,
            },
            Gun::default(),
        );
        if finisher
            && blade == Melee::Pike
            && !foe.species.is_boss()
            && let Some(blow) = rack.blows.0.last_mut()
        {
            blow.stun = 1.8;
        }
        foe.stagger();
    }
    if hit && gun.twist == Some(Twist::BashReload) {
        player.arsenal.secondary[player.arsenal.current] = 0.0;
    }
    rack.events.write(SimEvent::Melee { hit });
}

/// The point being looked at: the nearest enemy or surface.
fn aimed(rack: &Rack, arena: &Arena, aim: Aim, range: f32) -> Vec3 {
    let wall = arena
        .surface(aim.eye, aim.look, range)
        .map_or(range, |(d, _)| d);
    let ray = RayCast3d::new(aim.eye, aim.look, wall.max(0.001));
    let near = rack
        .enemies
        .iter()
        .filter_map(|(_, _, b)| ray.aabb_intersection_at(&body_aabb(b.pos, b.radius, b.height)))
        .fold(wall, f32::min);
    // Just short of what was met, so that blasts are not inside it.
    aim.eye + *aim.look * (near - 0.15).max(0.0)
}

/// Nudges a line onto an enemy it would only just miss.
fn bent(rack: &Rack, arena: &Arena, eye: Vec3, dir: Dir3, range: f32) -> Dir3 {
    rack.enemies
        .iter()
        .filter(|(_, e, b)| {
            !e.dead
                && b.center().distance(eye) < range
                && (b.center() - eye).normalize_or_zero().dot(*dir) > 0.985
                && arena.line_of_sight(eye, b.center())
        })
        .find_map(|(_, _, b)| Dir3::new(b.center() - eye).ok())
        .unwrap_or(dir)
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
