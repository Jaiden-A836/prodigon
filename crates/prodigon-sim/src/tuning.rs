//! Every gameplay number in one place.

/// Simulation rate.
pub const TICK_HZ: f64 = 60.0;
pub const DT: f32 = 1.0 / 60.0;
/// Distance polling runs every this many ticks (12 Hz).
pub const POLL_EVERY: u64 = 5;

pub mod player {
    /// Speed and length of a dash.
    pub const DASH: f32 = 19.0;
    pub const DASH_TIME: f32 = 0.16;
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

    pub const WALK: f32 = 7.6;
    pub const SPRINT: f32 = 10.8;
    /// How long a kill quickens the player, and by how much.
    pub const RUSH_TIME: f32 = 1.5;
    pub const RUSH_PACE: f32 = 1.15;
    pub const CROUCH: f32 = 3.2;
    pub const SLIDE: f32 = 14.5;
    pub const SLIDE_TIME: f32 = 0.7;
    pub const GROUND_ACCEL: f32 = 90.0;
    pub const AIR_ACCEL: f32 = 30.0;
    pub const JUMP_SPEED: f32 = 7.4;
    pub const GRAVITY: f32 = 20.0;
    /// Upward speed a jump pad gives, enough to clear a walkway.
    pub const PAD_SPEED: f32 = 13.4;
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
    pub const COOLDOWN: f32 = 5.0;
    pub const FUSE: f32 = 1.4;
    pub const SPEED: f32 = 18.0;
    pub const LIFT: f32 = 4.0;
    pub const RADIUS: f32 = 6.5;
    pub const DAMAGE: f32 = 150.0;
}

pub mod blast {
    /// Share of a blast that hurts the player who is caught in it.
    pub const SELF_DAMAGE: f32 = 0.2;
    /// Velocity a point-blank blast adds to whoever it throws.
    pub const PUSH: f32 = 13.0;
}

pub mod barrel {
    pub const HEALTH: f32 = 20.0;
    pub const RADIUS: f32 = 0.45;
    pub const HEIGHT: f32 = 1.2;
    pub const BLAST: f32 = 5.0;
    pub const DAMAGE: f32 = 110.0;
    /// Rolling speed after a shove.
    pub const SHOVE: f32 = 15.0;
    /// Delay before a damaged barrel goes off, so that chains ripple.
    pub const FUSE: f32 = 0.12;
}

pub mod water {
    /// Depth at which it drags at the legs, and at which one has to swim.
    pub const WADE: f32 = 0.3;
    pub const SWIM: f32 = 1.3;
    /// Share of speed kept while wading and while swimming.
    pub const WADE_PACE: f32 = 0.72;
    pub const SWIM_PACE: f32 = 0.55;
    pub const SINK: f32 = 1.4;
    pub const STROKE: f32 = 3.6;
    /// Upward speed of a kick out from the surface.
    pub const LEAP: f32 = 6.2;
}

pub mod slag {
    /// Damage per second of standing in a slag pool.
    pub const DPS: f32 = 16.0;
}

pub mod heal {
    pub const FODDER: f32 = 5.0;
    pub const DUELIST: f32 = 30.0;
    pub const ANCHOR: f32 = 40.0;
}

pub mod director {
    /// Seconds between two spawns of the same wave.
    pub const SPAWN_INTERVAL: f32 = 0.22;
    /// The next wave arrives once this few of the current one are left.
    pub const WAVE_OVERLAP: usize = 2;
    /// Most enemies alive at once.
    pub const MAX_ALIVE: usize = 16;
    /// Venting cycle: seconds off, then seconds on.
    pub const VENT_OFF: f32 = 6.0;
    pub const VENT_ON: f32 = 2.5;
    pub const VENT_DPS: f32 = 6.0;
    pub const INTERACT_RANGE: f32 = 2.8;
}
