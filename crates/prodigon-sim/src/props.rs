//! The things standing about a room that can be broken, shoved or used against
//! whatever is in it. A barrel is one kind; each of the others does its own
//! thing when spent.

use bevy::prelude::*;

use crate::{
    Stats,
    arena::Arena,
    director::{Director, Spawn},
    enemy::{Body, Enemy, Species, Traits},
    events::SimEvent,
    hazards::{Blast, Blasts, Hazard, HazardKind},
    input::PlayerInput,
    physics::collides,
    player::Player,
    region::Region,
    tuning::{DT, barrel, player as pt},
    weapons::{Frame, Gun, Patch, PatchKind},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PropKind {
    #[default]
    Barrel,
    /// Stacked boxes that stop a few hits.
    Crates,
    /// Shot, it takes off and bursts where it lands.
    GasBottle,
    /// Scalds whatever is near once holed.
    SteamPipe,
    /// Bursts into cold that slows everything around.
    Coolant,
    /// Throws current about.
    FuseBox,
    /// A hanging pot of slag.
    Crucible,
    /// A loaded rack that comes down.
    Rack,
    /// Stamps the floor on a cycle.
    Crusher,
    /// Throws whoever steps on it into the air.
    JumpPlate,
    /// Wakes when struck and shoots at the enemy.
    Turret,
    /// Opened by hand for a weapon.
    Locker,
    /// A false panel hiding a weapon.
    Cache,
    /// Breeds skitters while a stitcher is about.
    Corpses,
    /// A bed of iron points. Whatever is knocked onto it does not get up.
    Spikes,
}

/// Numbers that set one kind of prop apart.
pub struct PropSpec {
    pub health: f32,
    pub radius: f32,
    pub height: f32,
    /// Keeps bodies out of itself.
    pub solid: bool,
}

impl PropKind {
    pub fn spec(self) -> PropSpec {
        let spec = |health, radius, height, solid| PropSpec {
            health,
            radius,
            height,
            solid,
        };
        match self {
            Self::Barrel => spec(barrel::HEALTH, barrel::RADIUS, barrel::HEIGHT, true),
            Self::Crates => spec(60.0, 0.65, 1.3, true),
            Self::GasBottle => spec(10.0, 0.25, 1.4, true),
            Self::SteamPipe => spec(20.0, 0.3, 2.2, true),
            Self::Coolant => spec(30.0, 0.6, 1.6, true),
            Self::FuseBox => spec(20.0, 0.35, 1.5, true),
            Self::Crucible => spec(25.0, 0.7, 3.4, false),
            Self::Rack => spec(25.0, 0.6, 3.0, false),
            Self::Crusher => spec(f32::INFINITY, 1.5, 0.1, false),
            Self::JumpPlate => spec(f32::INFINITY, 0.9, 0.1, false),
            Self::Turret => spec(f32::INFINITY, 0.45, 1.5, true),
            Self::Locker => spec(f32::INFINITY, 0.55, 2.0, true),
            Self::Cache => spec(40.0, 0.6, 1.8, true),
            Self::Corpses => spec(50.0, 0.8, 0.7, false),
            Self::Spikes => spec(f32::INFINITY, 1.1, 0.1, false),
        }
    }

    /// Set into the floor: shots and blades pass over it.
    pub fn is_flat(self) -> bool {
        matches!(self, Self::Crusher | Self::JumpPlate | Self::Spikes)
    }

    /// The kinds a region scatters about, repeated to weigh them.
    pub fn of(region: Region) -> &'static [Self] {
        use PropKind::*;
        match region {
            Region::Foundry => &[
                Barrel, Barrel, Barrel, Crates, Crucible, SteamPipe, GasBottle, Crusher, JumpPlate,
                Turret, Spikes, Spikes,
            ],
            Region::Pumpworks => &[
                FuseBox, FuseBox, SteamPipe, SteamPipe, Barrel, Crates, Coolant, JumpPlate, Turret,
            ],
            Region::ColdStore => &[
                Rack, Rack, Coolant, Coolant, Crates, Crates, GasBottle, FuseBox, Barrel, Spikes,
            ],
            Region::Cathedral => &[
                Corpses, Crusher, Crates, Crates, Spikes, Spikes, Turret, JumpPlate, Barrel,
            ],
            Region::AshFields => &[
                Barrel, Barrel, GasBottle, Crates, Crates, Corpses, Turret, JumpPlate, Spikes,
            ],
            Region::Hospital => &[
                Corpses, Corpses, GasBottle, GasBottle, Rack, FuseBox, Coolant, Crates, Barrel,
            ],
            Region::Undercroft => &[
                Corpses, Corpses, Crusher, Crusher, JumpPlate, Crates, Barrel, Turret, Spikes,
                Spikes,
            ],
        }
    }
}

/// One prop in the world.
#[derive(Component, Clone, Debug)]
pub struct Prop {
    pub kind: PropKind,
    pub pos: Vec3,
    /// Where it was first stood.
    pub home: Vec3,
    pub previous_pos: Vec3,
    pub velocity: Vec3,
    pub health: f32,
    /// Seconds until it goes off, once it is going to.
    pub fuse: Option<f32>,
    /// Seconds into whatever it does over and over.
    pub clock: f32,
    /// Seconds left working for the player.
    pub armed: f32,
    /// The direction of the last shove.
    pub struck_from: Vec3,
}

/// Seconds between stamps of a crusher.
pub const CRUSH_EVERY: f32 = 3.5;
const CRUSH_DAMAGE: f32 = 70.0;
/// How long a turret works once woken, and how often it shoots.
const TURRET_TIME: f32 = 12.0;
const TURRET_EVERY: f32 = 0.35;
const TURRET_REACH: f32 = 14.0;
/// Upward speed a jump plate gives.
const LEAP: f32 = 11.5;
/// Knockback speed that drives a body down onto spikes, and what that does.
const IMPALE_SPEED: f32 = 3.0;
const IMPALE_DAMAGE: f32 = 200.0;
/// What walking over them costs, and how often.
const PRICK_DAMAGE: f32 = 8.0;
const PRICK_EVERY: f32 = 0.6;
/// Distance from a locker at which it can be opened.
pub const REACH: f32 = 2.2;

impl Prop {
    pub fn new(kind: PropKind, pos: Vec3) -> Self {
        Self {
            kind,
            pos,
            home: pos,
            previous_pos: pos,
            velocity: Vec3::ZERO,
            health: kind.spec().health,
            fuse: None,
            clock: 0.0,
            armed: 0.0,
            struck_from: Vec3::X,
        }
    }

    /// A standing, intact barrel.
    pub fn barrel(pos: Vec3) -> Self {
        Self::new(PropKind::Barrel, pos)
    }

    /// Damages the prop and lights its fuse once it is spent.
    pub fn strike(&mut self, amount: f32) {
        if self.kind == PropKind::Turret {
            self.armed = TURRET_TIME;
            return;
        }
        self.health -= amount;
        if self.health <= 0.0 && self.fuse.is_none() {
            self.fuse = Some(barrel::FUSE);
        }
    }

    pub fn center(&self) -> Vec3 {
        self.pos + Vec3::Y * (self.kind.spec().height / 2.0)
    }

    /// Sends it rolling, if it is the sort that rolls.
    pub fn shove(&mut self, direction: Vec3) {
        let flat = Vec3::new(direction.x, 0.0, direction.z).normalize_or_zero();
        self.struck_from = flat;
        if matches!(self.kind, PropKind::Barrel | PropKind::GasBottle) {
            self.velocity = flat * barrel::SHOVE;
        }
    }

    /// How far through its cycle a crusher is, from resting to stamping.
    pub fn stamp(&self) -> f32 {
        (self.clock / CRUSH_EVERY).clamp(0.0, 1.0)
    }
}

/// The gun whose numbers a prop's lingering effect borrows.
fn prop_gun() -> Gun {
    Gun::plain(Frame::Mortar)
}

/// Black Iron in a smashed cache and in an opened locker.
const CACHE_IRON: u32 = 30;
const LOCKER_IRON: u32 = 15;

/// What happens when a prop is spent.
fn spend(
    commands: &mut Commands,
    prop: &Prop,
    blasts: &mut Blasts,
    enemies: &mut Query<(&mut Enemy, &mut Body)>,
) {
    let at = prop.center();
    let mut burst = |radius, damage| {
        blasts.0.push(Blast {
            at,
            radius,
            damage,
            hurts: None,
        });
    };
    let linger = |commands: &mut Commands, kind, radius, life, damage| {
        commands.spawn(Patch {
            pos: prop.pos,
            radius,
            life,
            damage,
            kind,
            gun: prop_gun(),
            tick: 0.0,
        });
    };
    match prop.kind {
        PropKind::Barrel => burst(barrel::BLAST, barrel::DAMAGE),
        PropKind::GasBottle => burst(3.0, 55.0),
        PropKind::Rack => burst(2.6, 60.0),
        PropKind::Crucible => {
            burst(2.0, 40.0);
            linger(commands, PatchKind::Slag, 3.0, 8.0, 9.0);
        }
        PropKind::FuseBox => linger(commands, PatchKind::Rod, 5.0, 6.0, 9.0),
        PropKind::SteamPipe => {
            linger(commands, PatchKind::Fuel, 3.0, 5.0, 8.0);
            commands.spawn(Hazard {
                pos: prop.pos,
                radius: 2.2,
                arming: 0.5,
                life: 4.5,
                dps: 8.0,
                kind: HazardKind::Steam,
                cause: "LIVE STEAM",
            });
        }
        PropKind::Coolant => {
            for (mut enemy, body) in enemies.iter_mut() {
                if body.pos.distance(prop.pos) < 6.0 {
                    enemy.slow = enemy.slow.max(5.0);
                }
            }
        }
        _ => {}
    }
}

/// Rolls shoved props, keeps bodies out of them and works each kind.
#[allow(clippy::too_many_arguments)]
pub fn run(
    mut commands: Commands,
    arena: Res<Arena>,
    input: Res<PlayerInput>,
    mut player: ResMut<Player>,
    mut blasts: ResMut<Blasts>,
    mut director: ResMut<Director>,
    mut stats: ResMut<Stats>,
    mut props: Query<(Entity, &mut Prop)>,
    mut enemies: Query<(&mut Enemy, &mut Body)>,
    mut events: MessageWriter<SimEvent>,
) {
    for (entity, mut prop) in &mut props {
        let kind = prop.kind;
        let spec = kind.spec();
        prop.previous_pos = prop.pos;
        let rolling = prop.velocity.length() > 3.0;
        let next = prop.pos + prop.velocity * DT;
        if prop.velocity != Vec3::ZERO {
            let (low, high) = (arena.min + spec.radius, arena.max - spec.radius);
            let outside = next.xz().cmplt(low).any() || next.xz().cmpgt(high).any();
            if outside || collides(&arena, next, spec.radius, spec.height) {
                prop.velocity = Vec3::ZERO;
                if rolling {
                    prop.fuse = Some(0.0);
                }
            } else {
                prop.pos = next;
                // It drops off a ledge rather than rolling on into the air,
                // once the whole of it is clear of the edge.
                let floor = arena.floor_at(next);
                if floor >= next.y
                    || !collides(&arena, next.with_y(floor), spec.radius, spec.height)
                {
                    prop.pos.y = floor;
                }
            }
            prop.velocity *= 1.0 - 0.9 * DT;
            if prop.velocity.length() < 0.4 {
                prop.velocity = Vec3::ZERO;
            }
        }
        // A holed gas bottle sets off on its own.
        if kind == PropKind::GasBottle && prop.health <= 0.0 && prop.velocity == Vec3::ZERO {
            let away = (prop.pos - player.pos) * Vec3::new(1.0, 0.0, 1.0);
            if prop.fuse == Some(barrel::FUSE) {
                prop.shove(away);
                prop.fuse = Some(0.9);
            }
        }

        let here = prop.pos;
        let apart = |at: Vec3| (at - here) * Vec3::new(1.0, 0.0, 1.0);
        for (enemy, mut body) in &mut enemies {
            let delta = apart(body.pos);
            let overlap = body.radius + spec.radius - delta.length();
            if !spec.solid || enemy.dead || overlap <= 0.0 || body.pos.y > prop.pos.y + spec.height
            {
                continue;
            }
            if rolling {
                prop.fuse = Some(0.0);
            } else {
                // Only where there is room: a wall wins over a prop.
                let aside = body.pos + delta.normalize_or(Vec3::X) * overlap;
                if !collides(&arena, aside, body.radius, body.height) {
                    body.pos = aside;
                }
            }
        }
        let delta = apart(player.pos);
        let overlap = pt::RADIUS + spec.radius - delta.length();
        let level = (player.pos.y - prop.pos.y).abs() < spec.height.max(0.6);
        if spec.solid && !rolling && overlap > 0.0 && level {
            let aside = player.pos + delta.normalize_or(Vec3::X) * overlap;
            if !collides(&arena, aside, pt::RADIUS, player.height) {
                player.pos = aside;
            }
        }

        match kind {
            PropKind::Crusher => {
                prop.clock += DT;
                if prop.clock >= CRUSH_EVERY {
                    prop.clock = 0.0;
                    for (mut enemy, body) in &mut enemies {
                        if apart(body.pos).length() < spec.radius {
                            // Bosses shrug off most of it.
                            let share = if enemy.species.is_boss() { 0.25 } else { 1.0 };
                            enemy.health -= CRUSH_DAMAGE * share;
                        }
                    }
                    if delta.length() < spec.radius && level {
                        events.write(SimEvent::Hurt { from: prop.pos });
                        player.hurt(CRUSH_DAMAGE * 0.5, "CRUSHER", &mut events);
                    }
                    events.write(SimEvent::PropWorked {
                        kind,
                        pos: prop.pos,
                    });
                }
            }
            PropKind::Spikes => {
                for (mut enemy, body) in &mut enemies {
                    let over = apart(body.pos).length() < spec.radius;
                    let low = (body.pos.y - here.y).abs() < 0.6;
                    if over && low && !enemy.dead && enemy.knock.length() > IMPALE_SPEED {
                        let share = if enemy.species.is_boss() { 0.1 } else { 1.0 };
                        enemy.health -= IMPALE_DAMAGE * share;
                        enemy.knock = Vec3::ZERO;
                        events.write(SimEvent::Slammed { pos: body.center() });
                    }
                }
                prop.clock = (prop.clock - DT).max(0.0);
                if delta.length() < spec.radius && level && player.grounded && prop.clock <= 0.0 {
                    prop.clock = PRICK_EVERY;
                    events.write(SimEvent::Hurt { from: here });
                    player.hurt(PRICK_DAMAGE, "SPIKES", &mut events);
                }
            }
            PropKind::JumpPlate => {
                if delta.length() < spec.radius && level && player.grounded {
                    player.velocity.y = LEAP;
                    player.grounded = false;
                    events.write(SimEvent::PropWorked {
                        kind,
                        pos: prop.pos,
                    });
                }
            }
            PropKind::Turret if prop.armed > 0.0 => {
                prop.armed -= DT;
                prop.clock -= DT;
                let from = prop.pos + Vec3::Y * 1.3;
                if prop.clock <= 0.0 {
                    let mark = enemies
                        .iter_mut()
                        .filter(|(e, b)| {
                            !e.dead
                                && b.center().distance(from) < TURRET_REACH
                                && arena.line_of_sight(from, b.center())
                        })
                        .min_by(|a, b| a.1.pos.distance(from).total_cmp(&b.1.pos.distance(from)));
                    if let Some((mut enemy, body)) = mark {
                        prop.clock = TURRET_EVERY;
                        // It softens them up; the player finishes them.
                        enemy.health = (enemy.health - 7.0).max(1.0);
                        events.write(SimEvent::Arc {
                            from,
                            to: body.center(),
                        });
                    }
                }
            }
            PropKind::Locker if prop.health > 0.0 || prop.fuse.is_none() => {
                if input.pressed(|b| b.interact) && delta.length() < REACH && prop.clock == 0.0 {
                    prop.clock = 1.0;
                    stats.iron += LOCKER_IRON;
                    events.write(SimEvent::IronFound {
                        amount: LOCKER_IRON,
                    });
                    events.write(SimEvent::PropWorked {
                        kind,
                        pos: prop.pos,
                    });
                }
            }
            PropKind::Corpses => {
                prop.clock += DT;
                if prop.clock > 6.0 {
                    let tender = enemies
                        .iter()
                        .find(|(e, b)| {
                            !e.dead
                                && e.species == Species::Stitcher
                                && b.pos.distance(prop.pos) < 14.0
                        })
                        .map(|(e, _)| e.gate);
                    if let Some(gate) = tender {
                        prop.clock = 0.0;
                        director.release(
                            gate,
                            [Spawn {
                                species: Species::Skitter,
                                gate,
                                pos: Some(prop.pos),
                                traits: Traits::default(),
                            }],
                        );
                        events.write(SimEvent::Raised {
                            pos: prop.pos,
                            corpse: false,
                        });
                    }
                }
            }
            _ => {}
        }

        if let Some(fuse) = prop.fuse {
            if fuse <= 0.0 {
                commands.entity(entity).despawn();
                spend(&mut commands, &prop, &mut blasts, &mut enemies);
                if kind == PropKind::Cache {
                    stats.iron += CACHE_IRON;
                    events.write(SimEvent::IronFound { amount: CACHE_IRON });
                }
                events.write(SimEvent::PropWorked {
                    kind,
                    pos: prop.pos,
                });
            } else {
                prop.fuse = Some(fuse - DT);
            }
        }
    }
}
