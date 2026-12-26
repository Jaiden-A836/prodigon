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
    Healed {
        amount: f32,
        burst: bool,
    },
    Shot {
        weapon: Weapon,
        from: Vec3,
        to: Vec3,
    },
    EnemyHit {
        pos: Vec3,
    },
    Melee {
        hit: bool,
    },
    GrenadeThrown,
    Explosion {
        pos: Vec3,
    },
    EnemyWindup {
        role: Role,
        attack: Attack,
        pos: Vec3,
    },
    EnemyExecute {
        role: Role,
        attack: Attack,
        pos: Vec3,
    },
    EnemyKilled {
        role: Role,
        pos: Vec3,
    },
    SectorStarted {
        sector: u32,
    },
    SectorCleared,
    GateOpened,
    Jumped,
    Slid,
    WeaponSwitched,
    PlayerDied,
}
