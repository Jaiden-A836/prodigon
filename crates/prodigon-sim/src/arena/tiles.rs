//! A level as a grid of two metre tiles, turned into solid blocks and pools.
//!
//! `#` wall, `.` floor, `~` slag, `1` to `9` platform that many 0.4 m steps
//! high, `c` crate, `C` tall crate, `p` low wall, `P` pillar. Rooms also mark
//! floor spots: `e` enemy, `A` heavy enemy post, `b` barrel or prop, `o`
//! objective.

use bevy::prelude::*;

use super::{Block, BlockKind, WALL_HEIGHT};

/// Side of one tile.
pub const TILE: f32 = 2.0;
/// Height of one platform step, low enough to walk up.
pub const STEP: f32 = 0.4;

/// Ceiling of a drawn level.
const DRAWN_CEILING: f32 = WALL_HEIGHT;

/// One square of a level: what stands on it and how high the air over it goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tile {
    /// What fills the tile from the ground up, if anything.
    pub solid: Option<BlockKind>,
    /// How high that reaches.
    pub top: f32,
    /// The ground walked on here; obstacles stand on it.
    pub floor: f32,
    pub ceil: f32,
    pub slag: bool,
    /// The uphill way of a stair tile: that half stands one step higher.
    pub stair: Option<(i8, i8)>,
    /// Height of the water standing over the floor.
    pub water: Option<f32>,
}

impl Tile {
    pub const ROCK: Self = Self {
        solid: Some(BlockKind::Wall),
        top: WALL_HEIGHT,
        floor: 0.0,
        ceil: WALL_HEIGHT,
        slag: false,
        stair: None,
        water: None,
    };

    /// Bare floor at a height, raised floors being solid beneath.
    pub fn floor(floor: f32, ceil: f32) -> Self {
        Self {
            solid: (floor > 0.0).then_some(BlockKind::Platform),
            top: floor,
            floor,
            ceil,
            slag: false,
            stair: None,
            water: None,
        }
    }

    /// The heights a walker meets at the edge facing `side`.
    pub fn edge(&self, side: (i8, i8)) -> (f32, f32) {
        let low = self.floor;
        match self.stair {
            None => (low, low),
            Some(up) if up == side => (low + STEP, low + STEP),
            Some((x, y)) if (-x, -y) == side => (low, low),
            Some(_) => (low, low + STEP),
        }
    }

    /// Whether one can walk from this tile across its `side` edge onto `next`.
    pub fn leads(&self, next: &Self, side: (i8, i8)) -> bool {
        let (a, b) = self.edge(side);
        let (c, d) = next.edge((-side.0, -side.1));
        next.open()
            && [a, b]
                .iter()
                .any(|h| (h - c).abs().min((h - d).abs()) < STEP * 1.1)
    }

    /// An obstacle standing `height` over the floor.
    pub fn raise(self, kind: BlockKind, height: f32) -> Self {
        Self {
            solid: Some(kind),
            top: (self.floor + height).min(self.ceil),
            ..self
        }
    }

    /// Whether it can be walked on: not an obstacle, nor a mound thrown up
    /// too high over the floor to step onto.
    pub fn open(&self) -> bool {
        match self.solid {
            None => true,
            Some(BlockKind::Platform) => self.top - self.floor < STEP * 1.1,
            Some(_) => false,
        }
    }

    /// Whether it blocks all the way up.
    pub fn full(&self) -> bool {
        self.solid.is_some() && self.top >= self.ceil - 0.1
    }

    /// The tile a mark in a drawn map stands for.
    pub fn drawn(mark: u8) -> Self {
        let flat = Self::floor(0.0, DRAWN_CEILING);
        match mark {
            b'.' | b'e' | b'A' | b'b' | b'o' => flat,
            b'~' => Self { slag: true, ..flat },
            b'#' => Self::ROCK,
            b'1'..=b'9' => Self::floor(STEP * f32::from(mark - b'0'), DRAWN_CEILING),
            b'c' => flat.raise(BlockKind::Crate, 1.2),
            b'C' => flat.raise(BlockKind::Crate, 2.4),
            b'p' => flat.raise(BlockKind::Pillar, 3.6),
            b'P' => flat.raise(BlockKind::Pillar, WALL_HEIGHT),
            _ => panic!("unknown tile mark {:?}", char::from(mark)),
        }
    }
}

/// Reads a map drawn as rows of marks.
pub fn parse(map: &[&str]) -> Vec<Vec<Tile>> {
    let width = map.first().map_or(0, |row| row.len());
    assert!(map.iter().all(|row| row.len() == width), "ragged map");
    map.iter()
        .map(|row| row.bytes().map(Tile::drawn).collect())
        .collect()
}

/// Joins neighbouring tiles of one key into as few rectangles as a simple
/// sweep finds, returned as ground corners with the map centred on the origin.
fn rectangles<K: PartialEq + Copy>(
    map: &[Vec<Tile>],
    key: impl Fn(&Tile) -> Option<K>,
) -> Vec<(K, Vec2, Vec2)> {
    let rows = map.len();
    let width = map.first().map_or(0, Vec::len);
    let origin = Vec2::new(width as f32, rows as f32) * TILE * -0.5;
    let mut used = vec![false; width * rows];
    let mut found = Vec::new();
    for top in 0..rows {
        for left in 0..width {
            let Some(wanted) = key(&map[top][left]) else {
                continue;
            };
            if used[top * width + left] {
                continue;
            }
            let free = |x: usize, y: usize, used: &[bool]| {
                key(&map[y][x]) == Some(wanted) && !used[y * width + x]
            };
            let mut right = left + 1;
            while right < width && free(right, top, &used) {
                right += 1;
            }
            let mut bottom = top + 1;
            while bottom < rows && (left..right).all(|x| free(x, bottom, &used)) {
                bottom += 1;
            }
            for y in top..bottom {
                used[y * width + left..y * width + right].fill(true);
            }
            let corner = |x: usize, y: usize| origin + Vec2::new(x as f32, y as f32) * TILE;
            found.push((wanted, corner(left, top), corner(right, bottom)));
        }
    }
    found
}

/// The upper half of every stair tile.
fn treads(map: &[Vec<Tile>]) -> impl Iterator<Item = Block> + '_ {
    let rows = map.len();
    let width = map.first().map_or(0, Vec::len);
    let origin = Vec2::new(width as f32, rows as f32) * TILE * -0.5;
    map.iter().enumerate().flat_map(move |(y, row)| {
        row.iter().enumerate().filter_map(move |(x, tile)| {
            let up = tile.stair?;
            let corner = origin + Vec2::new(x as f32, y as f32) * TILE;
            let (min, max) = tread(corner, up);
            Some(Block {
                min: Vec3::new(min.x, 0.0, min.y),
                max: Vec3::new(max.x, tile.floor + STEP, max.y),
                kind: BlockKind::Platform,
            })
        })
    })
}

/// Ground corners of the raised half of a stair tile.
pub fn tread(corner: Vec2, up: (i8, i8)) -> (Vec2, Vec2) {
    let lean = Vec2::new(f32::from(up.0), f32::from(up.1)) * TILE / 2.0;
    (
        corner + lean.max(Vec2::ZERO),
        corner + TILE + lean.min(Vec2::ZERO),
    )
}

/// The solid blocks of a map, standing on the ground.
pub fn blocks(map: &[Vec<Tile>]) -> Vec<Block> {
    rectangles(map, |t| t.solid.map(|kind| (kind, t.top)))
        .into_iter()
        .map(|((kind, height), min, max)| Block {
            min: Vec3::new(min.x, 0.0, min.y),
            max: Vec3::new(max.x, height, max.y),
            kind,
        })
        .chain(treads(map))
        .collect()
}

/// The slag pools of a map as centre and half extents on the ground plane.
pub fn pools(map: &[Vec<Tile>]) -> Vec<(Vec3, Vec2)> {
    rectangles(map, |t| t.slag.then_some(t.floor))
        .into_iter()
        .map(|(floor, min, max)| {
            let centre = (min + max) / 2.0;
            (Vec3::new(centre.x, floor, centre.y), (max - min) / 2.0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Equal neighbours become one block and the map is centred.
    #[test]
    fn equal_tiles_merge() {
        let blocks = blocks(&parse(&["####", "#11#", "#11#", "####"]));
        let platforms: Vec<_> = blocks
            .iter()
            .filter(|b| b.kind == BlockKind::Platform)
            .collect();
        assert_eq!(platforms.len(), 1);
        assert_eq!(platforms[0].min, Vec3::new(-2.0, 0.0, -2.0));
        assert_eq!(platforms[0].max, Vec3::new(2.0, STEP, 2.0));
        assert_eq!(blocks.len(), 5);
    }
}
