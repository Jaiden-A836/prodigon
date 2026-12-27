//! One-way notifications from the simulation to presentation layers.

use bevy::prelude::*;

use crate::{
    enemy::{Attack, Species},
    weapons::Frame,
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
    /// A weapon went off, once per discharge.
    Fired {
        frame: Frame,
    },
    /// Lightning between two points.
    Arc {
        from: Vec3,
        to: Vec3,
    },
    Shot {
        frame: Frame,
        from: Vec3,
        to: Vec3,
        surface: Option<Vec3>,
    },
    EnemySpawned {
        entity: Entity,
        species: Species,
        pos: Vec3,
    },
    EnemyHit {
        entity: Entity,
        species: Species,
        pos: Vec3,
        dir: Vec3,
        damage: f32,
    },
    EnemyKilled {
        entity: Entity,
        species: Species,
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
        species: Species,
        attack: Attack,
        pos: Vec3,
    },
    EnemyExecute {
        entity: Entity,
        species: Species,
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
    /// A line caught the player.
    Hooked {
        from: Vec3,
    },
    /// A corpse got back up.
    Raised {
        pos: Vec3,
    },
    /// A room's doors slammed shut.
    RoomSealed,
    RoomCleared,
    /// A generator caught or a nest died.
    ObjectiveStep,
    ObjectiveComplete,
    /// The player left by the lift.
    Extracted,
    PickedUp,
    /// A prop did what it does: burst, stamped, threw or opened.
    /// A lying body is blown apart.
    CorpseGibbed {
        pos: Vec3,
        species: Species,
    },
    /// A door starts to move.
    DoorMoved {
        pos: Vec3,
    },
    /// A door comes to rest.
    DoorStopped {
        pos: Vec3,
    },
    PropWorked {
        kind: crate::props::PropKind,
        pos: Vec3,
    },
    StationUsed(crate::base::Station),
    Jumped,
    Landed {
        speed: f32,
    },
    Slid,
    WeaponSwitched,
    PlayerDied,
}
