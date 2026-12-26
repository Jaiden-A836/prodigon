//! One-way notifications from the simulation to presentation layers.

use bevy::prelude::*;

use crate::{
    enemy::{Attack, Role},
    weapons::Weapon,
};

/// Something that happened in a tick, for audio, effects and HUD to react to.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub enum SimEvent {
    PlatingHit,
    HealthHit,
    PlatingRegenStarted,
    PlatingRegenComplete,
    /// Where the last damage to the player came from.
    Hurt {
        from: Vec3,
    },
    Healed {
        amount: f32,
        burst: bool,
    },
    /// One pellet or beam. `surface` is the normal when it struck the level.
    Shot {
        weapon: Weapon,
        from: Vec3,
        to: Vec3,
        surface: Option<Vec3>,
    },
    EnemySpawned {
        entity: Entity,
        role: Role,
        pos: Vec3,
    },
    EnemyHit {
        entity: Entity,
        role: Role,
        pos: Vec3,
        dir: Vec3,
        damage: f32,
    },
    EnemyKilled {
        entity: Entity,
        role: Role,
        pos: Vec3,
        /// Direction of the killing blow.
        dir: Vec3,
        /// Overkilled: the body comes apart.
        gib: bool,
    },
    Melee {
        hit: bool,
    },
    GrenadeThrown,
    GrenadeBounced {
        pos: Vec3,
    },
    Explosion {
        pos: Vec3,
    },
    BarrelShoved {
        pos: Vec3,
    },
    EnemyWindup {
        entity: Entity,
        role: Role,
        attack: Attack,
        pos: Vec3,
    },
    EnemyExecute {
        entity: Entity,
        role: Role,
        attack: Attack,
        pos: Vec3,
    },
    /// A kill extended the chain to this length.
    Chain {
        length: u32,
    },
    OverdriveStarted,
    SectorStarted {
        sector: u32,
    },
    SectorCleared,
    /// The next wave of the sector is coming in.
    GateOpened {
        wave: usize,
    },
    Jumped,
    Landed {
        speed: f32,
    },
    Slid,
    WeaponSwitched,
    PlayerDied,
}
