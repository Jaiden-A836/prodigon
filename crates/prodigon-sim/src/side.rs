//! Optional work in an area: each job done pays Black Iron and improves the
//! weapon taken home.

use bevy::{ecs::message::MessageCursor, prelude::*};

use crate::{
    Stats,
    enemy::{Enemy, Role, Species, Trait, Traits},
    events::SimEvent,
    input::PlayerInput,
    mission::{Mission, REACH},
    player::Player,
    props::PropKind,
};

/// One kind of optional work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SideKind {
    Rescue,
    Relay,
    Vault,
    LostGear,
    NameTags,
    Elite,
    Secrets,
    Slayer,
    Scavenger,
    Brawler,
    Swift,
    Unbroken,
}

/// Seconds allowed for the quick job.
pub const PAR: f32 = 12.0 * 60.0;
/// How close a thing lying on the floor is picked up from.
const PICKUP: f32 = 1.6;

impl SideKind {
    /// Every job there is.
    pub const ALL: [Self; 12] = [
        Self::Rescue,
        Self::Relay,
        Self::Vault,
        Self::LostGear,
        Self::NameTags,
        Self::Elite,
        Self::Secrets,
        Self::Slayer,
        Self::Scavenger,
        Self::Brawler,
        Self::Swift,
        Self::Unbroken,
    ];

    /// What the player is asked to do.
    pub fn brief(self) -> &'static str {
        match self {
            Self::Rescue => "FREE THE TRAPPED SURVIVOR",
            Self::Relay => "SMASH THE SIGNAL RELAY",
            Self::Vault => "FORCE THE SEALED VAULT",
            Self::LostGear => "RECOVER THE LOST KIT",
            Self::NameTags => "BRING HOME THREE NAME TAGS",
            Self::Elite => "PUT DOWN THE MARKED ONE",
            Self::Secrets => "OPEN THE LOCKER AND THE FALSE PANEL",
            Self::Slayer => "KILL SIXTY",
            Self::Scavenger => "SET OFF TEN PROPS",
            Self::Brawler => "LAND TEN BASHES",
            Self::Swift => "BE OUT WITHIN TWELVE MINUTES",
            Self::Unbroken => "COME BACK WITHOUT A RECALL",
        }
    }

    /// The prompt at the thing to be used, for the jobs that have one.
    pub fn verb(self) -> Option<&'static str> {
        match self {
            Self::Rescue => Some("FREE THEM"),
            Self::Relay => Some("SMASH THE RELAY"),
            Self::Vault => Some("FORCE THE VAULT"),
            _ => None,
        }
    }

    /// How many times it must be done.
    pub fn need(self) -> u32 {
        match self {
            Self::NameTags => 3,
            Self::Secrets => 2,
            Self::Slayer => 60,
            Self::Scavenger | Self::Brawler => 10,
            _ => 1,
        }
    }

    /// Things standing or lying in the level for it.
    pub fn spots(self) -> usize {
        match self {
            Self::Rescue | Self::Relay | Self::Vault | Self::LostGear => 1,
            Self::NameTags => 3,
            _ => 0,
        }
    }

    /// Whether it can only be judged on the way out.
    pub fn at_the_end(self) -> bool {
        matches!(self, Self::Swift | Self::Unbroken)
    }
}

/// The marked monster of the elite job.
#[derive(Clone, Copy, Debug)]
pub struct Marked {
    /// What kind of monster it is.
    pub species: Species,
    /// The traits that pick it out from the rest.
    pub traits: Traits,
    /// The fight it belongs to.
    pub encounter: usize,
}

/// One job in the running mission.
#[derive(Clone, Debug)]
pub struct Side {
    pub kind: SideKind,
    /// Things still to be used or picked up.
    pub spots: Vec<Vec3>,
    pub got: u32,
    pub marked: Option<Marked>,
}

impl Side {
    /// A job not yet started.
    pub fn new(kind: SideKind) -> Self {
        Self {
            kind,
            spots: Vec::new(),
            got: 0,
            marked: None,
        }
    }

    /// Whether it has been done, judging the end-of-area jobs as if leaving now.
    pub fn met(&self, mission: &Mission, player: &Player) -> bool {
        match self.kind {
            SideKind::Swift => mission.seconds <= PAR,
            SideKind::Unbroken => player.recall.is_some(),
            kind => self.got >= kind.need(),
        }
    }
}

/// Traits of a marked monster, two that are never the ward.
pub fn marked_traits(turn: usize) -> Traits {
    Traits::default()
        .with(Trait::ALL[turn % (Trait::ALL.len() - 1)])
        .with(Trait::ALL[(turn + 1) % (Trait::ALL.len() - 1)])
}

/// The Black Iron in a body.
fn bounty(species: Species) -> u32 {
    if species.is_boss() {
        return 40;
    }
    match species.spec().role {
        Role::Fodder => 1,
        Role::Duelist => 2,
        _ => 5,
    }
}

/// Takes the iron from the fallen and keeps the count of every job.
pub fn run(
    // It reads and writes the same messages, so it keeps its own place in them.
    mut seen: Local<MessageCursor<SimEvent>>,
    mut messages: ResMut<Messages<SimEvent>>,
    input: Res<PlayerInput>,
    player: Res<Player>,
    mission: Option<ResMut<Mission>>,
    enemies: Query<&Enemy>,
    mut stats: ResMut<Stats>,
) {
    let events: Vec<SimEvent> = seen.read(&messages).copied().collect();
    let Some(mut mission) = mission else {
        return;
    };
    let mission = &mut *mission;
    let (mut kills, mut bashes, mut props, mut secrets) = (0, 0, 0, 0);
    for event in events {
        match event {
            SimEvent::EnemyKilled { species, .. } => {
                kills += 1;
                stats.iron += bounty(species);
            }
            SimEvent::Melee { hit: true } => bashes += 1,
            SimEvent::PropWorked { kind, .. } => match kind {
                PropKind::Locker | PropKind::Cache => secrets += 1,
                PropKind::Crusher | PropKind::JumpPlate => {}
                _ => props += 1,
            },
            _ => {}
        }
    }
    let at = player.pos;
    let interact = input.pressed(|b| b.interact);
    for side in &mut mission.sides {
        let before = side.got >= side.kind.need();
        match side.kind {
            SideKind::Slayer => side.got += kills,
            SideKind::Brawler => side.got += bashes,
            SideKind::Scavenger => side.got += props,
            SideKind::Secrets => side.got += secrets,
            SideKind::Elite => {
                if let Some(marked) = side.marked {
                    let alive = enemies.iter().any(|e| {
                        !e.dead
                            && e.gate == marked.encounter
                            && e.species == marked.species
                            && e.traits == marked.traits
                    });
                    side.got = u32::from(!alive);
                }
            }
            kind => {
                let used = kind.verb().is_some();
                let reach = if used { REACH } else { PICKUP };
                let taken = side.spots.iter().position(|&spot| {
                    (spot - at).xz().length() < reach
                        && (spot.y - at.y).abs() < 2.0
                        && (!used || interact)
                });
                if let Some(i) = taken {
                    side.spots.remove(i);
                    side.got += 1;
                }
            }
        }
        if !side.kind.at_the_end() && !before && side.got >= side.kind.need() {
            messages.write(SimEvent::SideDone { kind: side.kind });
        }
    }
}
