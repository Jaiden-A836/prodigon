//! First-person movement and survivability.

use bevy::prelude::*;

use crate::{
    arena::Arena,
    events::SimEvent,
    input::PlayerInput,
    physics::{collides, move_body},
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
    /// Seconds of slide left.
    pub slide: f32,
    pub vitals: Vitals,
    pub arsenal: Arsenal,
    /// What landed the final blow.
    pub death: Option<&'static str>,
    /// How much harder blows land in the current sector.
    pub threat: f32,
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
            slide: 0.0,
            vitals: Vitals::default(),
            arsenal: Arsenal::default(),
            death: None,
            threat: 1.0,
        }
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
        let hit = self.vitals.damage(amount * self.threat);
        if hit.bled > 0.0 {
            events.write(SimEvent::HealthHit);
        } else if hit.absorbed > 0.0 {
            events.write(SimEvent::PlatingHit);
        }
        if self.vitals.is_dead() {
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
    let mut horizontal = player.velocity.xz();
    if player.slide > 0.0 {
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

    if input.pressed(|b| b.jump) && player.grounded {
        player.velocity.y = JUMP_SPEED;
        player.slide = 0.0;
        events.write(SimEvent::Jumped);
    }
    player.velocity.y -= GRAVITY * player.gravity * DT;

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
    if moved.grounded && !was_grounded && falling > 6.0 {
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
