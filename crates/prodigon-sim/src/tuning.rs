//! Every gameplay number in one place.

/// Simulation rate.
pub const TICK_HZ: f64 = 60.0;
pub const DT: f32 = 1.0 / 60.0;
/// Distance polling runs every this many ticks (12 Hz).
pub const POLL_EVERY: u64 = 5;

pub mod player {
    pub const HEALTH: f32 = 100.0;
    /// 25% of max health.
    pub const PLATING: f32 = 25.0;
    pub const REGEN_DELAY: f32 = 3.5;
    /// Seconds to refill an empty plating buffer.
    pub const REGEN_FILL: f32 = 0.8;

    pub const RADIUS: f32 = 0.35;
    pub const HEIGHT: f32 = 1.8;
    pub const CROUCH_HEIGHT: f32 = 1.0;
    /// Eye offset below the top of the body.
    pub const EYE_DROP: f32 = 0.18;

    pub const WALK: f32 = 6.0;
    pub const SPRINT: f32 = 9.5;
    pub const CROUCH: f32 = 3.2;
    pub const SLIDE: f32 = 13.0;
    pub const SLIDE_TIME: f32 = 0.7;
    pub const GROUND_ACCEL: f32 = 90.0;
    pub const AIR_ACCEL: f32 = 18.0;
    pub const JUMP_SPEED: f32 = 7.0;
    pub const GRAVITY: f32 = 20.0;
    pub const STEP_HEIGHT: f32 = 0.45;
    pub const PITCH_LIMIT: f32 = 1.54;
}

pub mod melee {
    pub const RANGE: f32 = 2.4;
    /// Cosine of the half angle of the bash cone.
    pub const CONE_COS: f32 = 0.55;
    pub const DAMAGE: f32 = 45.0;
    /// Damage multiplier against a target in recovery.
    pub const PUNISH: f32 = 2.0;
    pub const COOLDOWN: f32 = 0.6;
}

pub mod grenade {
    pub const COOLDOWN: f32 = 8.0;
    pub const FUSE: f32 = 1.4;
    pub const SPEED: f32 = 18.0;
    pub const LIFT: f32 = 4.0;
    pub const RADIUS: f32 = 6.0;
    pub const DAMAGE: f32 = 120.0;
}

pub mod heal {
    pub const FODDER: f32 = 5.0;
    pub const DUELIST: f32 = 30.0;
    pub const ANCHOR: f32 = 40.0;
}

pub mod director {
    /// Seconds between two spawns of the same wave.
    pub const SPAWN_INTERVAL: f32 = 0.35;
    /// Venting cycle: seconds off, then seconds on.
    pub const VENT_OFF: f32 = 6.0;
    pub const VENT_ON: f32 = 2.5;
    pub const VENT_DPS: f32 = 6.0;
    pub const INTERACT_RANGE: f32 = 2.8;
}
