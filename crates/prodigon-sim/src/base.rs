//! The Bastion: the walkable home between missions, and its stations.

use bevy::prelude::*;

use crate::{
    arena::{Arena, Block, BlockKind, Light, Torch},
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
    Gate,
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
        Self::Gate,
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
            Self::Gate => "SLIPGATE",
            Self::Trophies => "TROPHY HALL",
        }
    }

    /// Where it stands on the floor.
    pub fn pos(self) -> Vec3 {
        let (x, z) = match self {
            Self::Table => (0.0, 2.0),
            Self::Armory => (-25.5, -8.0),
            Self::Workbench => (-25.0, -1.0),
            Self::Quartermaster => (-19.0, -12.0),
            Self::Range => (19.0, -1.0),
            Self::Pit => (22.0, 10.0),
            Self::Gate => (0.0, -9.0),
            Self::Trophies => (-9.0, 21.0),
        };
        Vec3::new(x, 0.0, z)
    }
}

/// Ground spots of the raising tanks along the walls of the vault, where the
/// dead are brought back.
pub const PODS: [(f32, f32); 6] = [
    (-6.9, -22.8),
    (-6.9, -20.3),
    (-6.9, -17.8),
    (6.9, -22.8),
    (6.9, -20.3),
    (6.9, -17.8),
];
/// The relay that feeds them, behind where a newcomer wakes.
pub const RELAY: (f32, f32) = (0.0, -23.2);

/// The solid bulk of what stands at the stations: centre across the floor,
/// width, height and depth.
fn furniture() -> Vec<Block> {
    let table: &[(f32, f32, f32, f32, f32)] = &[(0.0, 0.0, 2.6, 1.0, 1.6)];
    let bench = &[(-1.4, 0.0, 1.2, 1.1, 2.8)];
    let counter = &[
        (0.0, 0.4, 3.4, 1.2, 1.0),
        (-1.9, 0.8, 0.9, 1.2, 0.9),
        (1.9, 0.8, 0.9, 0.9, 0.9),
    ];
    let range = &[(-2.0, -3.0, 0.2, 1.2, 6.2), (0.0, 0.0, 0.8, 1.0, 0.8)];
    let plinths = &[
        (-1.4, -0.8, 0.9, 1.8, 0.9),
        (0.0, -0.8, 0.9, 2.2, 0.9),
        (1.4, -0.8, 0.9, 1.8, 0.9),
    ];
    let posts = &[(-2.35, 0.0, 1.2, 4.2, 1.2), (2.35, 0.0, 1.2, 4.2, 1.2)];
    [
        (Station::Table, table),
        (Station::Workbench, bench),
        (Station::Quartermaster, counter),
        (Station::Range, range),
        (Station::Trophies, plinths),
        (Station::Gate, posts),
    ]
    .into_iter()
    .flat_map(|(station, parts)| {
        let at = station.pos();
        parts
            .iter()
            .map(move |&(x, z, w, h, d)| Block::new(BlockKind::Unseen, at.x + x, at.z + z, w, h, d))
    })
    .chain(
        PODS.iter()
            .map(|&(x, z)| Block::new(BlockKind::Unseen, x, z, 1.4, 2.8, 1.4)),
    )
    .chain([Block::new(
        BlockKind::Unseen,
        RELAY.0,
        RELAY.1,
        1.6,
        3.6,
        1.2,
    )])
    .collect()
}

/// What the base is called.
pub const NAME: &str = "THE BASTION";

/// Distance at which a station can be used.
pub const REACH: f32 = 2.4;

const MAP: &[&str] = &[
    "##############################",
    "###########........###########",
    "###########........###########",
    "###########........###########",
    "###########........###########",
    "############......############",
    "#C.....#5555......5555#......#",
    "#......#5555......5555#......#",
    "#......#5....P..P....5#......#",
    "#.......4............4.......#",
    "#.......3..P......P..3.......#",
    "#.......2............2.......#",
    "#......#1............1#......#",
    "#......#..............#.c..c.#",
    "#cc....#..............#......#",
    "########...P......P...#......#",
    "#............................#",
    "#...........................C#",
    "#......#..............#.....c#",
    "######.......####.......######",
    "#..3333......##..............#",
    "#..3~~3..........c..c......C.#",
    "#..3~~3......................#",
    "#..3333......##..c..c....c...#",
    "#............##.............C#",
    "##############################",
];

/// The floor of the firing range, the only place in the base to shoot.
const RANGE_MIN: Vec2 = Vec2::new(16.0, -14.0);
const RANGE_MAX: Vec2 = Vec2::new(28.0, 0.0);

/// Whether shooting is allowed at a spot.
pub fn on_range(at: Vec3) -> bool {
    let at = at.xz();
    at.cmpge(RANGE_MIN).all() && at.cmple(RANGE_MAX).all()
}

/// Where the practice dummies stand.
pub fn dummy_spots() -> [Vec3; 3] {
    [(19.0, -11.0), (22.0, -9.0), (25.0, -11.0)].map(|(x, z)| Vec3::new(x, 0.0, z))
}

/// The base. It starts half dark; missions power up the rest.
pub fn arena(completed: u32) -> Arena {
    let mut arena = Arena::new(NAME, 0, MAP);
    // Just out of the slipgate, facing into the hall.
    arena.player_start = Vec3::new(0.0, 0.0, -6.0);
    arena.terminal = Station::Gate.pos();
    arena.add_blocks(furniture());
    let powered = 4 + completed as usize;
    let lamps = [
        (0.0, -3.0),
        (-21.0, -6.0),
        (22.0, -6.0),
        (0.0, 8.0),
        (0.0, -21.0),
        (-21.0, 8.0),
        (22.0, 8.0),
        (-16.0, 20.0),
        (14.0, 20.0),
        (-10.0, -9.0),
        (10.0, -9.0),
        (-9.0, 5.0),
        (9.0, 5.0),
    ];
    // The vault is always lit: it is where the dead come back.
    let vault = [(-4.0, -20.0), (4.0, -20.0)].map(|(x, z)| Light {
        pos: Vec3::new(x, 3.6, z),
        warm: true,
    });
    arena.lights = lamps
        .iter()
        .take(powered.min(lamps.len()))
        .map(|&(x, z)| Light {
            pos: Vec3::new(x, 4.2, z),
            warm: true,
        })
        .collect();
    // A lantern over each station, so that they can be found across the hall.
    let lit = Station::ALL.into_iter().filter(|&s| s != Station::Gate);
    arena.lights.extend(vault);
    arena.lights.extend(lit.map(|station| Light {
        pos: station.pos() + Vec3::Y * 3.0,
        warm: true,
    }));
    // The great hall's side walls.
    arena.torches = [-12.0, -6.0, 0.0, 6.0]
        .into_iter()
        .flat_map(|z| {
            [(-13.9, Vec3::X), (13.9, Vec3::NEG_X)].map(|(x, normal)| Torch {
                pos: Vec3::new(x, 3.4, z),
                normal,
            })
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
    /// A mission is marked, so the slipgate stands open to it.
    pub gate_open: bool,
    /// How far a newcomer's first minutes have got, until they are over.
    pub arrival: Option<crate::garrison::Arrival>,
    pub war: crate::story::War,
}

/// Whether a spot is inside the opening of a gate at `gate`.
pub fn through_gate(gate: Vec3, at: Vec3) -> bool {
    let off = at - gate;
    off.x.abs() < 1.8 && off.z.abs() < 0.7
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
    let Some(base) = base else {
        return;
    };
    player.vitals.health = crate::tuning::player::HEALTH;
    // Whoever comes through the gate is fair game anywhere.
    let surge = base.arrival == Some(crate::garrison::Arrival::Surge);
    player.arsenal.holstered = !surge && !on_range(player.pos);
    for mut enemy in &mut dummies {
        if enemy.health < enemy.max_health * 0.5 {
            enemy.health = enemy.max_health;
        }
    }
    if input.pressed(|b| b.interact)
        && base.arrival.is_none()
        && let Some(station) = in_reach(player.pos)
    {
        events.write(SimEvent::StationUsed(station));
    }
    if base.gate_open && through_gate(Station::Gate.pos(), player.pos) {
        events.write(SimEvent::GateEntered);
    }
}
