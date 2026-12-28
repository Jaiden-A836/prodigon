//! The other Vanguards at home, and the newcomer's arrival among them.
//!
//! They are part of the Bastion, not fighters: they walk their rounds, talk when
//! spoken to and are never hurt.

use bevy::prelude::*;

use crate::{
    arena::Arena,
    base::{Base, Station},
    enemy::{self, Enemy, Species},
    events::SimEvent,
    input::PlayerInput,
    physics::depenetrate,
    player::Player,
    story::{self, Speaker},
    tuning::DT,
};

/// Distance at which a Vanguard can be spoken to.
pub const TALK_REACH: f32 = 2.2;
/// How close the player can get to one.
const ELBOW: f32 = 0.8;
const PACE: f32 = 1.6;

/// What a Vanguard is busy with, which also says how they are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Duty {
    Stand,
    Walk,
    Spar,
    Shoot,
    Sit,
}

/// One of the garrison.
#[derive(Component, Clone, Debug)]
pub struct Vanguard {
    pub speaker: Speaker,
    pub duty: Duty,
    pub pos: Vec3,
    pub yaw: f32,
    /// Where a walker goes, round and round.
    pub route: &'static [(f32, f32)],
    leg: usize,
    /// Times spoken to.
    pub turns: usize,
}

impl Vanguard {
    fn new(speaker: Speaker, duty: Duty, (x, z): (f32, f32), yaw: f32) -> Self {
        Self {
            speaker,
            duty,
            pos: Vec3::new(x, 0.0, z),
            yaw,
            route: &[],
            leg: 0,
            turns: 0,
        }
    }
}

/// Where those brought home settle.
const QUARTER: [(f32, f32); 8] = [
    (-25.0, 7.0),
    (-22.0, 7.5),
    (-19.0, 7.0),
    (-16.0, 7.5),
    (-24.0, 10.0),
    (-21.0, 10.5),
    (-18.0, 10.0),
    (-12.0, 8.0),
];

/// The people living in the quarter, one for each brought home while there is room.
pub fn quarter(survivors: u32) -> impl Iterator<Item = Vanguard> {
    QUARTER
        .into_iter()
        .take(survivors as usize)
        .enumerate()
        .map(|(i, at)| {
            let duty = if i % 3 == 0 { Duty::Stand } else { Duty::Sit };
            Vanguard::new(Speaker::Survivor, duty, at, i as f32 * 2.1)
        })
}

/// The person behind a surprise, for those that are people.
pub fn stranger(kind: crate::surprise::SurpriseKind, at: Vec3) -> Option<Vanguard> {
    use crate::surprise::SurpriseKind;
    let (speaker, duty) = match kind {
        SurpriseKind::Trader => (Speaker::Survivor, Duty::Sit),
        SurpriseKind::Squad => (Speaker::Vanguard, Duty::Stand),
        SurpriseKind::Cache | SurpriseKind::War => return None,
    };
    let mut person = Vanguard::new(speaker, duty, (at.x, at.z), 0.0);
    person.pos = at;
    Some(person)
}

/// The garrison and where each begins.
pub fn roll_call() -> Vec<Vanguard> {
    use Duty::{Shoot, Sit, Spar, Stand, Walk};
    use Speaker::{Armorer, Gatekeeper, Marshal, Vanguard as Ranker};
    use std::f32::consts::{FRAC_PI_2, PI};
    let patrol = Vanguard {
        route: &[(-9.0, -3.0), (-9.0, 9.0), (9.0, 9.0), (9.0, -3.0)],
        ..Vanguard::new(Ranker, Walk, (-9.0, -3.0), 0.0)
    };
    vec![
        Vanguard::new(Marshal, Stand, (3.0, 2.0), FRAC_PI_2),
        // Behind the quartermaster's counter.
        Vanguard::new(Ranker, Stand, (-19.0, -12.7), PI),
        Vanguard::new(Armorer, Stand, (-22.0, -8.0), -FRAC_PI_2),
        Vanguard::new(Gatekeeper, Stand, (5.0, -8.0), PI),
        Vanguard::new(Ranker, Stand, (-20.0, -5.0), FRAC_PI_2),
        Vanguard::new(Ranker, Spar, (19.0, 9.0), -FRAC_PI_2),
        Vanguard::new(Ranker, Spar, (20.5, 9.0), FRAC_PI_2),
        Vanguard::new(Ranker, Shoot, (21.0, -3.0), 0.0),
        Vanguard::new(Ranker, Sit, (7.0, 19.0), 0.0),
        Vanguard::new(Ranker, Sit, (13.0, 21.0), FRAC_PI_2),
        patrol,
    ]
}

/// The newcomer's first minutes: waking, walking out and holding the gate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Arrival {
    /// Waking in the vault and walking to the hall.
    #[default]
    Wake,
    /// Fighting what came through the gate.
    Surge,
}

/// Where the newcomer wakes.
pub const VAULT: Vec3 = Vec3::new(0.0, 0.0, -21.0);
/// Walking south past this wakes the gate.
const SURGE_LINE: f32 = -4.0;

/// What comes through during the arrival.
fn surge() -> impl Iterator<Item = (Species, Vec3)> {
    [-1.2, 0.0, 1.2].into_iter().map(|x| {
        (
            Species::Gnasher,
            Station::Gate.pos() + Vec3::new(x, 0.0, 0.2),
        )
    })
}

/// Walks the garrison, lets them be spoken to and runs the arrival.
#[allow(clippy::too_many_arguments)]
pub fn run(
    base: Option<ResMut<Base>>,
    input: Res<PlayerInput>,
    mut player: ResMut<Player>,
    arena: Res<Arena>,
    mut vanguards: Query<&mut Vanguard>,
    enemies: Query<&Enemy, Without<crate::base::Dummy>>,
    mut commands: Commands,
    mut events: MessageWriter<SimEvent>,
    // The load whose sleeper has been spoken to.
    mut said_wake: Local<Option<u64>>,
) {
    let Some(mut base) = base else {
        return;
    };
    for mut vanguard in &mut vanguards {
        if vanguard.duty == Duty::Walk && !vanguard.route.is_empty() {
            let (x, z) = vanguard.route[vanguard.leg % vanguard.route.len()];
            let to = Vec3::new(x, 0.0, z) - vanguard.pos;
            if to.length() < 0.2 {
                vanguard.leg += 1;
            } else {
                let step = to.normalize() * PACE * DT;
                vanguard.pos += step;
                vanguard.yaw = (-step.x).atan2(-step.z);
            }
        }
        // Nobody can be walked through.
        let away = (player.pos - vanguard.pos).with_y(0.0);
        let distance = away.length();
        if distance < ELBOW && distance > 0.01 {
            player.pos += away / distance * (ELBOW - distance);
            // Shouldering past must never put anyone through a wall.
            let height = player.height;
            depenetrate(
                &arena,
                &mut player.pos,
                crate::tuning::player::RADIUS,
                height,
            );
        }
    }
    match base.arrival {
        Some(Arrival::Wake) => {
            if said_wake.replace(arena.id) != Some(arena.id) {
                events.write(SimEvent::Said {
                    who: Speaker::Marshal,
                    line: story::arrival::WAKE,
                });
            }
            if player.pos.z > SURGE_LINE {
                base.arrival = Some(Arrival::Surge);
                for (species, spot) in surge() {
                    let body = enemy::Body::new(species, spot);
                    commands.spawn((Enemy::new(species, 1, spot, 0.0), body));
                }
                events.write(SimEvent::Said {
                    who: Speaker::Marshal,
                    line: story::arrival::SURGE,
                });
            }
        }
        // The fallen are taken away, so an empty gate means it is won.
        Some(Arrival::Surge) if enemies.iter().all(|enemy| enemy.dead) => {
            base.arrival = None;
            events.write(SimEvent::Said {
                who: Speaker::Marshal,
                line: story::arrival::HELD,
            });
            events.write(SimEvent::Arrived);
        }
        _ => {}
    }
    // Stations answer first where both are in reach.
    if input.pressed(|b| b.interact)
        && base.arrival.is_none()
        && crate::base::in_reach(player.pos).is_none()
    {
        let near = vanguards
            .iter_mut()
            .find(|v| v.pos.xz().distance(player.pos.xz()) < TALK_REACH);
        if let Some(mut vanguard) = near {
            let line = story::line(vanguard.speaker, base.war, vanguard.turns);
            vanguard.turns += 1;
            events.write(SimEvent::Said {
                who: vanguard.speaker,
                line,
            });
        }
    }
}
