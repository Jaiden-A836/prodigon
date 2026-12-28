//! Something unlooked for in an area: a dead Vanguard's cache, a trader in
//! hiding, a squad holding out, or two packs at each other's throats.

use bevy::prelude::*;

use crate::{
    Stats,
    enemy::{Enemy, Nap},
    events::SimEvent,
    input::PlayerInput,
    mission::{FightState, Mission, REACH},
    player::Player,
};

/// Iron a hidden trader asks for patching a suit.
pub const TRADE: u32 = 60;
/// How long packs stay at war.
const FEUD: f32 = 120.0;

/// One kind of surprise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurpriseKind {
    Cache,
    Trader,
    Squad,
    War,
}

impl SurpriseKind {
    /// Every kind there is.
    pub const ALL: [Self; 4] = [Self::Cache, Self::Trader, Self::Squad, Self::War];

    /// What is said when it happens.
    pub fn news(self) -> &'static str {
        match self {
            Self::Cache => "A FALLEN VANGUARD'S CACHE",
            Self::Trader => "THE TRADER PATCHES YOUR SUIT",
            Self::Squad => "THE SQUAD IS RELIEVED. THEY HEAD HOME",
            Self::War => "THEY ARE TEARING AT EACH OTHER",
        }
    }
}

/// The surprise waiting in the running mission.
#[derive(Clone, Copy, Debug)]
pub struct Surprise {
    pub kind: SurpriseKind,
    pub room: usize,
    /// The fight in that room.
    pub encounter: usize,
    pub spot: Vec3,
    /// Over with.
    pub done: bool,
}

/// Makes the surprise happen when its moment comes.
pub fn run(
    input: Res<PlayerInput>,
    mission: Option<ResMut<Mission>>,
    mut player: ResMut<Player>,
    mut stats: ResMut<Stats>,
    mut enemies: Query<(Entity, &mut Enemy)>,
    mut events: MessageWriter<SimEvent>,
) {
    let Some(mut mission) = mission else { return };
    let mission = &mut *mission;
    let Some(surprise) = mission.surprise.as_mut().filter(|s| !s.done) else {
        return;
    };
    let near = |reach: f32| {
        (surprise.spot - player.pos).xz().length() < reach
            && (surprise.spot.y - player.pos.y).abs() < 2.0
    };
    let danger = mission.config.danger;
    let happened = match surprise.kind {
        SurpriseKind::Cache => {
            let found = near(1.6);
            if found {
                stats.iron += 60 + 30 * danger;
            }
            found
        }
        SurpriseKind::Trader => {
            let deal = near(REACH)
                && input.pressed(|b| b.interact)
                && stats.iron >= TRADE
                && wants_patching(&player);
            if deal {
                stats.iron -= TRADE;
                player.vitals.health = 100.0;
                player.vitals.plating = player.vitals.capacity;
            }
            deal
        }
        SurpriseKind::Squad => {
            let held = mission.encounters[surprise.encounter].state == FightState::Done;
            if held {
                stats.iron += 100;
            }
            held
        }
        SurpriseKind::War => {
            let seen = mission.rooms_entered[surprise.room];
            if seen {
                let pack: Vec<Entity> = enemies
                    .iter()
                    .filter(|(_, e)| {
                        !e.dead && e.gate == surprise.encounter && e.nap != Some(Nap::Closeted)
                    })
                    .map(|(entity, _)| entity)
                    .collect();
                // Each half goes for the other.
                let half = pack.len() / 2;
                for (i, &entity) in pack.iter().take(half * 2).enumerate() {
                    if let Ok((_, mut enemy)) = enemies.get_mut(entity) {
                        enemy.nap = None;
                        enemy.grudge = Some((pack[(i + half) % (half * 2)], FEUD));
                    }
                }
            }
            seen
        }
    };
    if happened {
        surprise.done = true;
        events.write(SimEvent::Surprised {
            kind: surprise.kind,
        });
    }
}

/// Whether there is anything for the trader to mend.
pub(crate) fn wants_patching(player: &Player) -> bool {
    player.vitals.health < 100.0 || player.vitals.plating < player.vitals.capacity
}
