//! Arena modules: solid blocks, doors and the points the director uses.

pub mod grid;
pub mod layout;
pub mod templates;
pub mod tiles;

use bevy::{
    prelude::*,
    shape::{Aabb3d, RayCast3d},
};

use crate::{
    enemy::Body, events::SimEvent, nav::NavField, player::Player, tuning::player::STEP_HEIGHT,
};

use self::grid::Grid;
pub use self::layout::{Placed, RoomKind};
use self::tiles::Tile;

const WALL_HEIGHT: f32 = 7.0;
/// How close the player comes before an unlocked door opens.
const DOOR_REACH: f32 = 3.0;
const CLOSET_REACH: f32 = 7.0;
/// Metres a second a lift travels.
const LIFT_SPEED: f32 = 2.5;

/// What a solid block is, which decides how it looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    Wall,
    Pillar,
    Crate,
    Platform,
    /// A walkway with open air beneath it.
    Deck,
    /// Solid, but drawn by whatever stands there.
    Unseen,
}

/// One solid box of level geometry.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub min: Vec3,
    pub max: Vec3,
    pub kind: BlockKind,
}

impl Block {
    /// A block standing on the floor, given its ground centre and size.
    pub fn new(kind: BlockKind, x: f32, z: f32, width: f32, height: f32, depth: f32) -> Self {
        Self {
            min: Vec3::new(x - width / 2.0, 0.0, z - depth / 2.0),
            max: Vec3::new(x + width / 2.0, height, z + depth / 2.0),
            kind,
        }
    }

    /// The block's bounds for ray and overlap tests.
    pub fn aabb(&self) -> Aabb3d {
        Aabb3d {
            min: self.min.into(),
            max: self.max.into(),
        }
    }
}

/// A block that can get out of the way.
#[derive(Clone, Copy, Debug)]
pub struct Door {
    pub block: Block,
    /// Whether it is opening or open, as opposed to closing or shut.
    pub open: bool,
    /// How far it has sunk into the floor, from 0 shut to 1 clear.
    pub lift: f32,
    /// Stays shut when the player walks up to it.
    pub locked: bool,
    /// Locked until the key is found, whatever else happens.
    pub keyed: bool,
    /// The room it closes off.
    pub room: usize,
    /// A panel hiding monsters, which slides away when the player comes this
    /// close to the spot it guards.
    pub closet: Option<Vec3>,
}

/// A platform that carries the player between two heights.
#[derive(Clone, Copy, Debug)]
pub struct Lift {
    /// Where it is now; its top is what is stood on.
    pub block: Block,
    pub bottom: f32,
    pub top: f32,
    /// The height it is making for.
    pub goal: f32,
    /// Whether the player was on it last tick.
    pub ridden: bool,
}

/// A lamp baked into the level.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub pos: Vec3,
    pub warm: bool,
}

/// A torch on a wall, facing into the room.
#[derive(Clone, Copy, Debug)]
pub struct Torch {
    pub pos: Vec3,
    pub normal: Vec3,
}

/// The layout of the module being fought in.
#[derive(Resource, Clone, Debug)]
pub struct Arena {
    pub name: &'static str,
    /// Tells one layout from another, so that it is only built once.
    pub id: u64,
    /// Ground corners of the floor inside the outer walls.
    pub min: Vec2,
    pub max: Vec2,
    /// Fixed geometry; [`Arena::new`] indexes it, so it is not edited later.
    pub blocks: Vec<Block>,
    pub doors: Vec<Door>,
    grid: Grid,
    pub player_start: Vec3,
    /// Spawn points of each wave; the last set is an ambush from behind.
    pub gates: [Vec<Vec3>; 3],
    pub anchor_posts: Vec<Vec3>,
    /// The override terminal that advances to the next sector.
    pub terminal: Vec3,
    pub vents: Vec<Vec3>,
    /// Where explosive barrels stand at the start of a sector.
    pub barrels: Vec<Vec3>,
    /// Slag pools as centre and half extents on the ground plane.
    pub pools: Vec<(Vec3, Vec2)>,
    pub torches: Vec<Torch>,
    pub lights: Vec<Light>,
    /// The tiles the level was built from, by row.
    pub map: Vec<Vec<Tile>>,
    /// Rooms of a generated level; the hand-made arenas have none.
    pub rooms: Vec<Placed>,
    /// The room a key lies in, when a way on is locked.
    pub key_room: Option<usize>,
    pub lifts: Vec<Lift>,
    /// Plates that throw whoever steps on them into the air.
    pub pads: Vec<Vec3>,
}

/// Seconds a door takes to open or close.
pub const DOOR_SECONDS: f32 = 0.8;

impl Door {
    /// Solid until it is all the way down.
    pub fn solid(&self) -> bool {
        self.lift < 1.0
    }
}

/// Slides doors toward where they are wanted. One will not start to close on
/// someone standing in it.
fn slide_doors(
    player: &Player,
    enemies: &Query<&Body>,
    doors: &mut [Door],
    events: &mut MessageWriter<SimEvent>,
) -> bool {
    let mut changed = false;
    for door in doors {
        let goal = f32::from(u8::from(door.open));
        if door.lift == goal {
            continue;
        }
        let (min, max) = (door.block.min.xz(), door.block.max.xz());
        let inside = |at: Vec3, radius: f32| {
            at.xz().cmpgt(min - radius).all() && at.xz().cmplt(max + radius).all()
        };
        if !door.open
            && door.lift >= 1.0
            && (inside(player.pos, crate::tuning::player::RADIUS)
                || enemies.iter().any(|b| inside(b.pos, b.radius)))
        {
            continue;
        }
        let centre = (door.block.min + door.block.max) / 2.0;
        if door.lift >= 1.0 || door.lift <= 0.0 {
            events.write(SimEvent::DoorMoved { pos: centre });
        }
        let was = door.solid();
        let step = crate::tuning::DT / DOOR_SECONDS;
        door.lift = if door.open {
            (door.lift + step).min(1.0)
        } else {
            (door.lift - step).max(0.0)
        };
        if door.lift == goal {
            events.write(SimEvent::DoorStopped { pos: centre });
        }
        changed |= was != door.solid();
    }
    changed
}

/// Opens unlocked doors for whoever walks up to them; they stay open.
pub fn open_doors(
    player: Res<Player>,
    enemies: Query<&Body>,
    mut arena: ResMut<Arena>,
    mut nav: ResMut<NavField>,
    mut events: MessageWriter<SimEvent>,
) {
    let near = |door: &Door| {
        // Measured to the nearest part of the doorway, however wide it is.
        let reached = |at: Vec3| {
            let closest = at.xz().clamp(door.block.min.xz(), door.block.max.xz());
            closest.distance(at.xz()) < DOOR_REACH - 1.0
        };
        if let Some(spot) = door.closet {
            return !door.open && spot.distance(player.pos) < CLOSET_REACH;
        }
        !door.open
            && !door.locked
            && (reached(player.pos) || enemies.iter().any(|b| reached(b.pos)))
    };
    // Read first, so that the level is only marked changed when a door moves.
    let moving = |d: &Door| d.lift != f32::from(u8::from(d.open));
    if !arena.doors.iter().any(|d| near(d) || moving(d)) {
        return;
    }
    for door in &mut arena.doors {
        if near(door) {
            door.open = true;
        }
    }
    if slide_doors(&player, &enemies, &mut arena.doors, &mut events) {
        nav.refresh(&arena);
    }
}

/// Whether a player standing this high calls a lift to one of its ends. The
/// lower end is a lip above the floor it is called from.
fn calls(height: f32, end: f32) -> bool {
    (height - end).abs() < 0.35
}

/// Runs the lifts: one sets off when stepped on, and comes to meet a player
/// waiting at its other end.
pub fn work_lifts(
    mut player: ResMut<Player>,
    mut arena: ResMut<Arena>,
    mut events: MessageWriter<SimEvent>,
) {
    if arena.lifts.is_empty() {
        return;
    }
    let step = LIFT_SPEED * crate::tuning::DT;
    for i in 0..arena.lifts.len() {
        let mut lift = arena.lifts[i];
        let before = (lift.goal, lift.ridden, lift.block.max.y);
        let (min, max) = (lift.block.min.xz(), lift.block.max.xz());
        let at = player.pos.xz();
        let on = at.cmpge(min).all()
            && at.cmple(max).all()
            && (player.pos.y - lift.block.max.y).abs() < 0.3;
        let resting = lift.block.max.y == lift.goal;
        if on && !lift.ridden && resting {
            lift.goal = if lift.goal == lift.top {
                lift.bottom
            } else {
                lift.top
            };
        } else if !on && resting && at.distance((min + max) / 2.0) < 4.0 {
            // Called to whichever end the player stands at.
            for end in [lift.bottom, lift.top] {
                if calls(player.pos.y, end) {
                    lift.goal = end;
                }
            }
        }
        lift.ridden = on;
        let height = lift.block.max.y;
        if height != lift.goal {
            let centre = (lift.block.min + lift.block.max) / 2.0;
            if resting || height == lift.bottom || height == lift.top {
                events.write(SimEvent::DoorMoved { pos: centre });
            }
            let next = height + (lift.goal - height).clamp(-step, step);
            lift.block.max.y = next;
            if on {
                player.pos.y = next;
            }
            if next == lift.goal {
                events.write(SimEvent::DoorStopped { pos: centre });
            }
        }
        // A lift at rest must not mark the level changed.
        if (lift.goal, lift.ridden, lift.block.max.y) != before {
            arena.lifts[i] = lift;
        }
    }
}

pub const LAYOUTS: u32 = 3;

impl Arena {
    /// A bare level drawn from a map of marks, with no spawn points or props.
    pub fn new(name: &'static str, id: u64, map: &[&str]) -> Self {
        Self::from_tiles(name, id, tiles::parse(map))
    }

    /// A bare level built from tiles.
    pub fn from_tiles(name: &'static str, id: u64, map: Vec<Vec<Tile>>) -> Self {
        let blocks = tiles::blocks(&map);
        let size = Vec2::new(map.first().map_or(0, Vec::len) as f32, map.len() as f32);
        // The outermost ring of tiles is wall.
        let half = (size / 2.0 - Vec2::ONE) * tiles::TILE;
        Self {
            name,
            id,
            min: -half,
            max: half,
            grid: Grid::new(&blocks),
            blocks,
            doors: Vec::new(),
            player_start: Vec3::ZERO,
            gates: default(),
            anchor_posts: Vec::new(),
            terminal: Vec3::ZERO,
            vents: Vec::new(),
            barrels: Vec::new(),
            pools: tiles::pools(&map),
            torches: Vec::new(),
            lights: Vec::new(),
            map,
            rooms: Vec::new(),
            key_room: None,
            lifts: Vec::new(),
            pads: Vec::new(),
        }
    }

    /// Whether the closet holding this spot has been opened.
    pub fn closet_open(&self, at: Vec3) -> bool {
        self.doors
            .iter()
            .any(|d| d.open && d.closet.is_some_and(|s| s.distance(at) < 3.0))
    }

    /// Slides away the panel guarding `spot`.
    pub fn open_closet(&mut self, spot: Vec3) {
        for door in &mut self.doors {
            if door.closet == Some(spot) {
                door.open = true;
            }
        }
    }

    /// The tile under a point.
    pub fn tile(&self, at: Vec3) -> Tile {
        let low = self.min - Vec2::splat(tiles::TILE);
        let cell = ((at.xz() - low) / tiles::TILE).floor().max(Vec2::ZERO);
        self.map
            .get(cell.y as usize)
            .and_then(|row| row.get(cell.x as usize))
            .copied()
            .unwrap_or(Tile::ROCK)
    }

    /// The module used by a sector (sectors start at 1).
    pub fn for_sector(sector: u32) -> Self {
        let layout = sector.saturating_sub(1) % LAYOUTS;
        let barrels: &[(f32, f32)];
        let (name, map) = match layout {
            0 => {
                barrels = &[
                    (-5.0, -10.0),
                    (5.5, -10.5),
                    (11.0, 1.0),
                    (-11.5, 1.5),
                    (3.0, 3.5),
                ];
                ("RELAY HALL", templates::RELAY_HALL)
            }
            1 => {
                barrels = &[
                    (-3.5, -6.0),
                    (3.5, -6.0),
                    (-12.0, 9.0),
                    (12.0, 9.0),
                    (0.0, -10.0),
                ];
                ("FURNACE LANES", templates::FURNACE_LANES)
            }
            _ => {
                barrels = &[(-8.0, -9.0), (8.0, -9.0), (-9.0, 4.0), (9.0, 4.0)];
                ("GANTRY CORE", templates::GANTRY_CORE)
            }
        };

        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let mut arena = Self::new(name, u64::from(layout), map);
        arena.player_start = at(0.0, 16.0);
        arena.gates = [
            vec![
                at(-10.0, -17.0),
                at(10.0, -17.0),
                at(-4.0, -13.0),
                at(4.0, -13.0),
            ],
            vec![
                at(-17.0, -4.0),
                at(17.0, -6.0),
                at(-17.0, 6.0),
                at(17.0, 8.0),
            ],
            vec![
                at(-10.0, 17.0),
                at(10.0, 17.0),
                at(-17.5, -17.0),
                at(17.5, -17.0),
            ],
        ];
        arena.anchor_posts = vec![at(0.0, -11.0), at(12.0, 0.0), at(-12.0, 0.0)];
        arena.terminal = at(0.0, -18.8);
        arena.vents = vec![at(-4.0, 4.0), at(10.0, -4.0), at(-10.0, -15.0)];
        arena.barrels = barrels.iter().map(|&(x, z)| at(x, z)).collect();
        arena.torches = [-13.0, -5.0, 5.0, 13.0]
            .iter()
            .flat_map(|&v| {
                let (low, high) = (arena.min + 0.25, arena.max - 0.25);
                [
                    (Vec3::new(v, 3.0, low.y), Vec3::Z),
                    (Vec3::new(v, 3.0, high.y), Vec3::NEG_Z),
                    (Vec3::new(low.x, 3.0, v), Vec3::X),
                    (Vec3::new(high.x, 3.0, v), Vec3::NEG_X),
                ]
            })
            .map(|(pos, normal)| Torch { pos, normal })
            .collect();
        arena.lights = [
            (-12.0, -12.0, true),
            (11.0, -10.0, false),
            (-11.0, 7.0, false),
            (12.0, 9.0, true),
            (0.0, 0.0, true),
            (0.0, 15.0, false),
        ]
        .into_iter()
        .map(|(x, z, warm)| Light {
            pos: Vec3::new(x, 5.8, z),
            warm,
        })
        .collect();
        arena
    }

    /// Adds fixed blocks that the tile map cannot describe.
    pub fn add_blocks(&mut self, blocks: impl IntoIterator<Item = Block>) {
        self.blocks.extend(blocks);
        self.grid = Grid::new(&self.blocks);
    }

    /// Everything solid that may touch a rectangle of ground: fixed blocks and
    /// shut doors. A block can be returned more than once.
    pub fn solids(&self, min: Vec2, max: Vec2) -> impl Iterator<Item = &Block> {
        self.fixed(min, max)
            .chain(self.doors.iter().filter(|d| d.solid()).map(|d| &d.block))
            .chain(self.lifts.iter().map(|l| &l.block))
    }

    /// The fixed blocks that may touch a rectangle of ground.
    pub fn fixed(&self, min: Vec2, max: Vec2) -> impl Iterator<Item = &Block> {
        self.grid.near(min, max).map(|index| &self.blocks[index])
    }

    /// Height of the fixed geometry over a point, walls included.
    pub fn height_at(&self, at: Vec2) -> f32 {
        self.grid
            .near(at, at)
            .map(|index| &self.blocks[index])
            .filter(|b| b.kind != BlockKind::Deck)
            .filter(|b| at.cmpge(b.min.xz()).all() && at.cmple(b.max.xz()).all())
            .fold(0.0, |top, b| top.max(b.max.y))
    }

    /// The surface a body at `pos` stands on or would fall to.
    pub fn floor_at(&self, pos: Vec3) -> f32 {
        let at = pos.xz();
        self.solids(at, at)
            .filter(|b| at.cmpge(b.min.xz()).all() && at.cmple(b.max.xz()).all())
            .map(|b| b.max.y)
            .filter(|&top| top <= pos.y + STEP_HEIGHT)
            .fold(0.0, f32::max)
    }

    /// Distance to the first block or the floor along a ray.
    pub fn raycast(&self, origin: Vec3, dir: Dir3, max: f32) -> Option<f32> {
        let ray = RayCast3d::new(origin, dir, max);
        let floor = (dir.y < 0.0)
            .then(|| -origin.y / dir.y)
            .filter(|d| (0.0..=max).contains(d));
        let end = (origin + *dir * max).xz();
        self.solids(origin.xz().min(end), origin.xz().max(end))
            .filter_map(|b| ray.aabb_intersection_at(&b.aabb()))
            .chain(floor)
            .min_by(f32::total_cmp)
    }

    /// Like [`Arena::raycast`], with the normal of the surface that was struck.
    pub fn surface(&self, origin: Vec3, dir: Dir3, max: f32) -> Option<(f32, Vec3)> {
        let distance = self.raycast(origin, dir, max)?;
        let point = origin + *dir * distance;
        let mut best = (point.y.abs(), Vec3::Y);
        for block in self.solids(point.xz() - 0.01, point.xz() + 0.01) {
            let grown = |v: Vec3, lo: Vec3, hi: Vec3| {
                v.cmpge(lo - Vec3::splat(0.01)).all() && v.cmple(hi + Vec3::splat(0.01)).all()
            };
            if !grown(point, block.min, block.max) {
                continue;
            }
            for (gap, normal) in [
                ((point.x - block.min.x).abs(), Vec3::NEG_X),
                ((point.x - block.max.x).abs(), Vec3::X),
                ((point.y - block.max.y).abs(), Vec3::Y),
                ((point.z - block.min.z).abs(), Vec3::NEG_Z),
                ((point.z - block.max.z).abs(), Vec3::Z),
            ] {
                if gap < best.0 {
                    best = (gap, normal);
                }
            }
        }
        Some((distance, best.1))
    }

    /// How deep in water a body with its feet here stands.
    pub fn water_depth(&self, at: Vec3) -> f32 {
        self.tile(at)
            .water
            .map_or(0.0, |surface| (surface - at.y).max(0.0))
    }

    /// Whether a point on the ground lies in a slag pool.
    pub fn in_slag(&self, at: Vec3) -> bool {
        self.pools.iter().any(|(centre, half)| {
            (at.y - centre.y).abs() < 0.15
                && (at.x - centre.x).abs() < half.x
                && (at.z - centre.z).abs() < half.y
        })
    }

    /// Whether nothing solid lies between two points.
    pub fn line_of_sight(&self, from: Vec3, to: Vec3) -> bool {
        let delta = to - from;
        let Ok((dir, length)) = Dir3::new_and_length(delta) else {
            return true;
        };
        self.raycast(from, dir, length).is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No layout places a spawn point inside geometry.
    #[test]
    fn spawn_points_are_clear_of_blocks() {
        for sector in 1..=LAYOUTS {
            let arena = Arena::for_sector(sector);
            let points = arena
                .gates
                .iter()
                .flatten()
                .chain(&arena.anchor_posts)
                .chain(&arena.barrels)
                .chain([&arena.player_start]);
            for p in points {
                let inside = arena.blocks.iter().any(|b| {
                    b.max.y > 0.5
                        && p.x > b.min.x
                        && p.x < b.max.x
                        && p.z > b.min.z
                        && p.z < b.max.z
                });
                assert!(!inside, "{} blocks {p}", arena.name);
            }
        }
    }

    /// The floor spans 40 m between the walls, as the shared points assume.
    #[test]
    fn arenas_keep_their_size() {
        for sector in 1..=LAYOUTS {
            let arena = Arena::for_sector(sector);
            assert_eq!(
                (arena.min, arena.max),
                (Vec2::splat(-20.0), Vec2::splat(20.0))
            );
        }
    }

    /// A lift is called from the floor below it, however high the room lies.
    #[test]
    fn lifts_are_called_from_any_floor() {
        for level in 0..=28 {
            let floor = level as f32 * tiles::STEP;
            assert!(calls(floor, floor + 0.3), "level {level}");
        }
    }

    /// A shut door stops rays and an open one does not.
    #[test]
    fn a_shut_door_blocks_sight() {
        let mut arena = Arena::new("TEST", 0, &["#####", "#...#", "#####"]);
        arena.doors.push(Door {
            closet: None,
            block: Block::new(BlockKind::Wall, 0.0, 0.0, 2.0, WALL_HEIGHT, 2.0),
            open: false,
            lift: 0.0,
            locked: false,
            keyed: false,
            room: 0,
        });
        let (from, to) = (Vec3::new(-2.0, 1.0, 0.0), Vec3::new(2.0, 1.0, 0.0));
        assert!(!arena.line_of_sight(from, to));
        arena.doors[0].open = true;
        arena.doors[0].lift = 1.0;
        assert!(arena.line_of_sight(from, to));
    }
}
