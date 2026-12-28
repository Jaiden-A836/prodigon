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
    /// The player broke the surface of water going in.
    Splash {
        pos: Vec3,
    },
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
    /// The Lodestone took hold of an enemy bolt.
    BoltCaught,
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
    /// A parasite has taken hold of a monster.
    Ridden {
        entity: Entity,
        rider: crate::enemy::Rider,
        pos: Vec3,
    },
    /// Two effects meeting in one monster.
    Reaction {
        pos: Vec3,
        name: &'static str,
    },
    /// A grenade other than a plain blast going off.
    Burst {
        kind: crate::weapons::Nade,
        pos: Vec3,
    },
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
    /// A corpse got back up, or something crawled out of a pile.
    Raised {
        pos: Vec3,
        /// A lying body was used up.
        corpse: bool,
    },
    /// A room's doors slammed shut.
    RoomSealed,
    RoomCleared,
    /// A generator caught or a nest died.
    ObjectiveStep,
    ObjectiveComplete,
    /// The player left by the lift.
    Extracted,
    /// The player stepped into the open slipgate at home.
    GateEntered,
    /// Someone at home has something to say.
    Said {
        who: crate::story::Speaker,
        line: &'static str,
    },
    /// The newcomer has held the gate and is one of the garrison.
    Arrived,
    /// The key to a locked way was picked up.
    KeyTaken,
    IronFound {
        amount: u32,
    },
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
    /// A jump pad throws the player.
    PadThrew {
        pos: Vec3,
    },
    /// One step of a situation is finished and the next begins.
    StageCleared,
    /// The suit pulled the player back from death.
    Recalled,
    /// An optional job is finished.
    SideDone {
        kind: crate::side::SideKind,
    },
    /// The area's surprise happens.
    Surprised {
        kind: crate::surprise::SurpriseKind,
    },
    /// A part is shot off a monster.
    PartLost {
        entity: Entity,
        species: crate::enemy::Species,
        part: crate::enemy::limbs::Part,
        pos: Vec3,
        dir: Vec3,
    },
    /// A flung monster hits a wall or another.
    Slammed {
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
