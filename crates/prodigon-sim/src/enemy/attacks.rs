//! What each attack costs to commit to and what it does.

/// Every offensive action an enemy can commit to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Attack {
    /// Fodder lunge.
    Bite,
    /// Ranged Fodder: a short inaccurate burst.
    Spit,
    /// Duelist heavy projectile.
    Bolt,
    /// Duelist gap closer.
    Lunge,
    /// Anchor expanding shockwave.
    Shockwave,
    /// Anchor hazards dropped where the player stood.
    Barrage,
    /// A swollen body bursts.
    Burst,
    /// A slow lobbed shot from the air.
    Glob,
    /// A line that drags the player in.
    Hook,
    /// A long aimed shot.
    Snipe,
    /// A short shockwave behind a shield.
    Slam,
    /// Sews a corpse back together.
    Raise,
    /// A nest lets its young out.
    Hatch,
    /// A fan of projectiles.
    Volley,
    /// A boss runs the player down.
    Charge,
    /// A turning stream of iron.
    Spiral,
    /// The roof comes down about the player.
    Rain,
    /// Rings of slag spread from its feet.
    Flood,
    /// It jumps at the player and lands hard.
    Leap,
    /// A burst walked from one side to the other.
    Sweep,
    /// It calls its servants.
    Summon,
}

/// The fixed range, timing and damage of an attack.
pub struct AttackSpec {
    /// Wind-up starts once the target is this close.
    pub commit_range: f32,
    pub windup: f32,
    pub execute: f32,
    pub recovery: f32,
    pub damage: f32,
}

const fn of(
    commit_range: f32,
    windup: f32,
    execute: f32,
    recovery: f32,
    damage: f32,
) -> AttackSpec {
    AttackSpec {
        commit_range,
        windup,
        execute,
        recovery,
        damage,
    }
}

impl Attack {
    /// The tuning for this attack.
    pub fn spec(self) -> &'static AttackSpec {
        match self {
            Self::Bite => &const { of(4.2, 0.24, 0.34, 0.45, 8.0) },
            Self::Spit => &const { of(13.0, 0.3, 0.36, 0.5, 4.0) },
            Self::Bolt => &const { of(18.0, 0.9, 0.15, 1.5, 24.0) },
            Self::Lunge => &const { of(5.5, 0.7, 0.3, 1.4, 20.0) },
            Self::Shockwave => &const { of(10.0, 1.7, 0.7, 2.4, 30.0) },
            Self::Barrage => &const { of(17.0, 1.5, 0.5, 2.2, 14.0) },
            Self::Burst => &const { of(2.6, 0.7, 0.1, 0.2, 35.0) },
            Self::Glob => &const { of(20.0, 0.7, 0.2, 0.8, 10.0) },
            Self::Hook => &const { of(14.0, 0.85, 0.5, 1.4, 8.0) },
            Self::Snipe => &const { of(40.0, 1.2, 0.15, 1.6, 34.0) },
            Self::Slam => &const { of(4.5, 0.9, 0.4, 1.6, 22.0) },
            Self::Raise => &const { of(30.0, 1.5, 0.2, 1.0, 0.0) },
            Self::Hatch => &const { of(18.0, 1.0, 0.2, 0.5, 0.0) },
            Self::Volley => &const { of(30.0, 1.1, 0.6, 1.2, 10.0) },
            Self::Charge => &const { of(22.0, 1.0, 0.9, 1.8, 30.0) },
            Self::Spiral => &const { of(30.0, 1.2, 1.0, 1.4, 9.0) },
            Self::Rain => &const { of(35.0, 1.3, 0.3, 1.8, 13.0) },
            Self::Flood => &const { of(24.0, 1.5, 0.3, 2.2, 12.0) },
            Self::Leap => &const { of(20.0, 0.9, 0.9, 1.6, 26.0) },
            Self::Sweep => &const { of(28.0, 1.0, 0.7, 1.3, 10.0) },
            Self::Summon => &const { of(30.0, 1.4, 0.2, 1.2, 0.0) },
        }
    }

    /// Whether it sends out shots that can be struck back.
    pub fn fires_bolts(self) -> bool {
        matches!(
            self,
            Self::Spit
                | Self::Bolt
                | Self::Glob
                | Self::Snipe
                | Self::Volley
                | Self::Spiral
                | Self::Sweep
        )
    }

    /// What the death screen says when this attack kills.
    pub fn cause(self) -> &'static str {
        match self {
            Self::Bite => "A LEAPING BEAST",
            Self::Spit => "SPAT BILE",
            Self::Bolt => "AN IRON BOLT",
            Self::Lunge => "A BLADE",
            Self::Shockwave => "A SHOCKWAVE",
            Self::Barrage => "FALLING FIRE",
            Self::Burst => "BLOATER BURST",
            Self::Glob => "SHRIKE BILE",
            Self::Hook => "TETHER HOOK",
            Self::Snipe => "SIGHTLINE SHOT",
            Self::Slam => "BULWARK SLAM",
            Self::Raise => "STITCHER",
            Self::Hatch => "NEST",
            Self::Volley => "IRON VOLLEY",
            Self::Charge => "CRUSHING CHARGE",
            Self::Spiral => "A SPIRAL OF IRON",
            Self::Rain => "THE FALLING ROOF",
            Self::Flood => "BOILING SLAG",
            Self::Leap => "A CRUSHING LEAP",
            Self::Sweep => "A SWEEPING BURST",
            Self::Summon => "ITS SERVANTS",
        }
    }
}
