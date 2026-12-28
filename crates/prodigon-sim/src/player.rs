//! First-person movement and survivability.

use crate::gear::{Curse, MODULE_SLOTS, Module, Relic};
use crate::weapons::Gun;
use bevy::prelude::*;

use crate::world::Rules;
use crate::{
    arena::Arena,
    events::SimEvent,
    input::PlayerInput,
    physics::{collides, move_body},
    tuning::water,
    tuning::{DT, player::*},
    vitals::{Regen, Vitals},
    weapons::Arsenal,
};

/// Everything the simulation knows about the Vanguard.
#[derive(Resource, Clone, Debug)]
pub struct Player {
    /// Feet position.
    pub pos: Vec3,
    /// Position on the previous tick, for render interpolation.
    pub previous_pos: Vec3,
    pub velocity: Vec3,
    pub yaw: f32,
    /// Share of normal gravity.
    pub gravity: f32,
    pub pitch: f32,
    pub height: f32,
    pub grounded: bool,
    /// Where the suit will pull the player back to, while it still can.
    pub recall: Option<Vec3>,
    /// Seconds left of the burst of speed a kill gives.
    pub rush: f32,
    /// Seconds of slide left.
    pub slide: f32,
    pub vitals: Vitals,
    pub arsenal: Arsenal,
    /// What landed the final blow.
    pub death: Option<&'static str>,
    /// How much harder blows land in the current sector.
    pub threat: f32,
    /// What the war and the region bend about this mission.
    pub rules: Rules,
    /// The suit modules worn, and the relic held with the time it has left.
    pub modules: [Option<Module>; MODULE_SLOTS],
    pub relic: Option<(Relic, f32)>,
    /// Seconds before another dash, and left of the one under way.
    pub dash: f32,
    pub burst: f32,
    /// The second jump is spent.
    pub leapt: bool,
    /// Where the grapple holds, and for how much longer.
    pub hook: Option<(Vec3, f32)>,
}

impl Player {
    pub fn new(pos: Vec3) -> Self {
        Self {
            pos,
            previous_pos: pos,
            velocity: Vec3::ZERO,
            yaw: 0.0,
            gravity: 1.0,
            pitch: 0.0,
            height: HEIGHT,
            grounded: true,
            recall: None,
            rush: 0.0,
            slide: 0.0,
            vitals: Vitals::default(),
            arsenal: Arsenal::default(),
            death: None,
            threat: 1.0,
            rules: Rules::default(),
            modules: [None; MODULE_SLOTS],
            relic: None,
            dash: 0.0,
            burst: 0.0,
            leapt: false,
            hook: None,
        }
    }

    pub fn wears(&self, module: Module) -> bool {
        self.modules.contains(&Some(module))
    }

    pub fn holds(&self, relic: Relic) -> bool {
        self.relic.is_some_and(|(held, _)| held == relic)
    }

    /// The curse on the gun in hand.
    pub fn curse(&self) -> Option<Curse> {
        self.arsenal.guns[self.arsenal.current].and_then(|g| g.curse)
    }

    /// What the war, the gun's curse and a held relic do to damage from a
    /// gun the player fires.
    pub fn potency(&self, gun: &Gun) -> f32 {
        let wrath = if self.holds(Relic::Wrath) { 3.0 } else { 1.0 };
        Rules::factor(self.rules.might) * gun.curse.map_or(1.0, Curse::might) * wrath
    }

    /// Where the player sees and shoots from.
    pub fn eye(&self) -> Vec3 {
        self.pos + Vec3::Y * (self.height - EYE_DROP)
    }

    /// The middle of the body, which enemies aim at.
    pub fn center(&self) -> Vec3 {
        self.pos + Vec3::Y * (self.height * 0.5)
    }

    /// The direction the player is facing.
    pub fn look(&self) -> Dir3 {
        Dir3::new_unchecked(
            Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0) * Vec3::NEG_Z,
        )
    }

    /// Whether the run is still going.
    pub fn alive(&self) -> bool {
        self.death.is_none()
    }

    /// Routes damage through plating and records the outcome.
    pub fn hurt(&mut self, amount: f32, cause: &'static str, events: &mut MessageWriter<SimEvent>) {
        if !self.alive() {
            return;
        }
        if self.holds(Relic::Aegis) {
            return;
        }
        let cursed = if self.curse() == Some(Curse::Brittle) {
            1.35
        } else {
            1.0
        };
        let harm = Rules::factor(self.rules.harm) * cursed;
        let hit = self.vitals.damage(amount * self.threat * harm);
        if hit.bled > 0.0 {
            events.write(SimEvent::HealthHit);
        } else if hit.absorbed > 0.0 {
            events.write(SimEvent::PlatingHit);
        }
        if self.vitals.is_dead() {
            // The suit can do this once.
            if let Some(spot) = self.recall.take() {
                self.pos = spot;
                self.previous_pos = spot;
                self.velocity = Vec3::ZERO;
                // Nothing under way drags the player back off the spot.
                self.hook = None;
                self.slide = 0.0;
                self.burst = 0.0;
                self.leapt = false;
                self.vitals.health = 100.0;
                events.write(SimEvent::Recalled);
                return;
            }
            self.death = Some(cause);
            events.write(SimEvent::PlayerDied);
        }
    }
}

/// Turns input into walking, sprinting, sliding, crouching and jumping.
pub fn movement(
    input: Res<PlayerInput>,
    arena: Res<Arena>,
    mut player: ResMut<Player>,
    mut events: MessageWriter<SimEvent>,
) {
    let player = &mut *player;
    player.previous_pos = player.pos;
    player.yaw = input.yaw;
    player.pitch = input.pitch.clamp(-PITCH_LIMIT, PITCH_LIMIT);

    let rotation = Quat::from_rotation_y(player.yaw);
    let wish = input.movement.clamp_length_max(1.0);
    let wish = rotation * Vec3::new(wish.x, 0.0, -wish.y);

    let sprinting = input.held.sprint && wish != Vec3::ZERO;
    if input.pressed(|b| b.crouch) && sprinting && player.grounded {
        player.slide = SLIDE_TIME;
        let dir = wish.normalize_or_zero();
        player.velocity.x = dir.x * SLIDE;
        player.velocity.z = dir.z * SLIDE;
        events.write(SimEvent::Slid);
    }
    if !input.held.crouch {
        player.slide = 0.0;
    }
    player.slide = (player.slide - DT).max(0.0);

    let low = input.held.crouch;
    if low {
        player.height = CROUCH_HEIGHT;
    } else if !collides(&arena, player.pos, RADIUS, HEIGHT) {
        player.height = HEIGHT;
    }

    let speed = if player.height < HEIGHT {
        CROUCH
    } else if sprinting {
        SPRINT
    } else {
        WALK
    };
    let depth = arena.water_depth(player.pos);
    let speed = if depth > water::SWIM {
        speed * water::SWIM_PACE
    } else if depth > water::WADE {
        speed * water::WADE_PACE
    } else {
        speed
    };
    player.rush = (player.rush - DT).max(0.0);
    let speed = if player.rush > 0.0 {
        speed * RUSH_PACE
    } else {
        speed
    };
    let speed = if player.holds(Relic::Haste) {
        player.arsenal.haste = player.arsenal.haste.max(0.1);
        speed * 1.4
    } else {
        speed
    };
    player.dash = (player.dash - DT).max(0.0);
    player.burst = (player.burst - DT).max(0.0);
    if input.pressed(|b| b.dash) && player.dash <= 0.0 {
        let ahead = rotation * Vec3::NEG_Z;
        let dir = if wish == Vec3::ZERO {
            ahead
        } else {
            wish.normalize_or_zero()
        };
        player.velocity.x = dir.x * DASH;
        player.velocity.z = dir.z * DASH;
        player.burst = DASH_TIME;
        player.dash = if player.wears(Module::Thrusters) {
            0.7
        } else {
            1.6
        };
        events.write(SimEvent::Slid);
    }
    let mut horizontal = player.velocity.xz();
    if player.burst > 0.0 {
        // A dash carries straight.
    } else if player.slide > 0.0 {
        horizontal *= 1.0 - 0.9 * DT;
    } else {
        let accel = if player.grounded {
            GROUND_ACCEL
        } else {
            AIR_ACCEL
        };
        horizontal = horizontal.move_towards(wish.xz() * speed, accel * DT);
    }
    player.velocity.x = horizontal.x;
    player.velocity.z = horizontal.y;

    if depth > water::SWIM {
        // Holding jump strokes upward; near the top a fresh press kicks out.
    } else if input.pressed(|b| b.jump) && player.grounded {
        player.velocity.y = JUMP_SPEED;
        player.slide = 0.0;
        events.write(SimEvent::Jumped);
    } else if input.pressed(|b| b.jump) && player.wears(Module::Rebound) && !player.leapt {
        player.velocity.y = JUMP_SPEED;
        player.leapt = true;
        events.write(SimEvent::Jumped);
    }
    player.leapt &= !player.grounded;
    let weight = player.gravity * Rules::factor(player.rules.gravity);
    if depth > water::SWIM {
        let top = depth < water::SWIM + 0.35;
        player.velocity.y = if input.pressed(|b| b.jump) && top {
            water::LEAP
        } else if input.held.jump && !top {
            water::STROKE
        } else if input.held.jump {
            player.velocity.y.max(0.0)
        } else {
            player.velocity.y.clamp(-water::SINK, water::LEAP) - 3.0 * DT
        };
    } else {
        player.velocity.y -= GRAVITY * weight * DT;
    }
    grapple(player, &arena, &input, &mut events);

    let falling = -player.velocity.y;
    let was_grounded = player.grounded;
    let moved = move_body(
        &arena,
        &mut player.pos,
        &mut player.velocity,
        RADIUS,
        player.height,
        DT,
    );
    player.grounded = moved.grounded;
    if depth == 0.0 && falling > 2.0 && arena.water_depth(player.pos) > 0.0 {
        let pos = player.pos;
        events.write(SimEvent::Splash { pos });
    }
    let pad = |p: &Vec3| p.xz().distance(player.pos.xz()) < 1.0 && (p.y - player.pos.y).abs() < 0.3;
    if moved.grounded && arena.pads.iter().any(pad) {
        player.velocity.y = PAD_SPEED;
        player.grounded = false;
        let pos = player.pos;
        events.write(SimEvent::PadThrew { pos });
    }
    if moved.grounded && !was_grounded && falling > 6.0 && depth == 0.0 {
        events.write(SimEvent::Landed { speed: falling });
    }
}

/// Refills plating and announces when it starts and completes.
pub fn regenerate(mut player: ResMut<Player>, mut events: MessageWriter<SimEvent>) {
    match player.vitals.tick(DT) {
        Some(Regen::Started) => {
            events.write(SimEvent::PlatingRegenStarted);
        }
        Some(Regen::Completed) => {
            events.write(SimEvent::PlatingRegenComplete);
        }
        None => {}
    }
}

/// How far the grapple reaches and how fast it hauls.
const HOOK_REACH: f32 = 28.0;
const HOOK_SPEED: f32 = 17.0;

/// Throws the grapple at whatever the player aims at and hauls them to it.
fn grapple(
    player: &mut Player,
    arena: &Arena,
    input: &PlayerInput,
    events: &mut MessageWriter<SimEvent>,
) {
    if input.pressed(|b| b.hook) && player.wears(Module::Grapple) {
        let eye = player.eye();
        let look = Quat::from_euler(EulerRot::YXZ, player.yaw, player.pitch, 0.0) * Vec3::NEG_Z;
        let steps = (HOOK_REACH / 0.4) as u32;
        player.hook = (2..steps)
            .map(|i| eye + look * i as f32 * 0.4)
            .find(|&at| collides(arena, at, 0.1, 0.1))
            .map(|at| (at, 1.4));
        if player.hook.is_some() {
            events.write(SimEvent::Jumped);
        }
    }
    let Some((anchor, left)) = player.hook else {
        return;
    };
    let pull = anchor - player.eye();
    if left <= DT || pull.length() < 2.0 || input.pressed(|b| b.jump) {
        player.hook = None;
        return;
    }
    player.hook = Some((anchor, left - DT));
    player.velocity = pull.normalize_or_zero() * HOOK_SPEED;
    player.grounded = false;
}
