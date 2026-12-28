//! Grows a mission level from a seed.
//!
//! Huge halls and the chambers round them are set down one after another, each
//! opening onto an earlier one through a short, wide way that may climb. A main way leads from the
//! start to the exit, side rooms branch off it and a few extra passages close
//! loops. Only then is each room furnished: ledges with stairs up to them,
//! stepped daises, slag pits with a way over, columns and crates.

use std::collections::VecDeque;

use bevy::prelude::*;
use fastrand::Rng;

use super::{
    Arena, Block, BlockKind, Door, Lift, Light, Torch,
    tiles::{STEP, TILE, Tile},
};
use crate::physics::collides;
use crate::region::Region;
use crate::seed::stream;

/// Tiles across and down the space a level grows in.
const SPAN: i32 = 170;
/// Floors lie no lower than this many steps, so that there is room to dig.
const LOW_LEVEL: i32 = 6;
/// And no higher than this.
const TOP_LEVEL: i32 = 28;
/// Metres from a passage floor to its roof.
const PASSAGE_HEIGHT: f32 = 4.8;
/// Extra passages that close loops, at most.
const LOOPS: usize = 8;
/// Loops a level must end up with, so that there is always another way round.
const LEAST_LOOPS: usize = 3;
/// Ways out of anything smaller than a hall, so that none is a plain crossroads.
const WAYS_OUT: usize = 3;

/// What a room is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoomKind {
    Small,
    Medium,
    Large,
    Objective,
    Vertical,
    Treasure,
}

/// One placed room.
#[derive(Clone, Debug)]
pub struct Placed {
    pub name: &'static str,
    pub kind: RoomKind,
    /// Ground corners of the space inside the outer walls.
    pub min: Vec2,
    pub max: Vec2,
    /// Height of the main floor.
    pub floor: f32,
    /// Height of the roof.
    pub ceil: f32,
    /// Where monsters hide behind a sliding panel.
    pub closet: Option<Vec3>,
    /// Rooms passed through from the start.
    pub depth: u32,
    /// Whether it lies on the way from the start to the exit.
    pub main: bool,
    pub spawns: Vec<Vec3>,
    pub posts: Vec<Vec3>,
    /// High ground for those that shoot.
    pub perches: Vec<Vec3>,
    /// Spots under water, to lie in wait.
    pub pools: Vec<Vec3>,
    pub props: Vec<Vec3>,
    pub objective: Vec3,
    pub neighbours: Vec<usize>,
}

impl Placed {
    pub fn center(&self) -> Vec3 {
        let c = (self.min + self.max) / 2.0;
        Vec3::new(c.x, self.floor, c.y)
    }

    /// Whether a point is at least `inset` inside the walls.
    pub fn contains(&self, at: Vec3, inset: f32) -> bool {
        at.x > self.min.x + inset
            && at.x < self.max.x - inset
            && at.z > self.min.y + inset
            && at.z < self.max.y - inset
    }
}

/// How big a mission is.
#[derive(Clone, Copy, Debug)]
pub struct Size {
    pub main: usize,
    pub side: usize,
}

impl Default for Size {
    fn default() -> Self {
        Self { main: 10, side: 8 }
    }
}

/// The outline of a room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    /// Corners cut off at a slant.
    Octagon,
    /// Four arms about a wide middle.
    Cross,
    /// Round, as near as tiles allow.
    Round,
    /// Corners bitten out unevenly.
    Broken,
    /// Walls broken by buttresses.
    Buttressed,
}

const SHAPES: [Shape; 5] = [
    Shape::Octagon,
    Shape::Cross,
    Shape::Round,
    Shape::Broken,
    Shape::Buttressed,
];

/// The floor of a room, in tiles from its low corner.
struct Outline {
    wide: i32,
    deep: i32,
    floor: Vec<bool>,
}

impl Outline {
    fn has(&self, x: i32, y: i32) -> bool {
        (0..self.wide).contains(&x)
            && (0..self.deep).contains(&y)
            && self.floor[(y * self.wide + x) as usize]
    }

    /// Cuts a shape out of a rectangle. The middle four or five tiles of every
    /// side are always kept, so that a passage can meet them.
    fn cut(rng: &mut Rng, shape: Shape, wide: i32, deep: i32) -> Self {
        let cut = (wide.min(deep) / 4).max(2);
        let bites: [(i32, i32); 4] = std::array::from_fn(|_| {
            (
                rng.i32(0..=(wide / 2 - 3).max(0)),
                rng.i32(0..=(deep / 2 - 3).max(0)),
            )
        });
        let mut floor = vec![false; (wide * deep) as usize];
        for y in 0..deep {
            for x in 0..wide {
                // Distance in from the nearest corner.
                let (i, j) = (x.min(wide - 1 - x), y.min(deep - 1 - y));
                let corner = usize::from(x * 2 >= wide) + 2 * usize::from(y * 2 >= deep);
                let middle = (x * 2 - (wide - 1)).abs() <= 4 || (y * 2 - (deep - 1)).abs() <= 4;
                let keep = match shape {
                    Shape::Octagon => i + j >= cut,
                    Shape::Cross => middle || i >= cut || j >= cut,
                    Shape::Round => {
                        let at = Vec2::new(
                            (x * 2 - (wide - 1)) as f32 / wide as f32,
                            (y * 2 - (deep - 1)) as f32 / deep as f32,
                        );
                        middle || at.length() <= 1.04
                    }
                    Shape::Broken => middle || i >= bites[corner].0 || j >= bites[corner].1,
                    Shape::Buttressed => middle || (i > 0 && j > 0) || (i + j) % 3 == 1,
                };
                floor[(y * wide + x) as usize] = keep;
            }
        }
        Self { wide, deep, floor }
    }
}

impl Site {
    /// Whether it has as many ways out as it may have.
    fn crowded(&self) -> bool {
        self.kind != RoomKind::Large && self.used.iter().filter(|&&u| u).count() >= WAYS_OUT
    }
}

/// A room on the grid before the level is drawn.
struct Site {
    at: IVec2,
    outline: Outline,
    /// Floor height in steps.
    level: i32,
    /// Metres from floor to roof.
    height: f32,
    kind: RoomKind,
    main: bool,
    /// Sides that already have a passage.
    used: [bool; 4],
    /// The room it was grown from.
    parent: usize,
}

const SIDES: [IVec2; 4] = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y];

/// One tile of a passage and the floor it has.
type Run = Vec<(IVec2, i32, Option<(i8, i8)>)>;

struct Passage {
    ends: (usize, usize),
    tiles: Run,
    /// The strip of tiles at each end, where the doors go.
    doors: [Vec<IVec2>; 2],
}

/// A passage worked out but for the floor it has to climb to.
struct Route {
    /// Straight stretches, each a list of strips across the passage.
    legs: [Vec<Vec<IVec2>>; 3],
}

impl Route {
    fn tiles(&self) -> impl Iterator<Item = IVec2> + '_ {
        self.legs.iter().flatten().flatten().copied()
    }

    /// Whether it runs from door to door without a corner.
    fn straight(&self) -> bool {
        self.legs[0].is_empty() && self.legs[2].is_empty()
    }

    /// The leg with the most room for stairs, and the steps it can take.
    fn stairs(&self) -> (usize, i32) {
        let room = |leg: usize| {
            let strips = self.legs[leg].len() as i32;
            // The strips beside a door or a corner stay flat.
            if leg == 1 && !self.straight() {
                strips - 4
            } else {
                strips - 2
            }
        };
        let best = (0..3).max_by_key(|&leg| room(leg)).unwrap_or(0);
        // A stair tile climbs two steps.
        (best, room(best).max(0) * 2)
    }

    /// Lays the floor, climbing from one end to the other.
    fn lay(&self, from: i32, to: i32) -> Run {
        let (stair, _) = self.stairs();
        let rise = (to - from).abs();
        let flight = (rise + 1) / 2;
        let mut tiles = Run::new();
        for (leg, strips) in self.legs.iter().enumerate() {
            let flat = if leg < stair { from } else { to };
            let start = (strips.len() as i32 - flight) / 2;
            for (i, strip) in strips.iter().enumerate() {
                let (mut level, mut up) = (flat, None);
                if leg == stair {
                    let k = i as i32 - start;
                    level = if k < 0 { from } else { to };
                    if (0..flight).contains(&k) {
                        // Counted from the low end, whichever way that is.
                        let n = if to > from { k } else { flight - 1 - k };
                        level = from.min(to) + 2 * n;
                        let next = strips.get(i + 1).map_or(strip[0], |s| s[0]);
                        let go = (next - strip[0]) * (to - from).signum();
                        up = Some((go.x as i8, go.y as i8));
                    }
                }
                tiles.extend(strip.iter().map(|&at| (at, level, up)));
            }
        }
        tiles
    }
}

/// The level while it is being grown.
struct Grown {
    sites: Vec<Site>,
    passages: Vec<Passage>,
    /// What claims each tile: nothing, or one more than a room or passage.
    owner: Vec<u16>,
}

fn index(at: IVec2) -> usize {
    (at.y * SPAN + at.x) as usize
}

fn inside(at: IVec2) -> bool {
    at.cmpge(IVec2::splat(2)).all() && at.cmplt(IVec2::splat(SPAN - 2)).all()
}

/// Passage owners count on from this.
const PASSAGE_OWNER: u16 = 1000;

impl Grown {
    fn new() -> Self {
        Self {
            sites: Vec::new(),
            passages: Vec::new(),
            owner: vec![0; (SPAN * SPAN) as usize],
        }
    }

    /// Whether a room's rectangle would stand clear of everything.
    fn clear(&self, at: IVec2, wide: i32, deep: i32) -> bool {
        (-2..deep + 2).all(|y| {
            (-2..wide + 2).all(|x| {
                let here = at + IVec2::new(x, y);
                inside(here) && self.owner[index(here)] == 0
            })
        })
    }

    fn claim(&mut self, site: Site) -> usize {
        let id = self.sites.len();
        for y in 0..site.outline.deep {
            for x in 0..site.outline.wide {
                self.owner[index(site.at + IVec2::new(x, y))] = id as u16 + 1;
            }
        }
        self.sites.push(site);
        id
    }

    /// Finds the way from one side of a room to the facing side of another: out,
    /// across and in again.
    fn route(a: &Site, b: &Site, side: usize, width: i32) -> Option<Route> {
        let out = SIDES[side];
        let across = IVec2::new(out.y.abs(), out.x.abs());
        // Where the passage leaves one room and reaches the other.
        let mouth = |site: &Site, dir: IVec2| {
            let (wide, deep) = (site.outline.wide, site.outline.deep);
            let along = if dir.x != 0 { deep } else { wide };
            let edge = match (dir.x, dir.y) {
                (1, _) => IVec2::new(wide, 0),
                (-1, _) => IVec2::new(-1, 0),
                (_, 1) => IVec2::new(0, deep),
                _ => IVec2::new(0, -1),
            };
            site.at + edge + across * ((along - width) / 2)
        };
        let (start, end) = (mouth(a, out), mouth(b, -out));
        let gap = (end - start).dot(out) + 1;
        let shift = (end - start).dot(across);
        if gap < 2 {
            return None;
        }
        let strip = |at: IVec2| (0..width).map(|i| at + across * i).collect::<Vec<_>>();
        let mut legs: [Vec<Vec<IVec2>>; 3] = default();
        if shift == 0 {
            legs[1] = (0..gap).map(|i| strip(start + out * i)).collect();
            return Some(Route { legs });
        }
        if gap < width + 4 {
            return None;
        }
        let turn = (gap - width) / 2;
        legs[0] = (0..turn).map(|i| strip(start + out * i)).collect();
        let corner = start + out * turn;
        let (low, high) = (shift.min(0), shift.max(0) + width);
        legs[1] = (low..high)
            .map(|i| (0..width).map(|j| corner + across * i + out * j).collect())
            .collect();
        if shift < 0 {
            legs[1].reverse();
        }
        legs[2] = (turn + width..gap)
            .map(|i| strip(end - out * (gap - 1 - i)))
            .collect();
        Some(Route { legs })
    }

    /// Whether a passage touches nothing but the two rooms it joins.
    fn free(&self, route: &Route, a: usize, b: Option<usize>) -> bool {
        route.tiles().all(|at| {
            inside(at)
                && (-1..=1).all(|x| {
                    (-1..=1).all(|y| {
                        let owner = self.owner[index(at + IVec2::new(x, y))];
                        owner == 0
                            || owner == a as u16 + 1
                            || b.is_some_and(|b| owner == b as u16 + 1)
                    })
                })
        })
    }

    fn join(&mut self, a: usize, b: usize, side: usize, route: &Route) {
        let (from, to) = (self.sites[a].level, self.sites[b].level);
        let tiles = route.lay(from, to);
        let strips: Vec<&Vec<IVec2>> = route.legs.iter().flatten().collect();
        let doors = [strips[0].clone(), strips[strips.len() - 1].clone()];
        let owner = PASSAGE_OWNER + self.passages.len() as u16;
        for &(at, ..) in &tiles {
            self.owner[index(at)] = owner;
        }
        self.sites[a].used[side] = true;
        self.sites[b].used[(side + 2) % 4] = true;
        self.passages.push(Passage {
            ends: (a, b),
            tiles,
            doors,
        });
    }

    /// Sets down one more room, joined to an earlier one.
    fn sprout(&mut self, rng: &mut Rng, parent: usize, kind: RoomKind, main: bool) -> bool {
        let (wide, deep) = match kind {
            RoomKind::Small | RoomKind::Treasure => (rng.i32(9..=11), rng.i32(9..=11)),
            RoomKind::Large => (rng.i32(18..=26), rng.i32(18..=26)),
            _ => (rng.i32(11..=14), rng.i32(11..=14)),
        };
        let side = rng.usize(..4);
        let from = &self.sites[parent];
        if from.used[side] || from.crowded() {
            return false;
        }
        let out = SIDES[side];
        let across = IVec2::new(out.y.abs(), out.x.abs());
        let width = rng.i32(3..=4);
        let gap = rng.i32(4..=6);
        let shift = if gap >= width + 4 && rng.bool() {
            rng.i32(-9..=9)
        } else {
            0
        };
        let size = IVec2::new(wide, deep);
        let parent_size = IVec2::new(from.outline.wide, from.outline.deep);
        let middle = from.at * 2 + parent_size;
        let reach = (parent_size + size).dot(out.abs()) + 2 * gap;
        let at = (middle + out * reach + across * (2 * shift) - size) / 2;
        if !self.clear(at, wide, deep) {
            return false;
        }
        let shape = SHAPES[rng.usize(..SHAPES.len())];
        let outline = Outline::cut(rng, shape, wide, deep);
        let height = match kind {
            RoomKind::Large => rng.i32(16..=22),
            RoomKind::Vertical => rng.i32(11..=14),
            RoomKind::Small | RoomKind::Treasure => rng.i32(5..=7),
            _ => rng.i32(7..=9),
        } as f32;
        let mut site = Site {
            at,
            outline,
            level: 0,
            height,
            kind,
            main,
            used: [false; 4],
            parent,
        };
        let Some(route) = Self::route(from, &site, side, width) else {
            return false;
        };
        if !self.free(&route, parent, None) {
            return false;
        }
        // Climb or drop as far as the passage has room for, staying in bounds.
        let (_, steps) = route.stairs();
        let low = (from.level - steps).max(LOW_LEVEL);
        let high = (from.level + steps).min(TOP_LEVEL);
        // The main way climbs for a stretch, then descends, so that a level has
        // real height; side rooms go either way.
        let rising = if main {
            (self.sites.len() / 4).is_multiple_of(2)
        } else {
            rng.bool()
        };
        let far = if rising { high } else { low };
        site.level = if !main && rng.u32(..3) == 0 {
            rng.i32(low..=high)
        } else {
            far
        };
        let id = self.sites.len();
        self.claim(site);
        self.join(parent, id, side, &route);
        true
    }

    /// Whether a room can only be reached by way of another.
    fn behind(&self, mut room: usize, gate: usize) -> bool {
        while room != 0 {
            if room == gate {
                return true;
            }
            room = self.sites[room].parent;
        }
        false
    }

    /// Joins two rooms that happen to face each other, closing a loop.
    fn close(&mut self, a: usize, b: usize) -> bool {
        let joined = self
            .passages
            .iter()
            .any(|p| p.ends == (a, b) || p.ends == (b, a));
        if joined {
            return false;
        }
        for side in 0..4 {
            let (from, to) = (&self.sites[a], &self.sites[b]);
            if from.used[side] || to.used[(side + 2) % 4] || from.crowded() || to.crowded() {
                continue;
            }
            let Some(route) = Self::route(from, to, side, 3) else {
                continue;
            };
            let long = route.tiles().count() > 60;
            let steep = (from.level - to.level).abs() > route.stairs().1;
            if long || steep || !self.free(&route, a, Some(b)) {
                continue;
            }
            self.join(a, b, side, &route);
            return true;
        }
        false
    }
}

/// The first room of the main way that lies beyond the locked door.
fn gate(size: Size) -> Option<usize> {
    (size.main >= 7).then_some(size.main / 2)
}

/// Grows the rooms and passages, starting over until they all fit.
fn grow(rng: &mut Rng, size: Size) -> Grown {
    use RoomKind::{Large, Medium, Objective, Small, Treasure, Vertical};
    loop {
        let mut grown = Grown::new();
        let wide = rng.i32(8..=10);
        let outline = Outline::cut(rng, Shape::Octagon, wide, wide);
        grown.claim(Site {
            at: IVec2::new(rng.i32(40..SPAN - 50), rng.i32(40..SPAN - 50)),
            outline,
            level: rng.i32(LOW_LEVEL..=LOW_LEVEL + 4),
            height: 6.0,
            kind: Small,
            main: true,
            used: [false; 4],
            parent: 0,
        });
        let exit = size.main - 1;
        for i in 1..size.main {
            let kind = if i == exit {
                Small
            } else if i % 3 == 1 {
                Large
            } else {
                [Medium, Objective, Vertical][rng.usize(..3)]
            };
            if !(0..80).any(|_| grown.sprout(rng, i - 1, kind, true)) {
                break;
            }
        }
        if grown.sites.len() < size.main {
            continue;
        }
        for _ in 0..size.side * 80 {
            if grown.sites.len() == size.main + size.side {
                break;
            }
            // Nothing branches off the exit.
            let parent = rng.usize(..grown.sites.len());
            if parent == exit {
                continue;
            }
            let side = grown.sites.len() - size.main;
            let kind = [Treasure, Medium, Small, Objective, Vertical, Medium][side % 6];
            grown.sprout(rng, parent, kind, false);
        }
        if grown.sites.len() < size.main + size.side {
            continue;
        }
        let mut pairs: Vec<(usize, usize)> = (0..grown.sites.len())
            .flat_map(|a| (a + 1..grown.sites.len()).map(move |b| (a, b)))
            // No loop may lead round the locked way.
            .filter(|&(a, b)| {
                a != exit
                    && b != exit
                    && gate(size).is_none_or(|g| grown.behind(a, g) == grown.behind(b, g))
            })
            .collect();
        rng.shuffle(&mut pairs);
        let mut loops = 0;
        for (a, b) in pairs {
            if loops == LOOPS {
                break;
            }
            loops += usize::from(grown.close(a, b));
        }
        if loops < LEAST_LOOPS && size.main + size.side > 10 {
            continue;
        }
        return grown;
    }
}

/// The names rooms of each kind go by in a region.
fn names(region: Region, kind: RoomKind) -> &'static [&'static str] {
    use RoomKind::*;
    match (region, kind) {
        (Region::Foundry, Small) => &["SCALE HOUSE", "TOOL CRIB", "COKE STORE"],
        (Region::Foundry, Medium) => &["MOULD FLOOR", "ROLLING MILL", "ASH YARD"],
        (Region::Foundry, Large) => &["GREAT FURNACE", "CASTING HALL", "BLAST COURT"],
        (Region::Foundry, Objective) => &["DYNAMO VAULT", "CRUCIBLE DECK"],
        (Region::Foundry, Vertical) => &["CHARGING GALLERY", "STACK WELL"],
        (Region::Foundry, Treasure) => &["PAY OFFICE", "ASSAY ROOM"],
        (Region::Pumpworks, Small) => &["VALVE CLOSET", "SUMP HEAD", "GAUGE ROOM"],
        (Region::Pumpworks, Medium) => &["FILTER BEDS", "PIPE CHAPEL", "DRAIN CROSS"],
        (Region::Pumpworks, Large) => &["SETTLING TANK", "PUMP HALL", "FLOOD BASIN"],
        (Region::Pumpworks, Objective) => &["MAIN VALVE", "TURBINE PIT"],
        (Region::Pumpworks, Vertical) => &["INTAKE SHAFT", "CATWALKS"],
        (Region::Pumpworks, Treasure) => &["DIVERS' LOCKER", "DRY STORE"],
        (Region::ColdStore, Small) => &["AIRLOCK", "SALT ROOM", "HOOK SHED"],
        (Region::ColdStore, Medium) => &["CUTTING FLOOR", "BRINE ROW", "RACK AISLE"],
        (Region::ColdStore, Large) => &["HANGING HALL", "ICE HOUSE", "LOADING DOCK"],
        (Region::ColdStore, Objective) => &["COMPRESSOR DECK", "THE BLOCK"],
        (Region::ColdStore, Vertical) => &["HOIST TOWER", "HIGH RACKS"],
        (Region::ColdStore, Treasure) => &["FOREMAN'S CAGE", "BONDED STORE"],
        (Region::Undercroft, Small) => &["OSSUARY", "NICHE CELL", "STAIR FOOT"],
        (Region::Undercroft, Medium) => &["CLOISTER", "TOMB WALK", "PENANCE HALL"],
        (Region::Undercroft, Large) => &["NAVE", "DEEP COURT", "CHAPTER HOUSE"],
        (Region::Undercroft, Objective) => &["ALTAR ROOM", "RUNE DAIS"],
        (Region::Undercroft, Vertical) => &["BELL LOFT", "THE TIERS"],
        (Region::Undercroft, Treasure) => &["RELIQUARY", "TITHE VAULT"],
        (Region::Cathedral, Small) => &["VESTRY", "BELL ROPE ROOM", "CANDLE STORE"],
        (Region::Cathedral, Medium) => &["SIDE CHAPEL", "CHOIR WALK", "SCRIPTORIUM"],
        (Region::Cathedral, Large) => &["GREAT NAVE", "CROSSING", "CHAPTER COURT"],
        (Region::Cathedral, Objective) => &["HIGH ALTAR", "SANCTUARY"],
        (Region::Cathedral, Vertical) => &["BELL TOWER", "ORGAN LOFT"],
        (Region::Cathedral, Treasure) => &["TREASURY", "RELIC CELL"],
        (Region::AshFields, Small) => &["DUGOUT", "PUMP SHED", "SENTRY POST"],
        (Region::AshFields, Medium) => &["TRENCH LINE", "BURNT ORCHARD", "CART YARD"],
        (Region::AshFields, Large) => &["CRATER FIELD", "GUN PARK", "OPEN FLATS"],
        (Region::AshFields, Objective) => &["SIGNAL MOUND", "BATTERY"],
        (Region::AshFields, Vertical) => &["WATCH TOWER", "SLAG HEAP"],
        (Region::AshFields, Treasure) => &["BURIED CACHE", "QUARTER STORE"],
        (Region::Hospital, Small) => &["LINEN ROOM", "DISPENSARY", "WASH ROOM"],
        (Region::Hospital, Medium) => &["LONG WARD", "THEATRE HALL", "DAY ROOM"],
        (Region::Hospital, Large) => &["FEVER WARD", "INNER COURT", "DYING HALL"],
        (Region::Hospital, Objective) => &["OPERATING PIT", "STILL ROOM"],
        (Region::Hospital, Vertical) => &["STAIR WARD", "LIGHT WELL"],
        (Region::Hospital, Treasure) => &["MATRON'S SAFE", "MORGUE VAULT"],
    }
}

fn pick_name(
    rng: &mut Rng,
    region: Region,
    kind: RoomKind,
    used: &[Placed],
    stale: &[String],
) -> &'static str {
    let all = names(region, kind);
    let fresh: Vec<&str> = all
        .iter()
        .copied()
        .filter(|n| !used.iter().any(|r| r.name == *n) && !stale.iter().any(|s| s == n))
        .collect();
    if fresh.is_empty() {
        all[rng.usize(..all.len())]
    } else {
        fresh[rng.usize(..fresh.len())]
    }
}

/// How a room is furnished. Positions are relative to its low corner.
#[derive(Clone)]
struct Plot<'a> {
    site: &'a Site,
    tiles: Vec<Tile>,
    /// Tiles that must stay bare: doorways and the middle.
    keep: Vec<bool>,
    /// The row a gantry crosses the room along.
    gantry: Option<i32>,
    /// The low corner of a monster closet.
    closet: Option<IVec2>,
    /// Tiles of an upper floor and the stair to it, which nothing reshapes.
    upper: Vec<bool>,
    /// Walkways leaving an upper floor: the row and the columns spanned.
    bridges: Vec<(i32, i32, i32)>,
}

/// Steps up to a gantry deck.
const GANTRY_STEPS: i32 = 7;
/// Tiles an upper floor reaches out from its wall.
const TERRACE: i32 = 3;
/// Tiles a stair takes to reach an upper floor, two steps to each.
const FLIGHT: i32 = 4;
/// Tiles a closet covers across, walls and all.
const CLOSET_WIDE: i32 = 5;

impl Plot<'_> {
    /// Whether a rectangle is flat bare floor that nothing has claimed.
    fn bare(&self, at: IVec2, wide: i32, deep: i32) -> bool {
        (0..deep).all(|y| {
            (0..wide).all(|x| {
                self.cell(at.x + x, at.y + y).is_some_and(|i| {
                    let tile = self.tiles[i];
                    !self.keep[i]
                        && tile.solid.is_none_or(|k| k == BlockKind::Platform)
                        && !tile.slag
                        && tile.floor == self.base()
                })
            })
        })
    }

    fn hold(&mut self, at: IVec2, wide: i32, deep: i32) {
        for y in 0..deep {
            for x in 0..wide {
                if let Some(i) = self.cell(at.x + x, at.y + y) {
                    self.keep[i] = true;
                }
            }
        }
    }

    /// A walkway crossing the hall overhead, with stairs up to one end. The
    /// other end is served by a lift, and a jump pad lies beside it.
    fn gantry(&mut self, rng: &mut Rng) {
        let size = self.size();
        if size.x < 17 {
            return;
        }
        let first = [size.y / 4, size.y * 3 / 4 - 2];
        let start = rng.usize(..2);
        for row in [first[start], first[1 - start]] {
            if !self.bare(IVec2::new(2, row - 1), size.x - 4, 4) {
                continue;
            }
            for i in 0..GANTRY_STEPS {
                for y in row..row + 2 {
                    self.sink(2 + i, y, i + 1, false);
                }
            }
            self.hold(IVec2::new(2, row - 1), size.x - 4, 4);
            self.gantry = Some(row);
            return;
        }
    }

    /// A second storey: an upper floor against one end of the room, or both,
    /// with a stair to each and walkways leading out from them over the floor
    /// below.
    fn storeys(&mut self, rng: &mut Rng, both: bool) {
        let size = self.size();
        let reach = TERRACE + FLIGHT;
        // A narrow room has room for one upper floor only.
        let both = both && size.x > reach * 2;
        if size.x < reach + 3 || size.y < 8 || self.site.height < 5.5 {
            return;
        }
        let height = GANTRY_STEPS;
        // Rooms are cut and doored unevenly, so the stairs go where the upper
        // floors face one another over the most rows, and as far apart as
        // that allows.
        let mirrored = |end: usize, x: i32| if end == 0 { x } else { size.x - 1 - x };
        let run = |end: usize, row: i32| {
            let edge = mirrored(end, 0);
            let above = (0..row).rev().take_while(|&y| self.clear_end(edge, y));
            let below = (row..size.y).take_while(|&y| self.clear_end(edge, y));
            above.chain(below).collect::<Vec<i32>>()
        };
        let stairs = |end: usize| {
            let flight = mirrored(end, TERRACE).min(mirrored(end, reach - 1));
            let edge = mirrored(end, 0);
            (1..size.y - 2)
                .filter(|&row| {
                    self.bare(IVec2::new(flight, row), FLIGHT, 2)
                        && self.clear_end(edge, row)
                        && self.clear_end(edge, row + 1)
                })
                .collect::<Vec<i32>>()
        };
        let mut flights: Vec<i32> = Vec::new();
        if both {
            let mut best: Option<((i32, i32), i32, i32)> = None;
            let right = stairs(1);
            for a in stairs(0) {
                let left = run(0, a);
                for &b in &right {
                    let shared = run(1, b).iter().filter(|y| left.contains(y)).count() as i32;
                    let score = (shared.min(6), (a - b).abs());
                    if best.is_none_or(|(top, ..)| score > top) {
                        best = Some((score, a, b));
                    }
                }
            }
            let Some((_, a, b)) = best else { return };
            flights.extend([a, b]);
        } else {
            let rows = stairs(0);
            if rows.is_empty() {
                return;
            }
            flights.push(rows[rng.usize(..rows.len())]);
        }
        let runs: Vec<Vec<i32>> = flights
            .iter()
            .enumerate()
            .map(|(end, &row)| run(end, row))
            .collect();
        for (end, (&row, rows)) in flights.iter().zip(runs).enumerate() {
            let mirror = |x: i32| if end == 0 { x } else { size.x - 1 - x };
            // One unbroken floor about the stair: a doorway ends it, or it
            // would wall the door in and be cut off from its own stair.
            for y in rows {
                for x in (0..TERRACE).map(mirror) {
                    self.sink(x, y, height, false);
                    if let Some(i) = self.cell(x, y).filter(|&i| !self.keep[i]) {
                        self.upper[i] = true;
                        self.keep[i] = true;
                    }
                }
            }
            for climb in 0..FLIGHT {
                let x = mirror(reach - 1 - climb);
                for y in row..row + 2 {
                    let up = if end == 0 { (-1, 0) } else { (1, 0) };
                    self.sink(x, y, (climb * 2).min(height), false);
                    if let Some(i) = self.cell(x, y) {
                        self.tiles[i].stair = (climb * 2 < height).then_some(up);
                        self.upper[i] = true;
                        self.keep[i] = true;
                    }
                }
            }
        }
        let to = if both {
            size.x - TERRACE
        } else {
            size.x / 2 + 1
        };
        // A walkway has to meet the upper floor at every end it claims to,
        // and must not cross a stair, which climbs into it.
        let meets = |row: i32| {
            flights.iter().all(|&f| row + 2 <= f || row >= f + 2)
                && (row..row + 2)
                    .all(|y| self.storeyed(TERRACE - 1, y) && (!both || self.storeyed(to, y)))
        };
        let rows: Vec<i32> = (0..size.y - 1).filter(|&row| meets(row)).collect();
        let wanted = if size.y >= 15 {
            vec![size.y / 4, size.y * 3 / 4 - 2]
        } else {
            vec![size.y / 2 - 1]
        };
        for near in wanted {
            let Some(&row) = rows.iter().min_by_key(|&&row| (row - near).abs()) else {
                continue;
            };
            if self.bridges.iter().all(|b| (b.0 - row).abs() > 2) {
                self.bridges.push((row, TERRACE, to));
            }
        }
    }

    /// Whether an upper floor may cross a row at the end whose outermost
    /// column is `edge`.
    fn clear_end(&self, edge: i32, y: i32) -> bool {
        let inward = if edge == 0 { 1 } else { -1 };
        self.cell(edge + inward * (TERRACE - 1), y).is_some()
            && (0..TERRACE).all(|k| {
                self.cell(edge + inward * k, y)
                    .is_none_or(|i| !self.keep[i])
            })
    }

    /// Whether a tile belongs to an upper floor or its stair.
    fn storeyed(&self, x: i32, y: i32) -> bool {
        self.cell(x, y).is_some_and(|i| self.upper[i])
    }

    /// A walled hut with a sliding front, for monsters to lie in wait.
    fn closet(&mut self, rng: &mut Rng) {
        let size = self.size();
        for _ in 0..60 {
            let at = IVec2::new(
                rng.i32(1..(size.x - CLOSET_WIDE - 1).max(2)),
                rng.i32(1..(size.y - 5).max(2)),
            );
            if !self.bare(at, CLOSET_WIDE, 4) {
                continue;
            }
            for y in 0..3 {
                for x in 0..CLOSET_WIDE {
                    if y == 0 || x == 0 || x == CLOSET_WIDE - 1 {
                        self.stand(at.x + x, at.y + y, BlockKind::Wall, 3.2);
                    }
                }
            }
            self.hold(at, CLOSET_WIDE, 4);
            self.closet = Some(at);
            return;
        }
    }

    /// Whether a row lies in the strip a gantry crosses.
    fn under_gantry(&self, y: i32) -> bool {
        self.gantry.is_some_and(|r| (r - 1..r + 3).contains(&y))
    }

    /// Whether a tile lies within the closet.
    fn closeted(&self, x: i32, y: i32) -> bool {
        self.closet
            .is_some_and(|c| (c.x..c.x + CLOSET_WIDE).contains(&x) && (c.y..c.y + 3).contains(&y))
    }

    /// Whether a tile is the closet's or lies on the step before its front,
    /// where nothing may be built up.
    fn closet_ground(&self, x: i32, y: i32) -> bool {
        self.closet
            .is_some_and(|c| (c.x..c.x + CLOSET_WIDE).contains(&x) && (c.y..c.y + 4).contains(&y))
    }

    fn size(&self) -> IVec2 {
        IVec2::new(self.site.outline.wide, self.site.outline.deep)
    }

    fn cell(&self, x: i32, y: i32) -> Option<usize> {
        self.site
            .outline
            .has(x, y)
            .then(|| (y * self.site.outline.wide + x) as usize)
    }

    fn base(&self) -> f32 {
        self.site.level as f32 * STEP
    }

    fn ceil(&self) -> f32 {
        self.base() + self.site.height
    }

    /// Sets a tile's floor some steps off the room's, if it is still bare.
    fn sink(&mut self, x: i32, y: i32, steps: i32, slag: bool) {
        let Some(i) = self.cell(x, y).filter(|&i| !self.keep[i]) else {
            return;
        };
        let floor = (self.site.level + steps).max(0) as f32 * STEP;
        self.tiles[i] = Tile {
            slag,
            ..Tile::floor(floor, self.ceil())
        };
    }

    fn stand(&mut self, x: i32, y: i32, kind: BlockKind, height: f32) {
        let Some(i) = self.cell(x, y).filter(|&i| !self.keep[i]) else {
            return;
        };
        let tile = self.tiles[i];
        if tile.open() && !tile.slag {
            self.tiles[i] = tile.raise(kind, height);
        }
    }

    /// A stepped platform in the middle.
    fn dais(&mut self, rng: &mut Rng) {
        let c = self.size() / 2;
        let half = rng.i32(2..=3);
        for y in -half - 1..half + 1 {
            for x in -half - 1..half + 1 {
                let ring = (x * 2 + 1).abs().max((y * 2 + 1).abs()) / 2;
                let (px, py) = (c.x + x, c.y + y);
                // The middle may be raised even though it is kept bare.
                let built =
                    self.under_gantry(py) || self.closet_ground(px, py) || self.storeyed(px, py);
                if let Some(i) = self.cell(px, py).filter(|_| !built) {
                    let steps = (half + 1 - ring).clamp(1, 3);
                    let floor = (self.site.level + steps) as f32 * STEP;
                    self.tiles[i] = Tile::floor(floor, self.ceil());
                }
            }
        }
    }

    /// A stepped mound filling the middle of a hall, with its crown to take.
    fn ziggurat(&mut self) {
        let size = self.size();
        let c = size / 2;
        let half = (size.x.min(size.y) / 2 - 4).max(3);
        for y in c.y - half..c.y + half {
            for x in c.x - half..c.x + half {
                let ring = (x * 2 + 1 - c.x * 2).abs().max((y * 2 + 1 - c.y * 2).abs()) / 2;
                let steps = (half - ring).clamp(1, 7);
                let built = self.under_gantry(y) || self.closet_ground(x, y) || self.storeyed(x, y);
                if let Some(i) = self.cell(x, y).filter(|_| !built) {
                    let floor = (self.site.level + steps) as f32 * STEP;
                    self.tiles[i] = Tile::floor(floor, self.ceil());
                }
            }
        }
    }

    /// A sunken floor stepped down ring by ring, overlooked from all round.
    fn bowl(&mut self) {
        let size = self.size();
        let c = size / 2;
        let half = (size.x.min(size.y) / 2 - 3).max(3);
        let deep = self.site.level.min(5);
        for y in c.y - half..c.y + half {
            for x in c.x - half..c.x + half {
                let ring = (x * 2 + 1 - c.x * 2).abs().max((y * 2 + 1 - c.y * 2).abs()) / 2;
                self.sink(x, y, -(half - ring).clamp(1, deep.max(1)), false);
            }
        }
    }

    /// Lakes of slag to either side of a broad causeway, crossed again midway.
    fn causeway(&mut self, rng: &mut Rng) {
        let size = self.size();
        let along_x = rng.bool();
        let deep = self.site.level.min(2);
        let (wide, long) = if along_x {
            (size.y, size.x)
        } else {
            (size.x, size.y)
        };
        let lake = |x: i32, y: i32| {
            let (across, along) = if along_x { (y, x) } else { (x, y) };
            (3..size.x - 3).contains(&x)
                && (3..size.y - 3).contains(&y)
                && (across * 2 - (wide - 1)).abs() > 3
                && (along * 2 - (long - 1)).abs() > 2
        };
        for y in 0..size.y {
            for x in 0..size.x {
                if !lake(x, y) {
                    continue;
                }
                // A dry step round the shore, so that one can climb out.
                let edge = SIDES.iter().any(|s| !lake(x + s.x, y + s.y));
                let steps = if edge { -deep.min(1) } else { -deep };
                self.sink(x, y, steps, !edge);
            }
        }
    }

    /// Two rows of great columns, as in a nave.
    fn nave(&mut self) {
        let size = self.size();
        for y in (3..size.y - 3).step_by(4) {
            for x in [size.x / 4, size.x - 1 - size.x / 4] {
                self.stand(x, y, BlockKind::Pillar, self.site.height);
                self.stand(x, y + 1, BlockKind::Pillar, self.site.height);
            }
        }
    }

    /// Rows of benches either side of an aisle.
    fn pews(&mut self) {
        let size = self.size();
        for y in (3..size.y - 3).step_by(3) {
            for x in 3..size.x - 3 {
                if (x * 2 - (size.x - 1)).abs() > 3 {
                    self.stand(x, y, BlockKind::Crate, 1.2);
                }
            }
        }
    }

    /// Shell mounds thrown up across the open ground.
    fn craters(&mut self, rng: &mut Rng) {
        let size = self.size();
        for _ in 0..size.x * size.y / 70 + 2 {
            let at = IVec2::new(rng.i32(2..size.x - 4), rng.i32(2..size.y - 4));
            for offset in [
                IVec2::X,
                IVec2::Y,
                IVec2::ONE,
                IVec2::new(2, 1),
                IVec2::new(1, 2),
            ] {
                let p = at + offset;
                self.stand(p.x, p.y, BlockKind::Platform, 1.2);
            }
        }
    }

    /// Partitions reaching in from both walls, leaving a way down the middle.
    fn wards(&mut self) {
        let size = self.size();
        for y in (4..size.y - 3).step_by(5) {
            for x in 1..size.x / 2 - 2 {
                for px in [x, size.x - 1 - x] {
                    self.stand(px, y, BlockKind::Pillar, 2.4);
                }
            }
        }
    }

    /// A raised walk down one or two walls, with a stair at one end.
    fn ledge(&mut self, rng: &mut Rng) {
        let size = self.size();
        let first = rng.usize(..4);
        let hall = self.site.kind == RoomKind::Large;
        let sides = if hall {
            // A hall has galleries all about it, at two heights.
            vec![first, (first + 1) % 4, (first + 2) % 4]
        } else if rng.bool() {
            vec![first]
        } else {
            vec![first, (first + 2) % 4]
        };
        for side in sides {
            if self.site.used[side] {
                continue;
            }
            let height = if hall {
                rng.i32(6..=12)
            } else {
                rng.i32(5..=8)
            };
            let deep = 2;
            let long = if side % 2 == 0 { size.y } else { size.x };
            let turned = rng.bool();
            for i in 0..long {
                let climb = if turned { long - 1 - i } else { i };
                let steps = (climb * 2).min(height);
                let toward = if turned { -1 } else { 1 };
                let up = (climb * 2 < height).then_some(if side % 2 == 0 {
                    (0, toward)
                } else {
                    (toward, 0)
                });
                for j in 0..deep {
                    let (x, y) = match side {
                        0 => (size.x - 1 - j, i),
                        1 => (i, size.y - 1 - j),
                        2 => (j, i),
                        _ => (i, j),
                    };
                    self.sink(x, y, steps, false);
                    if let Some(c) = self.cell(x, y).filter(|&c| !self.keep[c]) {
                        self.tiles[c].stair = up;
                    }
                }
            }
        }
    }

    /// Floods the tiles picked out, a step deeper for each ring in from the
    /// shore, so that one can always wade out.
    fn flood(&mut self, within: impl Fn(i32, i32) -> bool) {
        let size = self.size();
        let surface = self.base() - 0.1;
        // What is kept bare stays dry, and the bed shelves up to it as to the
        // shore.
        let wet: Vec<bool> = (0..size.x * size.y)
            .map(|i| within(i % size.x, i / size.x) && !self.keep[i as usize])
            .collect();
        let within = |x: i32, y: i32| {
            (0..size.x).contains(&x) && (0..size.y).contains(&y) && wet[(y * size.x + x) as usize]
        };
        for y in 0..size.y {
            for x in 0..size.x {
                if !within(x, y) {
                    continue;
                }
                let dry = |r: i32| (-r..=r).any(|dy| (-r..=r).any(|dx| !within(x + dx, y + dy)));
                let deep = (1..6).find(|&r| dry(r)).unwrap_or(6);
                self.sink(x, y, -deep, false);
                if let Some(i) = self.cell(x, y) {
                    self.tiles[i].water = Some(surface);
                }
            }
        }
    }

    /// Deep water filling the middle of a room, with an island in it.
    fn pool(&mut self) {
        let size = self.size();
        self.flood(|x, y| (2..size.x - 2).contains(&x) && (2..size.y - 2).contains(&y));
    }

    /// Flooded channels to either side of a broad walk.
    fn canal(&mut self, rng: &mut Rng) {
        let size = self.size();
        let along_x = rng.bool();
        self.flood(|x, y| {
            let (across, wide) = if along_x { (y, size.y) } else { (x, size.x) };
            (2..size.x - 2).contains(&x)
                && (2..size.y - 2).contains(&y)
                && (across * 2 - (wide - 1)).abs() > 3
        });
    }

    /// A slag pit with a step round it and a way straight over.
    fn pit(&mut self, rng: &mut Rng) {
        let size = self.size();
        let inset = IVec2::new(size.x / 4, size.y / 4);
        let bridge = rng.bool();
        let deep = self.site.level.min(2);
        for y in inset.y..size.y - inset.y {
            for x in inset.x..size.x - inset.x {
                let over = if bridge {
                    (x * 2 - (size.x - 1)).abs() <= 2
                } else {
                    (y * 2 - (size.y - 1)).abs() <= 2
                };
                if over {
                    continue;
                }
                let edge = x == inset.x
                    || y == inset.y
                    || x == size.x - inset.x - 1
                    || y == size.y - inset.y - 1;
                let steps = if edge { -deep.min(1) } else { -deep };
                self.sink(x, y, steps, !edge);
            }
        }
    }

    /// Columns set out evenly, floor to roof or broken short.
    fn columns(&mut self, rng: &mut Rng) {
        let size = self.size();
        let pitch = rng.i32(3..=4);
        let height = if rng.bool() { self.site.height } else { 3.2 };
        for y in (2..size.y - 2).step_by(pitch as usize) {
            for x in (2..size.x - 2).step_by(pitch as usize) {
                let (mx, my) = (size.x - 1 - x, size.y - 1 - y);
                for (px, py) in [(x, y), (mx, y), (x, my), (mx, my)] {
                    if x <= size.x / 2 && y <= size.y / 2 {
                        self.stand(px, py, BlockKind::Pillar, height);
                    }
                }
            }
        }
    }

    /// Crates and low walls to fight around.
    fn clutter(&mut self, rng: &mut Rng) {
        let size = self.size();
        for _ in 0..size.x * size.y / 40 {
            let at = IVec2::new(rng.i32(2..size.x - 2), rng.i32(2..size.y - 2));
            let along = if rng.bool() { IVec2::X } else { IVec2::Y };
            let (kind, height) = match rng.u32(..5) {
                0 => (BlockKind::Pillar, 2.4),
                1 => (BlockKind::Crate, 2.4),
                _ => (BlockKind::Crate, 1.2),
            };
            for i in 0..rng.i32(1..=3) {
                let p = at + along * i;
                self.stand(p.x, p.y, kind, height);
            }
        }
    }

    /// Whether every open tile can still be walked to from a doorway.
    fn walkable(&self, doors: &[IVec2]) -> bool {
        let size = self.size();
        let at = |i: usize| IVec2::new(i as i32 % size.x, i as i32 / size.x);
        let mut seen = vec![false; self.tiles.len()];
        // From one doorway only, so that the others have to connect to it.
        let mut queue: VecDeque<usize> = doors
            .iter()
            .filter_map(|&d| self.cell(d.x, d.y))
            .take(1)
            .collect();
        for &i in &queue {
            seen[i] = true;
        }
        while let Some(i) = queue.pop_front() {
            for side in SIDES {
                let next = at(i) + side;
                if let Some(j) = self.cell(next.x, next.y)
                    && !seen[j]
                    && self.tiles[i].leads(&self.tiles[j], (side.x as i8, side.y as i8))
                {
                    seen[j] = true;
                    queue.push_back(j);
                }
            }
        }
        (0..self.tiles.len()).all(|i| {
            let p = at(i);
            !self.site.outline.has(p.x, p.y) || !self.tiles[i].open() || seen[i]
        })
    }
}

/// Furnishes a room, dropping anything that would cut part of it off.
fn furnish<'a>(
    rng: &mut Rng,
    region: Region,
    site: &'a Site,
    doors: &[IVec2],
    plain: bool,
) -> Plot<'a> {
    let (wide, deep) = (site.outline.wide, site.outline.deep);
    let base = Tile::floor(
        site.level as f32 * STEP,
        site.level as f32 * STEP + site.height,
    );
    let mut plot = Plot {
        site,
        tiles: vec![base; (wide * deep) as usize],
        keep: vec![false; (wide * deep) as usize],
        gantry: None,
        closet: None,
        upper: vec![false; (wide * deep) as usize],
        bridges: Vec::new(),
    };
    for y in 0..deep {
        for x in 0..wide {
            let i = (y * wide + x) as usize;
            let near = doors
                .iter()
                .any(|d| (d.x - x).abs().max((d.y - y).abs()) <= 1);
            let middle = (x * 2 - (wide - 1)).abs() <= 1 && (y * 2 - (deep - 1)).abs() <= 1;
            plot.keep[i] = near || middle;
        }
    }
    if plain {
        return plot;
    }
    // The built things claim their ground first.
    let mut built = plot.clone();
    let roll = rng.u32(..6);
    match site.kind {
        RoomKind::Large if roll < 2 => built.gantry(rng),
        RoomKind::Large | RoomKind::Vertical => built.storeys(rng, true),
        RoomKind::Medium | RoomKind::Objective if roll < 4 => built.storeys(rng, roll < 2),
        _ => {}
    }
    if matches!(site.kind, RoomKind::Large | RoomKind::Medium) && rng.bool() {
        built.closet(rng);
    }
    if built.walkable(doors) {
        plot = built;
    }
    #[derive(Clone, Copy)]
    enum Feature {
        Dais,
        Ledge,
        Pit,
        Columns,
        Clutter,
        Ziggurat,
        Bowl,
        Causeway,
        Nave,
        Pews,
        Craters,
        Wards,
        Pool,
        Canal,
    }
    use Feature::*;
    let favoured = match region {
        Region::Foundry => [Pit, Ledge],
        Region::Pumpworks => [Pool, Pit],
        Region::ColdStore => [Pool, Ledge],
        Region::Undercroft => [Columns, Pool],
        Region::Cathedral => [Pews, Columns],
        Region::AshFields => [Craters, Pit],
        Region::Hospital => [Wards, Clutter],
    };
    let mut features = match site.kind {
        RoomKind::Objective => vec![Ledge, Dais, Columns],
        RoomKind::Vertical => vec![Ledge, Columns],
        RoomKind::Large => {
            // The landmark of the hall, three to a region.
            let pieces = match region {
                Region::Foundry => [Causeway, Ziggurat, Canal],
                Region::Pumpworks => [Pool, Canal, Ziggurat],
                Region::ColdStore => [Nave, Pool, Canal],
                Region::Undercroft => [Ziggurat, Pool, Bowl],
                Region::Cathedral => [Nave, Canal, Ziggurat],
                Region::AshFields => [Craters, Bowl, Causeway],
                Region::Hospital => [Wards, Canal, Causeway],
            };
            vec![pieces[rng.usize(..3)], Ledge, Clutter]
        }
        RoomKind::Medium => vec![
            Ledge,
            favoured[rng.usize(..2)],
            [Dais, Pool, Pit, Columns][rng.usize(..4)],
        ],
        RoomKind::Small | RoomKind::Treasure => vec![[Columns, Ledge, Dais][rng.usize(..3)]],
    };
    features.push(Clutter);
    for feature in features {
        let mut next = plot.clone();
        match feature {
            Dais => next.dais(rng),
            Ledge => next.ledge(rng),
            Pit => next.pit(rng),
            Columns => next.columns(rng),
            Clutter => next.clutter(rng),
            Ziggurat => next.ziggurat(),
            Bowl => next.bowl(),
            Causeway => next.causeway(rng),
            Nave => next.nave(),
            Pews => next.pews(),
            Craters => next.craters(rng),
            Wards => next.wards(),
            Pool => next.pool(),
            Canal => next.canal(rng),
        }
        if next.walkable(doors) {
            plot = next;
        }
    }
    plot
}

/// What a level holds that its tiles cannot describe.
#[derive(Default)]
struct Built {
    blocks: Vec<Block>,
    lifts: Vec<Lift>,
    pads: Vec<Vec3>,
    closets: Vec<Door>,
}

/// The deck, posts, lift and jump pad of a gantry whose stair is in the tiles.
fn gantry(built: &mut Built, plot: &Plot<'_>, row: i32, origin: Vec2) {
    let size = plot.size();
    let floor = plot.base();
    let height = floor + GANTRY_STEPS as f32 * STEP;
    let at = |x: i32, y: i32| origin + IVec2::new(x, y).as_vec2() * TILE;
    let cuboid = |low: Vec2, high: Vec2, from: f32, to: f32, kind| Block {
        min: Vec3::new(low.x, from, low.y),
        max: Vec3::new(high.x, to, high.y),
        kind,
    };
    let (from, to) = (2 + GANTRY_STEPS, size.x - 4);
    built.blocks.push(cuboid(
        at(from, row),
        at(to, row + 2),
        height - 0.3,
        height,
        BlockKind::Deck,
    ));
    for x in [from + (to - from) / 3, from + (to - from) * 2 / 3] {
        let post = at(x, row);
        built.blocks.push(cuboid(
            post,
            post + 0.4,
            floor,
            height - 0.3,
            BlockKind::Pillar,
        ));
    }
    built.lifts.push(Lift {
        block: cuboid(
            at(to, row),
            at(to + 1, row + 2),
            floor,
            floor + 0.3,
            BlockKind::Deck,
        ),
        bottom: floor + 0.3,
        top: height,
        goal: floor + 0.3,
        ridden: false,
    });
    let pad = at(from + (to - from) / 2, row + 2) + Vec2::new(0.0, TILE / 2.0);
    built.pads.push(Vec3::new(pad.x, floor, pad.y));
}

/// The walkways leaving an upper floor, with posts under the long ones.
fn bridges(built: &mut Built, plot: &Plot<'_>, origin: Vec2) {
    let height = plot.base() + GANTRY_STEPS as f32 * STEP;
    let at = |x: i32, y: i32| origin + IVec2::new(x, y).as_vec2() * TILE;
    for &(row, from, to) in &plot.bridges {
        // Whatever else the room was given, the way beneath has to stay open.
        let clear = (row..row + 2).all(|y| {
            (from..to).all(|x| {
                !plot.closeted(x, y)
                    && plot.cell(x, y).is_none_or(|i| {
                        let tile = plot.tiles[i];
                        let ground = tile.solid.is_none_or(|k| k == BlockKind::Platform);
                        ground && tile.floor <= plot.base()
                    })
            })
        });
        if !clear {
            continue;
        }
        let (low, high) = (at(from, row), at(to, row + 2));
        built.blocks.push(Block {
            min: Vec3::new(low.x, height - 0.3, low.y),
            max: Vec3::new(high.x, height, high.y),
            kind: BlockKind::Deck,
        });
        // Never a post in a doorway or a pool.
        for x in [from + (to - from) / 3, from + (to - from) * 2 / 3] {
            let footed = plot.cell(x, row).is_some_and(|i| {
                let tile = plot.tiles[i];
                !plot.keep[i] && tile.open() && tile.floor == plot.base() && tile.water.is_none()
            });
            if to - from < 5 || !footed {
                continue;
            }
            let post = at(x, row);
            built.blocks.push(Block {
                min: Vec3::new(post.x, plot.base(), post.y),
                max: Vec3::new(post.x + 0.4, height - 0.3, post.y + 0.4),
                kind: BlockKind::Pillar,
            });
        }
    }
}

/// Draws a whole level. The same seed and size give the same level.
pub fn generate(seed: u64, size: Size, region: Region, stale: &[String]) -> Arena {
    let size = Size {
        main: size.main.max(2),
        side: size.side,
    };
    let grown = grow(&mut stream(seed, "layout"), size);
    let mut rng = stream(seed, "rooms");
    let exit = size.main - 1;

    // Trim the space to what was built, with rock all round.
    let used = |i: usize| grown.owner[i] != 0;
    let spots = (0..grown.owner.len())
        .filter(|&i| used(i))
        .map(|i| IVec2::new(i as i32 % SPAN, i as i32 / SPAN));
    let (low, high) = spots.fold((IVec2::MAX, IVec2::MIN), |(l, h), p| (l.min(p), h.max(p)));
    let low = low - IVec2::splat(2);
    let cells = high - low + IVec2::splat(3);
    let mut map = vec![vec![Tile::ROCK; cells.x as usize]; cells.y as usize];
    let origin = Vec2::new(cells.x as f32, cells.y as f32) * TILE * -0.5;
    let world = |p: IVec2| origin + (p - low).as_vec2() * TILE;
    let centre = |p: IVec2, floor: f32| {
        let at = world(p) + TILE / 2.0;
        Vec3::new(at.x, floor, at.y)
    };
    let mut put = |p: IVec2, tile: Tile| {
        let p = p - low;
        map[p.y as usize][p.x as usize] = tile;
    };

    for passage in &grown.passages {
        for &(at, level, stair) in &passage.tiles {
            let floor = level as f32 * STEP;
            let tile = Tile::floor(floor, floor + PASSAGE_HEIGHT);
            put(at, Tile { stair, ..tile });
        }
    }

    let mut placed: Vec<Placed> = Vec::new();
    let mut built = Built::default();
    for (i, site) in grown.sites.iter().enumerate() {
        // The tiles just inside each doorway of this room, from its corner.
        let doors: Vec<IVec2> = grown
            .passages
            .iter()
            .flat_map(|p| {
                let near = |end: usize| p.doors[end].iter();
                let strip = if p.ends.0 == i {
                    Some(near(0))
                } else {
                    (p.ends.1 == i).then(|| near(1))
                };
                strip.into_iter().flatten()
            })
            .map(|&out| {
                let local = out - site.at;
                local.clamp(
                    IVec2::ZERO,
                    IVec2::new(site.outline.wide - 1, site.outline.deep - 1),
                )
            })
            .collect();
        let plot = furnish(&mut rng, region, site, &doors, i == 0 || i == exit);
        let mut info = Placed {
            name: pick_name(&mut rng, region, site.kind, &placed, stale),
            kind: site.kind,
            min: world(site.at),
            max: world(site.at + plot.size()),
            floor: plot.base(),
            ceil: plot.ceil(),
            depth: 0,
            main: site.main,
            spawns: Vec::new(),
            posts: Vec::new(),
            perches: Vec::new(),
            pools: Vec::new(),
            props: Vec::new(),
            objective: Vec3::ZERO,
            neighbours: Vec::new(),
            closet: None,
        };
        let middle = plot.size() / 2;
        let mut free = Vec::new();
        let mut roomy = Vec::new();
        for y in 0..site.outline.deep {
            for x in 0..site.outline.wide {
                let Some(c) = plot.cell(x, y) else { continue };
                let tile = plot.tiles[c];
                put(site.at + IVec2::new(x, y), tile);
                if plot.closeted(x, y) {
                    continue;
                }
                if (x, y) == (middle.x, middle.y) {
                    info.objective = centre(site.at + middle, tile.floor);
                }
                let by_door = doors
                    .iter()
                    .any(|d| (d.x - x).abs().max((d.y - y).abs()) <= 1);
                let by_middle = (x - middle.x).abs().max((y - middle.y).abs()) <= 1;
                // The big ones do not fit against a wall.
                let open = (-1..=1).all(|dx| {
                    (-1..=1).all(|dy| {
                        plot.cell(x + dx, y + dy)
                            .is_some_and(|n| plot.tiles[n].open())
                    })
                });
                if tile.open() && !tile.slag && tile.stair.is_none() && !by_door && !by_middle {
                    let at = centre(site.at + IVec2::new(x, y), tile.floor);
                    free.push(at);
                    if open {
                        roomy.push(at);
                    }
                }
            }
        }
        rng.shuffle(&mut free);
        let corner = world(site.at);
        let drowned: Vec<Vec3> = free
            .iter()
            .copied()
            .filter(|&at| {
                let tile = ((at.xz() - corner) / TILE).as_ivec2();
                plot.cell(tile.x, tile.y)
                    .is_some_and(|c| plot.tiles[c].water.is_some_and(|s| s - at.y > 0.7))
            })
            .collect();
        free.retain(|at| !drowned.contains(at));
        let level = |at: &Vec3| (at.y - info.floor).abs() < 0.1;
        let big = matches!(site.kind, RoomKind::Large | RoomKind::Vertical);
        let mut take = |count: usize, fits: &dyn Fn(&Vec3) -> bool| {
            let mut taken: Vec<Vec3> = Vec::new();
            free.retain(|at| {
                let far = taken.iter().all(|t| t.distance(*at) > 2.5);
                let wanted = taken.len() < count && far && fits(at);
                if wanted {
                    taken.push(*at);
                }
                !wanted
            });
            taken
        };
        if let Some(row) = plot.gantry {
            gantry(&mut built, &plot, row, world(site.at));
        }
        bridges(&mut built, &plot, world(site.at));
        if let Some(at) = plot.closet {
            let spot = centre(site.at + at + IVec2::new(2, 1), info.floor);
            let low = world(site.at + at + IVec2::new(1, 3)) - Vec2::Y * 0.5;
            built.closets.push(Door {
                block: Block {
                    min: Vec3::new(low.x, info.floor, low.y),
                    max: Vec3::new(low.x + 3.0 * TILE, info.floor + 3.2, low.y + 0.5),
                    kind: BlockKind::Wall,
                },
                open: false,
                lift: 0.0,
                locked: true,
                keyed: false,
                // It belongs to no room's lock-in.
                room: usize::MAX,
                closet: Some(spot),
            });
            info.closet = Some(spot);
        }
        info.posts = take(2, &|at| level(at) && roomy.contains(at));
        info.perches = take(6, &|at| at.y - info.floor > 1.5);
        info.spawns = take(
            match site.kind {
                RoomKind::Large => 28,
                _ if big => 14,
                _ => 8,
            },
            &|_| true,
        );
        info.props = take(if big { 5 } else { 3 }, &level);
        info.pools = drowned.into_iter().step_by(3).take(4).collect();
        placed.push(info);
    }

    for passage in &grown.passages {
        let (a, b) = passage.ends;
        placed[a].neighbours.push(b);
        placed[b].neighbours.push(a);
    }
    // Depth is the number of doors from the start.
    let mut seen = vec![false; placed.len()];
    seen[0] = true;
    let mut queue = VecDeque::from([0]);
    while let Some(here) = queue.pop_front() {
        for next in placed[here].neighbours.clone() {
            if !seen[next] {
                seen[next] = true;
                placed[next].depth = placed[here].depth + 1;
                queue.push_back(next);
            }
        }
    }

    wall_up(&mut map);

    let mut arena = Arena::from_tiles(region.name(), seed, map);
    arena.player_start = placed[0].center();
    arena.terminal = placed[exit].center();
    let locked = gate(size).map(|g| (g - 1, g));
    // The key lies as far from the start as it can without passing the lock:
    // down a side way for choice.
    arena.key_room = gate(size).and_then(|g| {
        (1..placed.len())
            .filter(|&i| !grown.behind(i, g))
            .max_by_key(|&i| (!placed[i].main, placed[i].depth, i))
    });
    arena.add_blocks(built.blocks);
    arena.lifts = built.lifts;
    arena.pads = built.pads;
    arena.doors.extend(built.closets);
    // Nothing is left standing inside what was built over it.
    for room in &mut placed {
        let lifts = &arena.lifts;
        let clear = |at: &Vec3| {
            let under_lift = lifts.iter().any(|l| {
                at.xz().cmpge(l.block.min.xz() - 0.5).all()
                    && at.xz().cmple(l.block.max.xz() + 0.5).all()
            });
            !under_lift && !collides(&arena, *at, 0.5, 2.0)
        };
        room.spawns.retain(clear);
        room.posts.retain(clear);
        room.perches.retain(clear);
        room.pools.retain(clear);
        room.props.retain(clear);
    }
    for passage in &grown.passages {
        let level = |p: IVec2| {
            passage
                .tiles
                .iter()
                .find(|t| t.0 == p)
                .map_or(0.0, |t| t.1 as f32 * STEP)
        };
        for (strip, room) in [
            (&passage.doors[0], passage.ends.0),
            (&passage.doors[1], passage.ends.1),
        ] {
            let first = strip.iter().copied().fold(IVec2::MAX, IVec2::min);
            let last = strip.iter().copied().fold(IVec2::MIN, IVec2::max);
            let floor = level(first);
            let (from, to) = (world(first), world(last + IVec2::ONE));
            arena.doors.push(Door {
                block: Block {
                    min: Vec3::new(from.x, floor, from.y),
                    max: Vec3::new(to.x, floor + PASSAGE_HEIGHT, to.y),
                    kind: BlockKind::Wall,
                },
                open: false,
                lift: 0.0,
                locked: locked == Some(passage.ends),
                keyed: locked == Some(passage.ends),
                room,
                closet: None,
            });
        }
    }
    let passages: Vec<Vec3> = grown
        .passages
        .iter()
        .map(|p| {
            let (at, level, _) = p.tiles[p.tiles.len() / 2];
            centre(at, level as f32 * STEP)
        })
        .collect();
    light(&mut arena, &placed, &passages, &mut stream(seed, "lights"));
    arena.rooms = placed;
    arena
}

/// Raises the rock beside each space to its roof, so that nothing can be
/// jumped on to from a high floor. Rock further in is all one height.
fn wall_up(map: &mut [Vec<Tile>]) {
    let rock = |t: &Tile| t.solid == Some(BlockKind::Wall);
    let highest = map
        .iter()
        .flatten()
        .filter(|t| !rock(t))
        .fold(0.0f32, |top, t| top.max(t.ceil));
    let tops: Vec<Vec<f32>> = (0..map.len())
        .map(|y| {
            (0..map[y].len())
                .map(|x| {
                    let around = map[y.saturating_sub(1)..(y + 2).min(map.len())]
                        .iter()
                        .flat_map(|row| &row[x.saturating_sub(1)..(x + 2).min(row.len())])
                        .filter(|t| !rock(t))
                        .fold(0.0f32, |top, t| top.max(t.ceil));
                    if around > 0.0 { around } else { highest }
                })
                .collect()
        })
        .collect();
    for (row, tops) in map.iter_mut().zip(tops) {
        for (tile, top) in row.iter_mut().zip(tops) {
            if rock(tile) {
                tile.top = top;
                tile.ceil = top;
            }
        }
    }
}

/// Lamps over each room and passage, and torches along the walls.
fn light(arena: &mut Arena, rooms: &[Placed], passages: &[Vec3], rng: &mut Rng) {
    for room in rooms {
        let c = room.center();
        let half = (room.max - room.min) / 2.0;
        let y = room.ceil - 1.2;
        arena.lights.push(Light {
            pos: c.with_y(y),
            warm: true,
        });
        for (x, z) in [(-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0)] {
            if half.x > 11.0 || x * z > 0.0 {
                let pos = Vec3::new(c.x + half.x * 0.5 * x, y, c.z + half.y * 0.5 * z);
                arena.lights.push(Light { pos, warm: false });
            }
        }
    }
    // A hall is too big for a few lamps: more hang low over its floor.
    for room in rooms.iter().filter(|r| r.kind == RoomKind::Large) {
        let c = room.center();
        let half = (room.max - room.min) / 2.0;
        let y = (room.floor + 7.0).min(room.ceil - 1.2);
        for (x, z) in [(0.0, -0.6), (0.0, 0.6), (-0.6, 0.0), (0.6, 0.0), (0.0, 0.0)] {
            arena.lights.push(Light {
                pos: Vec3::new(c.x + half.x * x, y, c.z + half.y * z),
                warm: true,
            });
        }
    }
    for &at in passages {
        arena.lights.push(Light {
            pos: at + Vec3::Y * (PASSAGE_HEIGHT - 0.6),
            warm: rng.bool(),
        });
    }
    for room in rooms {
        // Walls of the room that a torch can hang on.
        let mut faces = Vec::new();
        let mut x = room.min.x + TILE / 2.0;
        while x < room.max.x {
            let mut z = room.min.y + TILE / 2.0;
            while z < room.max.y {
                let at = Vec3::new(x, room.floor, z);
                let tile = arena.tile(at);
                if tile.open() && !tile.slag && tile.stair.is_none() {
                    for side in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                        if arena.tile(at + side * TILE).full() {
                            faces.push(Torch {
                                pos: at.with_y(tile.floor + 3.0) + side * (TILE / 2.0 - 0.25),
                                normal: -side,
                            });
                        }
                    }
                }
                z += TILE;
            }
            x += TILE;
        }
        rng.shuffle(&mut faces);
        let mut hung: Vec<Torch> = Vec::new();
        for torch in faces {
            // Halls have more wall to light.
            let most = if room.kind == RoomKind::Large { 16 } else { 7 };
            if hung.len() < most && hung.iter().all(|t| t.pos.distance(torch.pos) > 6.0) {
                hung.push(torch);
            }
        }
        arena.torches.extend(hung);
    }
}

/// Whether all the floor can be walked to from the start, doors open, without
/// ever climbing or dropping more than a step.
pub fn all_floor_reachable(arena: &Arena) -> bool {
    let rows = arena.map.len();
    let cols = arena.map.first().map_or(0, Vec::len);
    let start = arena.player_start;
    let low = arena.min - Vec2::splat(TILE);
    let cell = ((start.xz() - low) / TILE).floor();
    let mut seen = vec![false; rows * cols];
    let first = (cell.x as usize, cell.y as usize);
    seen[first.1 * cols + first.0] = true;
    let mut stack = vec![first];
    while let Some((x, y)) = stack.pop() {
        for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            // The outer ring is rock, so neighbours stay in bounds.
            let next = arena.map[ny][nx];
            let side = ((nx as i32 - x as i32) as i8, (ny as i32 - y as i32) as i8);
            if !seen[ny * cols + nx] && arena.map[y][x].leads(&next, side) {
                seen[ny * cols + nx] = true;
                stack.push((nx, ny));
            }
        }
    }
    (0..rows).all(|y| (0..cols).all(|x| !arena.map[y][x].open() || seen[y * cols + x]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nav::NavField;

    /// Many seeds: the right size, everything reachable and nothing buried.
    #[test]
    fn levels_are_sound() {
        for seed in 0..500 {
            let region = Region::ALL[seed as usize % 4];
            let arena = generate(seed, Size::default(), region, &[]);
            let size = Size::default();
            assert_eq!(arena.rooms.len(), size.main + size.side, "seed {seed}");
            assert!(all_floor_reachable(&arena), "seed {seed} reach");
            for room in &arena.rooms {
                assert!(room.spawns.len() >= 2, "seed {seed} {} spawns", room.name);
                for &at in room
                    .spawns
                    .iter()
                    .chain(&room.posts)
                    .chain(&room.perches)
                    .chain(&room.props)
                {
                    assert!(!collides(&arena, at, 0.3, 1.0), "seed {seed} {}", room.name);
                }
            }
        }
    }

    /// A locked way has a key that can be got to without passing it.
    #[test]
    fn keys_come_before_locks() {
        for seed in 0..200 {
            let arena = generate(seed, Size::default(), Region::Foundry, &[]);
            let key = arena.key_room.expect("a key");
            assert!(arena.doors.iter().any(|d| d.keyed), "seed {seed}");
            let mut seen = vec![false; arena.rooms.len()];
            seen[0] = true;
            let mut stack = vec![0];
            while let Some(here) = stack.pop() {
                for &next in &arena.rooms[here].neighbours {
                    let shut = arena.doors.iter().any(|d| d.keyed && d.room == here)
                        && arena.doors.iter().any(|d| d.keyed && d.room == next);
                    if !seen[next] && !shut {
                        seen[next] = true;
                        stack.push(next);
                    }
                }
            }
            assert!(seen[key], "seed {seed} key behind its own lock");
            assert!(
                !seen[arena.rooms.len() - 1] || seen.iter().any(|s| !s),
                "seed {seed}"
            );
        }
    }

    /// Levels use height: several floors, well apart.
    #[test]
    fn levels_climb() {
        for seed in 0..50 {
            let arena = generate(seed, Size::default(), Region::Foundry, &[]);
            let floors = arena.rooms.iter().map(|r| r.floor);
            let low = floors.clone().fold(f32::MAX, f32::min);
            let high = floors.fold(f32::MIN, f32::max);
            assert!(high - low >= 2.0, "seed {seed} only {}", high - low);
        }
    }

    /// The same seed draws the same level and another seed a different one.
    #[test]
    fn seeds_decide_the_level() {
        let map = |seed| generate(seed, Size::default(), Region::Foundry, &[]).map;
        assert_eq!(map(3), map(3));
        assert_ne!(map(3), map(4));
    }

    /// Enemies can walk from the start to every room once doors are open.
    #[test]
    fn every_room_can_be_walked_to() {
        for seed in 0..80 {
            let region = Region::ALL[seed as usize % Region::ALL.len()];
            let arena = generate(seed, Size::default(), region, &[]);
            let nav = NavField::new(&arena);
            for room in &arena.rooms {
                for &at in room.spawns.iter().chain(&room.perches).chain(&room.pools) {
                    assert!(nav.walkable(at), "seed {seed} {} at {at}", room.name);
                }
            }
        }
    }
}

#[cfg(test)]
mod openness {
    use super::*;

    #[test]
    fn five_hundred_seeds_give_open_looping_levels() {
        for seed in 0..500 {
            let region = Region::ALL[seed as usize % 4];
            let arena = generate(seed, Size::default(), region, &[]);
            let halls: Vec<&Placed> = arena
                .rooms
                .iter()
                .filter(|r| r.kind == RoomKind::Large)
                .collect();
            assert!(halls.len() >= 3, "seed {seed}: {} halls", halls.len());
            for hall in halls {
                let span = hall.max - hall.min;
                assert!(span.min_element() >= 30.0, "seed {seed}: {span}");
                assert!(hall.ceil - hall.floor >= 12.0, "seed {seed}");
            }
            // Each link is counted from both of its ends.
            let links: usize = arena
                .rooms
                .iter()
                .map(|r| r.neighbours.len())
                .sum::<usize>()
                / 2;
            assert!(links >= arena.rooms.len() - 1 + LEAST_LOOPS, "seed {seed}");
            for room in arena.rooms.iter().filter(|r| r.kind != RoomKind::Large) {
                assert!(
                    room.neighbours.len() <= WAYS_OUT,
                    "seed {seed}: {}",
                    room.name
                );
            }
        }
    }
}

#[cfg(test)]
mod features {
    use super::*;

    /// A hall of the given size, unfurnished.
    fn hall(wide: i32) -> Site {
        Site {
            at: IVec2::ZERO,
            outline: Outline {
                wide,
                deep: wide,
                floor: vec![true; (wide * wide) as usize],
            },
            level: LOW_LEVEL,
            height: 16.0,
            kind: RoomKind::Large,
            main: true,
            used: [false; 4],
            parent: 0,
        }
    }

    fn bare_plot(site: &Site) -> Plot<'_> {
        let (wide, deep) = (site.outline.wide, site.outline.deep);
        let floor = site.level as f32 * STEP;
        let middle = |x: i32, n: i32| (x * 2 - (n - 1)).abs() <= 1;
        Plot {
            site,
            tiles: vec![Tile::floor(floor, floor + site.height); (wide * deep) as usize],
            keep: (0..wide * deep)
                .map(|i| middle(i % wide, wide) && middle(i / wide, deep))
                .collect(),
            gantry: None,
            closet: None,
            upper: vec![false; (site.outline.wide * site.outline.deep) as usize],
            bridges: Vec::new(),
        }
    }

    /// Lakes and pools can always be got out of, so they are never thrown away.
    #[test]
    fn lakes_and_pools_can_be_left() {
        let door = [IVec2::ZERO];
        for wide in 18..=26 {
            let site = hall(wide);
            let mut plot = bare_plot(&site);
            plot.pool();
            assert!(plot.walkable(&door), "pool {wide}");
            let mut plot = bare_plot(&site);
            plot.causeway(&mut Rng::with_seed(1));
            assert!(plot.tiles.iter().any(|t| t.slag), "causeway {wide}");
            assert!(plot.walkable(&door), "causeway {wide}");
        }
    }

    /// Levels have staircases to climb, water to cross and high ground held.
    #[test]
    fn levels_have_stairs_water_and_high_ground() {
        for region in [Region::Foundry, Region::Pumpworks, Region::Undercroft] {
            let (mut stairs, mut water, mut perches) = (0, 0, 0);
            for seed in 0..20 {
                let arena = generate(seed, Size::default(), region, &[]);
                let tiles = arena.map.iter().flatten();
                stairs += tiles.clone().filter(|t| t.stair.is_some()).count();
                water += tiles.filter(|t| t.water.is_some()).count();
                perches += arena.rooms.iter().map(|r| r.perches.len()).sum::<usize>();
            }
            assert!(
                stairs > 400 && water > 400 && perches > 200,
                "{region:?}: {stairs} {water} {perches}"
            );
        }
    }

    #[test]
    fn halls_have_walkways_to_pass_under_and_closets_to_spring() {
        let (mut decks, mut closets) = (0, 0);
        for seed in 0..100 {
            let arena = generate(seed, Size::default(), Region::Foundry, &[]);
            closets += arena.doors.iter().filter(|d| d.closet.is_some()).count();
            for deck in arena.blocks.iter().filter(|b| b.kind == BlockKind::Deck) {
                if deck.max.x - deck.min.x < 3.0 {
                    continue;
                }
                decks += 1;
                let middle = (deck.min + deck.max) / 2.0;
                let floor = arena.height_at(middle.xz());
                // There is room to walk beneath, and to stand on top.
                assert!(floor + 2.0 < deck.min.y, "seed {seed}");
                assert!(!collides(
                    &arena,
                    middle.with_y(deck.max.y + 0.05),
                    0.4,
                    1.8
                ));
            }
            assert_eq!(arena.lifts.len(), arena.pads.len());
        }
        assert!(decks > 100 && closets > 100, "{decks} {closets}");
    }
}
