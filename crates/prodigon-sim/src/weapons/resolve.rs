//! Every blow the player's weapons land goes through here, where cores and
//! twists change what it does.

use crate::{
    enemy::Role,
    gear::{Curse, Power, Relic, Strike},
};
use bevy::prelude::*;

use super::gun::{Core, Gun, Twist};
use super::items::Sight;
use crate::{
    SimRng, Stats,
    arena::Arena,
    enemy::limbs,
    enemy::{self, AiState, Body, Enemy, Hit, Spoils, Strain, Trait},
    events::SimEvent,
    player::Player,
    tuning::DT,
};

/// One blow waiting to be dealt.
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub entity: Entity,
    pub hit: Hit,
    pub gun: Gun,
    /// Struck by the trigger itself. Spill-over, burns and splashes are not,
    /// so that nothing feeds on its own effects.
    pub direct: bool,
    /// Stuns this long, whatever the core.
    pub stun: f32,
    /// The head and lens bonus is already in the amount.
    pub sighted: bool,
}

#[derive(Resource, Default)]
pub struct Blows(pub Vec<Blow>);

impl Blows {
    /// Adds a direct blow, merging with one already on the way to the same
    /// enemy so that a spread lands as a whole.
    pub fn add(&mut self, entity: Entity, hit: Hit, gun: Gun) {
        self.merge(entity, hit, gun, false);
    }

    /// Adds one pellet or projectile, judging where it struck before it is
    /// merged, so that each gets its own head bonus.
    pub fn add_aimed(
        &mut self,
        entity: Entity,
        mut hit: Hit,
        gun: Gun,
        enemy: &Enemy,
        body: &Body,
    ) {
        hit.amount *= sighted(&gun, enemy, body, hit.at);
        self.merge(entity, hit, gun, true);
    }

    fn merge(&mut self, entity: Entity, hit: Hit, gun: Gun, sighted: bool) {
        match self
            .0
            .iter_mut()
            .find(|b| b.entity == entity && b.direct && b.gun == gun && b.sighted == sighted)
        {
            Some(blow) => {
                blow.hit.amount += hit.amount;
                blow.hit.force += hit.force;
            }
            None => self.0.push(Blow {
                entity,
                hit,
                gun,
                direct: true,
                stun: 0.0,
                sighted,
            }),
        }
    }

    pub fn spill(&mut self, entity: Entity, hit: Hit, gun: Gun) {
        self.0.push(Blow {
            entity,
            hit,
            gun,
            direct: false,
            stun: 0.0,
            sighted: false,
        });
    }
}

/// A patch of burning slag, spilled fuel or a planted arc rod.
#[derive(Component, Clone, Copy, Debug)]
pub struct Patch {
    pub pos: Vec3,
    pub radius: f32,
    pub life: f32,
    pub damage: f32,
    pub kind: PatchKind,
    pub gun: Gun,
    /// Seconds to the next bite.
    pub tick: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatchKind {
    Slag,
    /// Waiting for a flame.
    Fuel,
    Rod,
    /// Stops enemy shots.
    Ward,
}

/// Seconds between the bites of a flame.
const BURN_EVERY: f32 = 0.5;

type Foes<'w, 's> = Query<'w, 's, (Entity, &'static mut Enemy, &'static Body)>;

/// Burns, patches and rods queue their damage.
pub fn linger(
    mut commands: Commands,
    mut patches: Query<(Entity, &mut Patch)>,
    mut enemies: Foes,
    arena: Res<Arena>,
    mut blows: ResMut<Blows>,
    mut events: MessageWriter<SimEvent>,
) {
    for (entity, mut enemy, body) in &mut enemies {
        enemy.slow = (enemy.slow - DT).max(0.0);
        enemy.marked = (enemy.marked - DT).max(0.0);
        enemy.weak = (enemy.weak - DT).max(0.0);
        if enemy.burn <= 0.0 {
            enemy.burn_tick = 0.0;
            continue;
        }
        enemy.burn -= DT;
        enemy.burn_tick += DT;
        // Twice a second while alight, however often the flame is renewed.
        if enemy.burn_tick >= BURN_EVERY - DT * 0.5 {
            enemy.burn_tick -= BURN_EVERY;
            let hit = Hit {
                amount: enemy.burn_damage,
                at: body.center(),
                dir: Vec3::Y,
                force: 0.0,
                explosive: false,
            };
            blows.spill(entity, hit, Gun::default());
        }
    }
    for (entity, mut patch) in &mut patches {
        patch.life -= DT;
        if patch.life <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        patch.tick -= DT;
        if patch.tick > 0.0 {
            continue;
        }
        match patch.kind {
            PatchKind::Fuel | PatchKind::Ward => {}
            PatchKind::Slag => {
                patch.tick = 0.25;
                for (foe, _, body) in &enemies {
                    if body.pos.xz().distance(patch.pos.xz()) < patch.radius + body.radius
                        && (body.pos.y - patch.pos.y).abs() < 1.2
                    {
                        let hit = Hit {
                            amount: patch.damage * 0.25,
                            at: body.center(),
                            dir: Vec3::Y,
                            force: 0.0,
                            explosive: false,
                        };
                        blows.spill(foe, hit, patch.gun);
                    }
                }
            }
            PatchKind::Rod => {
                patch.tick = 0.4;
                let from = patch.pos + Vec3::Y * 1.4;
                let nearest = enemies
                    .iter()
                    .filter(|(_, e, b)| {
                        !e.dead
                            && b.center().distance(from) < patch.radius
                            && arena.line_of_sight(from, b.center())
                    })
                    .min_by(|a, b| {
                        let d = |body: &Body| body.center().distance_squared(from);
                        d(a.2).total_cmp(&d(b.2))
                    });
                if let Some((foe, _, body)) = nearest {
                    events.write(SimEvent::Arc {
                        from,
                        to: body.center(),
                    });
                    let hit = Hit {
                        amount: patch.damage,
                        at: body.center(),
                        dir: (body.center() - from).normalize_or_zero(),
                        force: 1.0,
                        explosive: false,
                    };
                    blows.spill(foe, hit, patch.gun);
                }
            }
        }
    }
}

/// Deals every queued blow.
pub fn resolve(
    mut commands: Commands,
    mut blows: ResMut<Blows>,
    mut enemies: Foes,
    mut player: ResMut<Player>,
    mut stats: ResMut<Stats>,
    mut rng: ResMut<SimRng>,
    mut events: MessageWriter<SimEvent>,
) {
    let player = &mut *player;
    // Read once, so that everything landing together shares it.
    let patience = player.arsenal.patience;
    let mut index = 0;
    // Effects add to the queue while it is worked through.
    while index < blows.0.len() {
        let mut blow = blows.0[index];
        index += 1;
        let Ok((_, enemy, body)) = enemies.get(blow.entity) else {
            continue;
        };
        if enemy.dead {
            continue;
        }
        let (at, center) = (body.pos, body.center());
        let gun = blow.gun;
        if blow.direct {
            blow.hit.amount *= boost(&gun, enemy, center, player, patience, &enemies);
            if !blow.sighted {
                blow.hit.amount *= sighted(&gun, enemy, body, blow.hit.at);
            }
            let strike = Strike {
                target: enemy.health / enemy.max_health,
                big: enemy.species.is_boss() || enemy.role == Role::Anchor,
                own: player.vitals.health / 100.0,
                airborne: !player.grounded,
                speed: player.velocity.xz().length(),
                range: player.pos.distance(at),
                hits: player.arsenal.hits,
            };
            for power in gun.powers() {
                blow.hit.amount *= power.edge(strike);
            }
            blow.hit.amount *= player.potency(&gun);
            // Something frozen breaks under a heavy blow.
            if enemy.slow > 0.0 && blow.hit.amount >= 50.0 {
                blow.hit.amount *= 1.75;
                events.write(SimEvent::Reaction {
                    pos: blow.hit.at,
                    name: "SHATTER",
                });
            }
            if gun.twist == Some(Twist::Patience) {
                player.arsenal.patience = 0;
            }
        }
        // A shock jumps through the wet, and a blast throws ice about.
        let wet =
            blow.direct && gun.core == Some(Core::Shock) && enemy.strain == Some(Strain::Drowned);
        let icy = blow.hit.explosive && enemy.slow > 0.0;
        if wet || icy {
            let (reach, amount) = if wet {
                (6.0, blow.hit.amount * 0.5)
            } else {
                (3.5, 25.0)
            };
            let near: Vec<(Entity, Vec3)> = enemies
                .iter()
                .filter(|(e, foe, b)| {
                    *e != blow.entity && !foe.dead && b.center().distance(center) < reach
                })
                .map(|(e, _, b)| (e, b.center()))
                .take(3)
                .collect();
            for (other, point) in near {
                if wet {
                    events.write(SimEvent::Arc {
                        from: center,
                        to: point,
                    });
                }
                let hit = Hit {
                    amount,
                    at: point,
                    dir: (point - center).normalize_or_zero(),
                    explosive: false,
                    ..blow.hit
                };
                // Plain and indirect, so that it goes no further.
                blows.spill(other, hit, Gun::default());
                if let Some(last) = blows.0.last_mut() {
                    last.direct = false;
                }
            }
            if icy && let Ok((_, mut enemy, _)) = enemies.get_mut(blow.entity) {
                enemy.slow = 0.0;
            }
        }
        let gravedigger = gun.twist == Some(Twist::Gravedigger);
        let spiked: Vec<(Entity, Vec3)> = if blow.direct && gun.twist == Some(Twist::Shared) {
            enemies
                .iter()
                .filter(|(e, foe, _)| *e != blow.entity && foe.spikes > 0 && !foe.dead)
                .map(|(e, _, b)| (e, b.center()))
                .collect()
        } else {
            Vec::new()
        };
        for (entity, point) in spiked {
            let hit = Hit {
                amount: blow.hit.amount * 0.5,
                at: point,
                ..blow.hit
            };
            blows.spill(entity, hit, gun);
        }

        let Ok((entity, mut enemy, body)) = enemies.get_mut(blow.entity) else {
            continue;
        };
        if gun.twist == Some(Twist::Wardbreaker) {
            enemy.traits = enemy.traits.without(Trait::Warded).without(Trait::Plated);
            // Counts as a blast, which no shield or plate stops.
            blow.hit.explosive = true;
            enemy.shielded = 0.0;
        }
        if gravedigger && blow.hit.amount >= enemy.health {
            blow.hit.amount += enemy.species.spec().gib_at;
            // Not even a skullcap stands it up.
            enemy.risen = true;
        }
        if blow.direct {
            enemy.spikes += u32::from(gun.frame == super::gun::Frame::Spiker);
            match gun.frame {
                super::gun::Frame::Punch => enemy.holes += 1,
                super::gun::Frame::Flare => enemy.marked = 6.0,
                super::gun::Frame::Bellows => {
                    enemy.slow = 2.5;
                    // Frozen solid once it has breathed enough cold.
                    enemy.chill += 1;
                    if enemy.chill >= 12 && !enemy.species.is_boss() {
                        enemy.chill = 0;
                        enemy.flinch = enemy.flinch.max(2.0);
                    }
                }
                _ => {}
            }
            afflict(&gun, &mut enemy, blow.hit.amount, &mut rng);
        }
        if blow.stun > 0.0 && !enemy.species.is_boss() {
            enemy.flinch = enemy.flinch.max(blow.stun);
        }
        let charge = player.arsenal.crucible;
        enemy::damage(
            &mut commands,
            entity,
            &mut enemy,
            body,
            blow.hit,
            Spoils {
                player,
                stats: &mut stats,
                events: &mut events,
            },
        );
        // The Crucible's own kills do not fill it again.
        if gun.frame == super::gun::Frame::Crucible {
            player.arsenal.crucible = charge;
        }
        let killed = enemy.dead;
        let overkill = -enemy.health;
        if blow.direct {
            let mut near = None;
            for power in gun.powers() {
                match power {
                    Power::Leeching => {
                        player.vitals.heal(1.5);
                    }
                    Power::Kindling => {
                        enemy.burn = 2.5;
                        enemy.burn_damage = enemy.burn_damage.max(4.0);
                    }
                    Power::Frostbite => enemy.slow = enemy.slow.max(2.0),
                    Power::Concussive if !enemy.species.is_boss() => {
                        enemy.flinch = enemy.flinch.max(0.35);
                    }
                    Power::Shoving => {
                        let mass = enemy.species.spec().mass;
                        enemy.knock += blow.hit.dir.with_y(0.0) * 9.0 / mass;
                    }
                    Power::Branding => enemy.weak = enemy.weak.max(3.0),
                    Power::Arcing => near = Some((6.0, blow.hit.amount * 0.4, 1)),
                    Power::Bursting if killed => near = Some((3.5, 35.0, 6)),
                    Power::Plating if killed => {
                        let most = player.vitals.capacity;
                        player.vitals.plating = (player.vitals.plating + 8.0).min(most);
                    }
                    Power::Quickening if killed => player.arsenal.haste = 3.0,
                    Power::Thrifty if killed => player.arsenal.grenade = 0.0,
                    Power::Bounty if killed => stats.iron += 2,
                    Power::Echoing => player.arsenal.hits += 1,
                    _ => {}
                }
            }
            if gun.curse == Some(Curse::Thirsty) {
                player.vitals.plating = (player.vitals.plating - 1.0).max(0.0);
            }
            if player.holds(Relic::Vigor) {
                player.vitals.heal(2.0);
            }
            if player.holds(Relic::Twin) {
                blows.spill(entity, blow.hit, Gun::default());
                if let Some(last) = blows.0.last_mut() {
                    last.direct = false;
                }
            }
            if let Some((reach, amount, most)) = near {
                let others: Vec<(Entity, Vec3)> = enemies
                    .iter()
                    .filter(|(e, foe, b)| {
                        *e != entity && !foe.dead && b.center().distance(center) < reach
                    })
                    .map(|(e, _, b)| (e, b.center()))
                    .take(most)
                    .collect();
                for (other, point) in others {
                    events.write(SimEvent::Arc {
                        from: center,
                        to: point,
                    });
                    let hit = Hit {
                        amount,
                        at: point,
                        dir: (point - center).normalize_or_zero(),
                        explosive: false,
                        ..blow.hit
                    };
                    blows.spill(other, hit, Gun::default());
                    if let Some(last) = blows.0.last_mut() {
                        last.direct = false;
                    }
                }
            }
        }
        if killed && blow.direct && gun.frame == super::gun::Frame::Hopper {
            player.arsenal.chunks = (player.arsenal.chunks + 3).min(12);
        }
        let fork = blow.direct && gun.frame == super::gun::Frame::Prism;
        let (struck_at, struck_hit) = (entity, blow.hit);
        if blow.direct {
            player.arsenal.marked = Some(entity);
            splash(&gun, blow, entity, center, &enemies, &mut blows);
            if gun.twist == Some(Twist::Echo) {
                player.arsenal.hits += 1;
                if player.arsenal.hits.is_multiple_of(4) {
                    blows.spill(entity, blow.hit, gun);
                }
            }
        }
        if fork {
            let marked: Vec<(Entity, Vec3)> = enemies
                .iter()
                .filter(|(e, foe, _)| *e != struck_at && foe.marked > 0.0 && !foe.dead)
                .map(|(e, _, b)| (e, b.center()))
                .take(3)
                .collect();
            for (other, point) in marked {
                events.write(SimEvent::Arc {
                    from: center,
                    to: point,
                });
                let hit = Hit {
                    at: point,
                    ..struck_hit
                };
                blows.spill(other, hit, gun);
            }
        }
        if killed {
            on_kill(
                &gun,
                player,
                overkill,
                at,
                &enemies,
                &mut blows,
                &mut commands,
                &mut events,
            );
        }
    }
    blows.0.clear();
}

/// The damage multiplier a lens gives this blow.
fn sighted(gun: &Gun, enemy: &Enemy, body: &Body, at: Vec3) -> f32 {
    let head = limbs::struck(enemy.species, body, at) == Some(limbs::Part::Head);
    let precise = if head && gun.frame.is_precise() {
        2.0
    } else {
        1.0
    };
    precise
        * match gun.sight {
            Some(Sight::Lens) if head => 1.35,
            Some(Sight::Heat) if enemy.burn > 0.0 => 1.25,
            _ => 1.0,
        }
}

/// The damage multiplier a twist gives this blow.
fn boost(
    gun: &Gun,
    enemy: &Enemy,
    center: Vec3,
    player: &Player,
    patience: u32,
    all: &Foes,
) -> f32 {
    let Some(twist) = gun.twist else { return 1.0 };
    let pick = |yes: bool, scale: f32| if yes { scale } else { 1.0 };
    match twist {
        Twist::Executioner => pick(enemy.state == AiState::Recovery, 2.0),
        Twist::Opener => pick(enemy.health >= enemy.max_health, 1.6),
        Twist::LastStand => pick(player.vitals.health < 35.0, 1.6),
        Twist::Airborne => pick(!player.grounded, 2.0),
        Twist::Momentum => 1.0 + (player.velocity.xz().length() / 14.0).min(1.0) * 0.6,
        Twist::Longshot => 1.0 + ((center.distance(player.eye()) - 8.0) / 24.0).clamp(0.0, 1.0),
        Twist::Marker => pick(
            player
                .arsenal
                .marked
                .is_some_and(|m| all.get(m).is_ok_and(|(_, _, b)| b.center() == center)),
            1.35,
        ),
        Twist::Crowd => {
            let near = all
                .iter()
                .filter(|(_, e, b)| !e.dead && b.center().distance(center) < 7.0)
                .count();
            1.0 + 0.1 * near.saturating_sub(1).min(6) as f32
        }
        // Only the pulls that missed count, not the one that landed.
        Twist::Patience => 1.0 + 0.5 * patience.saturating_sub(1) as f32,
        _ => 1.0,
    }
}

/// Leaves the core's mark on a survivor.
fn afflict(gun: &Gun, enemy: &mut Enemy, amount: f32, rng: &mut SimRng) {
    let flame = gun.frame == super::gun::Frame::Furnace;
    if flame || gun.core == Some(Core::Burning) {
        enemy.burn = 3.0;
        enemy.burn_damage = if flame { 6.0 } else { amount * 0.12 + 2.0 };
    }
    // Bile and tar go up when fire reaches them.
    if enemy.burn > 0.0 && enemy.weak > 0.0 {
        enemy.burn_damage *= 3.0;
        enemy.weak = 0.0;
    }
    match gun.core {
        Some(Core::Shock) if !enemy.species.is_boss() && rng.0.f32() < 0.2 => {
            enemy.flinch = enemy.flinch.max(0.5);
        }
        Some(Core::Bile) => enemy.weak = 4.0,
        Some(Core::Cold) => enemy.slow = 2.5,
        _ => {}
    }
}

/// Core effects that reach past the enemy that was hit.
fn splash(gun: &Gun, blow: Blow, entity: Entity, center: Vec3, all: &Foes, blows: &mut Blows) {
    let (reach, share) = match gun.core {
        Some(Core::Blast) => (2.8, 0.35),
        Some(Core::Magnetic) => (5.0, 0.0),
        _ => return,
    };
    for (other, foe, body) in all {
        let to = center - body.center();
        if other == entity || foe.dead || to.length() > reach {
            continue;
        }
        let hit = Hit {
            amount: blow.hit.amount * share,
            at: body.center(),
            // Magnetic cores drag neighbours in; blasts push them away.
            dir: if share > 0.0 { -to } else { to }.normalize_or_zero(),
            force: if share > 0.0 { 6.0 } else { 9.0 },
            explosive: share > 0.0,
        };
        blows.spill(other, hit, *gun);
    }
}

fn on_kill(
    gun: &Gun,
    player: &mut Player,
    overkill: f32,
    at: Vec3,
    all: &Foes,
    blows: &mut Blows,
    commands: &mut Commands,
    events: &mut MessageWriter<SimEvent>,
) {
    let slot = player.arsenal.current;
    let mends = gun.curse != Some(Curse::Glutton);
    if mends && gun.core == Some(Core::Blood) {
        let amount = player.vitals.heal(5.0);
        events.write(SimEvent::Healed {
            amount,
            burst: false,
        });
    }
    if gun.action == Some(super::gun::Action::KillFed) {
        player.arsenal.cooldowns[slot] = 0.0;
    }
    match gun.twist {
        Some(Twist::Vampire) if mends => {
            let amount = player.vitals.heal((overkill * 0.3).min(12.0));
            events.write(SimEvent::Healed {
                amount,
                burst: false,
            });
        }
        Some(Twist::Greed) => player.arsenal.secondary[slot] *= 0.4,
        Some(Twist::Magpie) => player.arsenal.haste = 2.5,
        Some(Twist::SlagWake) => {
            commands.spawn(Patch {
                pos: at,
                radius: 1.8,
                life: 4.0,
                damage: 30.0 * player.potency(gun),
                kind: PatchKind::Slag,
                gun: *gun,
                tick: 0.0,
            });
        }
        Some(Twist::Splinter | Twist::Thunder) => {
            let splinter = gun.twist == Some(Twist::Splinter);
            for (other, foe, body) in all {
                if foe.dead || body.pos.distance(at) > 4.5 {
                    continue;
                }
                let hit = Hit {
                    amount: if splinter { 25.0 } else { 1.0 },
                    at: body.center(),
                    dir: (body.pos - at).normalize_or_zero(),
                    force: 4.0,
                    explosive: false,
                };
                blows.0.push(Blow {
                    entity: other,
                    hit,
                    gun: *gun,
                    direct: false,
                    stun: if splinter { 0.0 } else { 0.8 },
                    sighted: false,
                });
                if !splinter {
                    events.write(SimEvent::Arc {
                        from: at + Vec3::Y,
                        to: body.center(),
                    });
                }
            }
        }
        _ => {}
    }
}
