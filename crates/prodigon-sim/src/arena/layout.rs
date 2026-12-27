//! Joins hand-made rooms into a mission level from a seed.
//!
//! Rooms sit in the cells of a coarse grid, so they can never overlap: a main
//! path is walked from the start to the exit, side rooms branch off it and a
//! neighbour or two is joined back to make a loop.

use bevy::prelude::*;
use fastrand::Rng;

use super::{
    Arena, Block, BlockKind, Door, Light, Torch, WALL_HEIGHT,
    rooms::{self, Room, RoomKind},
    tiles::{self, TILE},
};
use crate::region::Region;
use crate::seed::stream;

/// Cells across and down the grid rooms are placed on.
const SPAN: i32 = 5;
/// Tiles along one side of a cell.
const CELL: usize = 20;

/// One placed room.
#[derive(Clone, Debug)]
pub struct Placed {
    pub name: &'static str,
    pub kind: RoomKind,
    /// Ground corners of the floor inside the walls.
    pub min: Vec2,
    pub max: Vec2,
    /// Rooms passed through from the start.
    pub depth: u32,
    /// Whether it lies on the way from the start to the exit.
    pub main: bool,
    pub spawns: Vec<Vec3>,
    pub posts: Vec<Vec3>,
    pub props: Vec<Vec3>,
    pub objective: Vec3,
    pub neighbours: Vec<usize>,
}

impl Placed {
    pub fn center(&self) -> Vec3 {
        let c = (self.min + self.max) / 2.0;
        Vec3::new(c.x, 0.0, c.y)
    }

    /// Whether a point is at least `inset` inside the walls.
    pub fn contains(&self, at: Vec3, inset: f32) -> bool {
        at.x > self.min.x + inset
            && at.x < self.max.x - inset
            && at.z > self.min.y + inset
            && at.z < self.max.y - inset
    }
}

/// The room graph before it is drawn.
struct Plan {
    cells: Vec<IVec2>,
    edges: Vec<(usize, usize)>,
    /// How many of the first cells form the main path.
    main: usize,
}

const STEPS: [IVec2; 4] = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y];

fn inside(cell: IVec2) -> bool {
    (0..SPAN).contains(&cell.x) && (0..SPAN).contains(&cell.y)
}

/// Walks the main path, then hangs side rooms and loops on it.
fn plan(rng: &mut Rng, main: usize, side: usize) -> Plan {
    let cells = loop {
        let start = IVec2::new(rng.i32(0..SPAN), rng.i32(0..SPAN));
        let mut path = vec![start];
        while path.len() < main {
            let here = path[path.len() - 1];
            let open: Vec<IVec2> = STEPS
                .iter()
                .map(|&s| here + s)
                .filter(|&c| inside(c) && !path.contains(&c))
                .collect();
            if open.is_empty() {
                break;
            }
            path.push(open[rng.usize(..open.len())]);
        }
        if path.len() == main {
            break path;
        }
    };
    let mut plan = Plan {
        edges: (1..main).map(|i| (i - 1, i)).collect(),
        cells,
        main,
    };
    for _ in 0..side * 64 {
        if plan.cells.len() == main + side {
            break;
        }
        // Nothing branches off the exit.
        let from = rng.usize(..plan.cells.len());
        if from == main - 1 {
            continue;
        }
        let to = plan.cells[from] + STEPS[rng.usize(..4)];
        if inside(to) && !plan.cells.contains(&to) {
            plan.edges.push((from, plan.cells.len()));
            plan.cells.push(to);
        }
    }
    // Join a neighbouring pair or two that are not yet joined.
    let exit = main - 1;
    let mut spare = Vec::new();
    for a in 0..plan.cells.len() {
        for b in a + 1..plan.cells.len() {
            let gap = plan.cells[a] - plan.cells[b];
            let joined = plan.edges.iter().any(|&e| e == (a, b) || e == (b, a));
            if gap.x.abs() + gap.y.abs() == 1 && !joined && a != exit && b != exit {
                spare.push((a, b));
            }
        }
    }
    for _ in 0..2 {
        if !spare.is_empty() {
            let pick = rng.usize(..spare.len());
            plan.edges.push(spare.swap_remove(pick));
        }
    }
    plan
}

/// Turns a drawn room by quarter turns and mirrors it.
fn turned(map: &[&str], turn: u8) -> Vec<Vec<u8>> {
    let n = map.len();
    let at = |x: usize, y: usize| {
        let x = if turn & 4 != 0 { n - 1 - x } else { x };
        let (x, y) = match turn & 3 {
            0 => (x, y),
            1 => (y, n - 1 - x),
            2 => (n - 1 - x, n - 1 - y),
            _ => (n - 1 - y, x),
        };
        map[y].as_bytes()[x]
    };
    (0..n).map(|y| (0..n).map(|x| at(x, y)).collect()).collect()
}

/// Picks a room of a kind, preferring ones used least so far.
fn pick(
    rng: &mut Rng,
    set: &'static [Room],
    kinds: &[RoomKind],
    used: &mut [u32],
) -> &'static Room {
    let fits = |i: &usize| kinds.contains(&set[*i].kind);
    let least = (0..set.len())
        .filter(fits)
        .map(|i| used[i])
        .min()
        .unwrap_or(0);
    let pool: Vec<usize> = (0..set.len())
        .filter(fits)
        .filter(|&i| used[i] == least)
        .collect();
    let choice = pool[rng.usize(..pool.len())];
    used[choice] += 1;
    &set[choice]
}

/// How big a mission is.
#[derive(Clone, Copy, Debug)]
pub struct Size {
    pub main: usize,
    pub side: usize,
}

impl Default for Size {
    fn default() -> Self {
        Self { main: 7, side: 4 }
    }
}

/// Draws a whole level. The same seed and size give the same level.
pub fn generate(seed: u64, size: Size, region: Region, stale: &[String]) -> Arena {
    let set = rooms::of(region);
    let mut rng = stream(seed, "layout");
    let mut rooms_rng = stream(seed, "rooms");
    let plan = plan(&mut rng, size.main.max(2), size.side);
    let exit = plan.main - 1;

    let tiles_wide = CELL * SPAN as usize + 2;
    let mut map = vec![vec![b'#'; tiles_wide]; tiles_wide];
    let origin = tiles_wide as f32 * TILE * -0.5;
    let world = |x: usize, y: usize| Vec2::new(origin + x as f32 * TILE, origin + y as f32 * TILE);
    let centre = |x: usize, y: usize| {
        let at = world(x, y) + TILE / 2.0;
        Vec3::new(at.x, 0.0, at.y)
    };

    let mut used = vec![0; set.len()];
    let mut placed = Vec::new();
    // Where each room's floor starts in tiles, and its wall-to-wall width.
    let mut frames = Vec::new();
    for (i, cell) in plan.cells.iter().enumerate() {
        use RoomKind::{Large, Medium, Objective, Small, Treasure, Vertical};
        let kinds: &[RoomKind] = if i == 0 || i == exit {
            &[Small]
        } else if i >= plan.main {
            &[Objective, Small, Medium, Treasure]
        } else if i % 3 == 0 {
            &[Large, Vertical]
        } else {
            &[Medium, Objective, Vertical]
        };
        let mut room = pick(&mut rooms_rng, set, kinds, &mut used);
        // A room played last time gets one chance to be swapped out.
        if stale.iter().any(|s| s == room.name) && rooms_rng.bool() {
            room = pick(&mut rooms_rng, set, kinds, &mut used);
        }
        // The two ends stay plain so that the lift is easy to find.
        let drawn = turned(room.map, rooms_rng.u8(..8));
        let n = drawn.len();
        let base = |c: i32| 1 + c as usize * CELL + (CELL - n) / 2;
        let (left, top) = (base(cell.x), base(cell.y));
        let mut info = Placed {
            name: room.name,
            kind: room.kind,
            min: world(left + 1, top + 1),
            max: world(left + n - 1, top + n - 1),
            depth: 0,
            main: i < plan.main,
            spawns: Vec::new(),
            posts: Vec::new(),
            props: Vec::new(),
            objective: Vec3::ZERO,
            neighbours: Vec::new(),
        };
        info.objective = info.center();
        for (y, row) in drawn.iter().enumerate() {
            for (x, &mark) in row.iter().enumerate() {
                let at = centre(left + x, top + y);
                match mark {
                    b'e' => info.spawns.push(at),
                    b'A' => info.posts.push(at),
                    b'b' => info.props.push(at),
                    b'o' => info.objective = at,
                    _ => {}
                }
                map[top + y][left + x] = mark;
            }
        }
        frames.push((left, top, n));
        placed.push(info);
    }

    // Corridors run from wall to wall through the middles of facing sides.
    let mut doorways = Vec::new();
    for &(a, b) in &plan.edges {
        let step = plan.cells[b] - plan.cells[a];
        let (near, far) = if step.x + step.y > 0 { (a, b) } else { (b, a) };
        let (left, top, n) = frames[near];
        let (far_left, far_top, _) = frames[far];
        let (mid_x, mid_y) = (left + n / 2 - 1, top + n / 2 - 1);
        if step.x != 0 {
            for row in &mut map[mid_y..mid_y + 2] {
                row[left + n - 1..=far_left].fill(b'.');
            }
            doorways.push((
                near,
                world(left + n - 1, mid_y),
                Vec2::new(TILE, 2.0 * TILE),
            ));
            doorways.push((far, world(far_left, mid_y), Vec2::new(TILE, 2.0 * TILE)));
        } else {
            for row in &mut map[top + n - 1..=far_top] {
                row[mid_x..mid_x + 2].fill(b'.');
            }
            doorways.push((near, world(mid_x, top + n - 1), Vec2::new(2.0 * TILE, TILE)));
            doorways.push((far, world(mid_x, far_top), Vec2::new(2.0 * TILE, TILE)));
        }
        placed[a].neighbours.push(b);
        placed[b].neighbours.push(a);
    }

    // Depth is the number of doors from the start.
    let mut seen = vec![false; placed.len()];
    seen[0] = true;
    let mut queue = std::collections::VecDeque::from([0]);
    while let Some(here) = queue.pop_front() {
        for next in placed[here].neighbours.clone() {
            if !seen[next] {
                seen[next] = true;
                placed[next].depth = placed[here].depth + 1;
                queue.push_back(next);
            }
        }
    }

    let rows: Vec<String> = map
        .iter()
        .map(|row| String::from_utf8_lossy(row).into_owned())
        .collect();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let mut arena = Arena::new(region.name(), seed, &rows);
    arena.player_start = placed[0].center();
    arena.terminal = placed[exit].center();
    arena.doors = doorways
        .into_iter()
        .map(|(room, corner, size)| Door {
            block: Block {
                min: Vec3::new(corner.x, 0.0, corner.y),
                max: Vec3::new(corner.x + size.x, WALL_HEIGHT, corner.y + size.y),
                kind: BlockKind::Wall,
            },
            open: false,
            lift: 0.0,
            locked: false,
            room,
        })
        .collect();
    light(&mut arena, &placed, &mut stream(seed, "lights"));
    arena.rooms = placed;
    arena
}

/// Lamps over each room and passage, and torches along the walls.
fn light(arena: &mut Arena, rooms: &[Placed], rng: &mut Rng) {
    for room in rooms {
        let c = room.center();
        let half = (room.max - room.min) / 2.0;
        arena.lights.push(Light {
            pos: c.with_y(5.8),
            warm: true,
        });
        for (x, z) in [(-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0)] {
            if half.x > 9.0 || x * z > 0.0 {
                arena.lights.push(Light {
                    pos: c + Vec3::new(half.x * 0.6 * x, 5.8, half.y * 0.6 * z),
                    warm: false,
                });
            }
        }
    }
    for door in arena.doors.clone() {
        let c = (door.block.min + door.block.max) / 2.0;
        arena.lights.push(Light {
            pos: Vec3::new(c.x, 4.5, c.z),
            warm: rng.bool(),
        });
    }
    for room in rooms {
        let inner = (room.max - room.min) / 2.0;
        let c = room.center();
        // Two torches to a wall, clear of the doorway in the middle.
        for side in [-0.55, 0.55] {
            for (pos, normal) in [
                (Vec3::new(inner.x * side, 3.0, -inner.y + 0.25), Vec3::Z),
                (Vec3::new(inner.x * side, 3.0, inner.y - 0.25), Vec3::NEG_Z),
                (Vec3::new(-inner.x + 0.25, 3.0, inner.y * side), Vec3::X),
                (Vec3::new(inner.x - 0.25, 3.0, inner.y * side), Vec3::NEG_X),
            ] {
                arena.torches.push(Torch {
                    pos: c + pos,
                    normal,
                });
            }
        }
    }
}

/// Whether the floor in a map can all be reached, doors open.
pub fn all_floor_reachable(arena: &Arena) -> bool {
    let rows = arena.map.len();
    let cols = arena.map.first().map_or(0, Vec::len);
    let floor = |x: usize, y: usize| tiles::solid(arena.map[y][x]).is_none();
    let Some(start) = (0..rows)
        .flat_map(|y| (0..cols).map(move |x| (x, y)))
        .find(|&(x, y)| floor(x, y))
    else {
        return false;
    };
    let mut seen = vec![false; rows * cols];
    seen[start.1 * cols + start.0] = true;
    let mut stack = vec![start];
    while let Some((x, y)) = stack.pop() {
        for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            // The outer ring is solid, so neighbours stay in bounds.
            let low = tiles::solid(arena.map[ny][nx]).is_none_or(|(_, h)| h <= 1.2);
            if low && !seen[ny * cols + nx] {
                seen[ny * cols + nx] = true;
                stack.push((nx, ny));
            }
        }
    }
    (0..rows).all(|y| (0..cols).all(|x| !floor(x, y) || seen[y * cols + x]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{nav::NavField, physics::collides};

    /// Every room has floor at all four sockets however it is turned.
    #[test]
    fn rooms_keep_their_sockets_when_turned() {
        for room in Region::ALL.iter().flat_map(|&r| rooms::of(r)) {
            for turn in 0..8 {
                let map = turned(room.map, turn);
                let n = map.len();
                for i in [n / 2 - 1, n / 2] {
                    for (x, y) in [(i, 1), (i, n - 2), (1, i), (n - 2, i)] {
                        assert!(tiles::solid(map[y][x]).is_none(), "{} {turn}", room.name);
                    }
                }
            }
        }
    }

    /// Many seeds: the right size, everything reachable and nothing buried.
    #[test]
    fn levels_are_sound() {
        for seed in 0..500 {
            let region = Region::ALL[seed as usize % 4];
            let arena = generate(seed, Size::default(), region, &[]);
            assert!(
                (10..=16).contains(&arena.rooms.len()),
                "seed {seed} count {}",
                arena.rooms.len()
            );
            assert!(all_floor_reachable(&arena), "seed {seed} reach");
            for room in &arena.rooms {
                for &at in room.spawns.iter().chain(&room.posts).chain(&room.props) {
                    assert!(!collides(&arena, at, 0.3, 1.0), "seed {seed} {}", room.name);
                }
            }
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
            let region = Region::ALL[seed as usize % 4];
            let arena = generate(seed, Size::default(), region, &[]);
            let nav = NavField::new(&arena);
            for room in &arena.rooms {
                for &at in &room.spawns {
                    assert!(nav.walkable(at), "seed {seed} {} at {at}", room.name);
                }
            }
        }
    }
}
