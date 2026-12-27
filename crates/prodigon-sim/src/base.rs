//! The Bastion: the walkable home between missions, and its stations.

use bevy::prelude::*;

use crate::{
    arena::{Arena, Light, Torch},
    enemy::{Enemy, Species},
    events::SimEvent,
    input::PlayerInput,
    player::Player,
};

/// Something in the base to walk up to and use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Station {
    Table,
    Armory,
    Workbench,
    Quartermaster,
    Range,
    Pit,
    Lift,
    Trophies,
}

impl Station {
    pub const ALL: [Self; 8] = [
        Self::Table,
        Self::Armory,
        Self::Workbench,
        Self::Quartermaster,
        Self::Range,
        Self::Pit,
        Self::Lift,
        Self::Trophies,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Table => "MISSION TABLE",
            Self::Armory => "ARMORY",
            Self::Workbench => "WORKBENCH",
            Self::Quartermaster => "QUARTERMASTER",
            Self::Range => "FIRING RANGE",
            Self::Pit => "THE PIT",
            Self::Lift => "LIFT",
            Self::Trophies => "TROPHY HALL",
        }
    }

    /// Where it stands on the floor.
    pub fn pos(self) -> Vec3 {
        let (x, z) = match self {
            Self::Table => (0.0, 0.0),
            Self::Armory => (-17.0, -2.0),
            Self::Workbench => (-17.0, 8.0),
            Self::Quartermaster => (-9.0, 13.0),
            Self::Range => (13.0, 3.0),
            Self::Pit => (9.0, 13.0),
            Self::Lift => (0.0, -13.0),
            Self::Trophies => (-9.0, -13.0),
        };
        Vec3::new(x, 0.0, z)
    }
}

/// Distance at which a station can be used.
pub const REACH: f32 = 2.4;

const MAP: &[&str] = &[
    "######################",
    "#....................#",
    "#....................#",
    "#...P.....PP.....P...#",
    "#....................#",
    "#..............P.....#",
    "#..............P.....#",
    "#....................#",
    "#....................#",
    "#..............ccccc.#",
    "#....................#",
    "#...P..........P.....#",
    "#..............P.....#",
    "#.........pp.........#",
    "#....................#",
    "#....................#",
    "######################",
];

/// The floor of the firing range, the only place in the base to shoot.
const RANGE_MIN: Vec2 = Vec2::new(10.0, -16.0);
const RANGE_MAX: Vec2 = Vec2::new(20.0, 6.0);

/// Whether shooting is allowed at a spot.
pub fn on_range(at: Vec3) -> bool {
    let at = at.xz();
    at.cmpge(RANGE_MIN).all() && at.cmple(RANGE_MAX).all()
}

/// Where the practice dummies stand.
pub fn dummy_spots() -> [Vec3; 3] {
    [(13.0, -13.0), (16.0, -9.0), (18.0, -13.0)].map(|(x, z)| Vec3::new(x, 0.0, z))
}

/// The base. It starts half dark; missions power up the rest.
pub fn arena(completed: u32) -> Arena {
    let mut arena = Arena::new("THE BASTION", 0, MAP);
    arena.player_start = Vec3::new(0.0, 0.0, 6.0);
    arena.terminal = Station::Lift.pos();
    let powered = 3 + completed as usize;
    let lamps = [
        (0.0, 2.0),
        (-15.0, -2.0),
        (14.0, -8.0),
        (0.0, -12.0),
        (-15.0, 9.0),
        (13.0, 4.0),
        (-9.0, 12.0),
        (9.0, 12.0),
        (-9.0, -12.0),
        (10.0, -2.0),
        (-6.0, 2.0),
        (6.0, -6.0),
    ];
    arena.lights = lamps
        .iter()
        .take(powered.min(lamps.len()))
        .map(|&(x, z)| Light {
            pos: Vec3::new(x, 4.2, z),
            warm: true,
        })
        .collect();
    let wall = arena.max;
    arena.torches = [-12.0, -4.0, 4.0, 12.0]
        .into_iter()
        .flat_map(|x| {
            [
                Torch {
                    pos: Vec3::new(x, 2.4, -wall.y + 0.1),
                    normal: Vec3::Z,
                },
                Torch {
                    pos: Vec3::new(x, 2.4, wall.y - 0.1),
                    normal: Vec3::NEG_Z,
                },
            ]
        })
        .collect();
    arena
}

/// The station the player is standing at.
pub fn in_reach(player: Vec3) -> Option<Station> {
    Station::ALL
        .into_iter()
        .find(|s| s.pos().xz().distance(player.xz()) < REACH)
}

/// Present only while in the base.
#[derive(Resource, Clone, Debug, Default)]
pub struct Base {
    /// The kinds that may be called up on the range.
    pub known: Vec<Species>,
}

/// A target that stays put and mends itself.
#[derive(Component, Clone, Copy, Debug)]
pub struct Dummy {
    pub pos: Vec3,
}

/// Keeps the base safe: nobody is hurt, dummies mend, guns are only fired on
/// the range and stations answer to the use key.
pub fn run(
    base: Option<Res<Base>>,
    input: Res<PlayerInput>,
    mut player: ResMut<Player>,
    mut dummies: Query<&mut Enemy, With<Dummy>>,
    mut events: MessageWriter<SimEvent>,
) {
    if base.is_none() {
        return;
    }
    player.vitals.health = crate::tuning::player::HEALTH;
    player.arsenal.holstered = !on_range(player.pos);
    for mut enemy in &mut dummies {
        if enemy.health < enemy.max_health * 0.5 {
            enemy.health = enemy.max_health;
        }
    }
    if input.pressed(|b| b.interact)
        && let Some(station) = in_reach(player.pos)
    {
        events.write(SimEvent::StationUsed(station));
    }
}
