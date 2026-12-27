//! A second, optional condition on a mission that pays extra scrap when met.

use bevy::prelude::*;

use crate::{
    Stats,
    enemy::{Role, Species},
    events::SimEvent,
    mission::Mission,
    player::Player,
    props::PropKind,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contract {
    Unhurt,
    Demolition,
    Sleuth,
    OneGun,
    Swift,
    Thorough,
    NoGrenades,
    Brawler,
    Steady,
    Cartographer,
}

/// Seconds allowed for the quick contract.
const PAR: f32 = 8.0 * 60.0;

impl Contract {
    pub const ALL: [Self; 10] = [
        Self::Unhurt,
        Self::Demolition,
        Self::Sleuth,
        Self::OneGun,
        Self::Swift,
        Self::Thorough,
        Self::NoGrenades,
        Self::Brawler,
        Self::Steady,
        Self::Cartographer,
    ];

    pub fn brief(self) -> &'static str {
        match self {
            Self::Unhurt => "LOSE NO HEALTH BEHIND SEALED DOORS",
            Self::Demolition => "SET OFF FIVE PROPS",
            Self::Sleuth => "BREAK OPEN THE FALSE PANEL",
            Self::OneGun => "FIRE ONLY ONE KIND OF WEAPON",
            Self::Swift => "BE OUT WITHIN EIGHT MINUTES",
            Self::Thorough => "LEAVE NO FIGHT UNFINISHED",
            Self::NoGrenades => "THROW NO GRENADES",
            Self::Brawler => "LAND TEN BASHES",
            Self::Steady => "NEVER DROP BELOW HALF HEALTH",
            Self::Cartographer => "SET FOOT IN EVERY ROOM",
        }
    }
}

/// What has happened so far that a contract could care about.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tally {
    pub sealed_hurt: bool,
    sealed: bool,
    pub props: u32,
    pub panel: bool,
    /// The first weapon fired, and whether another has been.
    first: Option<crate::weapons::Frame>,
    pub mixed: bool,
    pub grenades: u32,
    pub bashes: u32,
    pub low: bool,
}

impl Tally {
    pub fn note(&mut self, event: SimEvent) {
        match event {
            SimEvent::RoomSealed => self.sealed = true,
            SimEvent::RoomCleared => self.sealed = false,
            SimEvent::HealthHit => self.sealed_hurt |= self.sealed,
            SimEvent::GrenadeThrown => self.grenades += 1,
            SimEvent::Melee { hit: true } => self.bashes += 1,
            SimEvent::Fired { frame } => {
                let first = *self.first.get_or_insert(frame);
                self.mixed |= first != frame;
            }
            SimEvent::PropWorked { kind, .. } => match kind {
                PropKind::Crusher | PropKind::JumpPlate | PropKind::Locker => {}
                PropKind::Cache => self.panel = true,
                _ => self.props += 1,
            },
            _ => {}
        }
    }
}

impl Mission {
    /// Whether the extra condition has been kept.
    pub fn contract_met(&self) -> bool {
        let tally = &self.tally;
        self.config.contract.is_some_and(|contract| match contract {
            Contract::Unhurt => !tally.sealed_hurt,
            Contract::Demolition => tally.props >= 5,
            Contract::Sleuth => tally.panel,
            Contract::OneGun => !tally.mixed,
            Contract::Swift => self.seconds <= PAR,
            Contract::Thorough => self.unfinished() == 0,
            Contract::NoGrenades => tally.grenades == 0,
            Contract::Brawler => tally.bashes >= 10,
            Contract::Steady => !tally.low,
            Contract::Cartographer => self.rooms_entered.iter().all(|&r| r),
        })
    }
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

/// Keeps the running mission's tally and takes the iron from the fallen.
pub fn run(
    mut events: MessageReader<SimEvent>,
    player: Res<Player>,
    mission: Option<ResMut<Mission>>,
    mut stats: ResMut<Stats>,
) {
    let Some(mut mission) = mission else {
        events.clear();
        return;
    };
    for &event in events.read() {
        mission.tally.note(event);
        if let SimEvent::EnemyKilled { species, .. } = event {
            stats.iron += bounty(species);
        }
    }
    mission.tally.low |= player.vitals.health < 50.0;
}
