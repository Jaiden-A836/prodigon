//! The geometry of a generated level. It is built from the tile map, in chunks,
//! and each chunk is lit only by what is near it.

use bevy::prelude::*;
use prodigon_sim::arena::{
    Arena, BlockKind, RoomKind,
    tiles::{self, Tile},
};

use super::{Light, bake, theme};
use crate::render::{
    geometry::{Face, MeshBuilder},
    textures::Tex,
};

/// Tiles along one side of a chunk.
const CHUNK: usize = 20;

/// One mesh and the texture it wears.
pub struct Piece {
    pub mesh: Mesh,
    pub texture: Tex,
    /// A see-through, rippling surface.
    pub water: bool,
}

/// The tile at a column and row, rock beyond the edge.
fn tile(arena: &Arena, x: usize, y: usize) -> Tile {
    arena
        .map
        .get(y)
        .and_then(|row| row.get(x))
        .copied()
        .unwrap_or(Tile::ROCK)
}

/// The height of the surface seen looking down on a tile.
fn surface(tile: Tile) -> f32 {
    if tile.solid.is_some() {
        tile.top
    } else {
        tile.floor
    }
}

/// Ground position of a tile's low corner.
fn corner(arena: &Arena, x: usize, y: usize) -> Vec2 {
    arena.min - Vec2::splat(tiles::TILE) + Vec2::new(x as f32, y as f32) * tiles::TILE
}

/// Builds every chunk of the level.
pub fn build(arena: &Arena, lights: &[Light]) -> Vec<Piece> {
    let rows = arena.map.len();
    let cols = arena.map.first().map_or(0, Vec::len);
    let mut pieces = Vec::new();
    for top in (0..rows).step_by(CHUNK) {
        for left in (0..cols).step_by(CHUNK) {
            chunk(arena, lights, left, top, &mut pieces);
        }
    }
    // Walkways are not in the tiles.
    let mut decks = MeshBuilder::default();
    for block in arena.blocks.iter().filter(|b| b.kind == BlockKind::Deck) {
        let middle = (block.min + block.max) / 2.0;
        let span = (block.max - block.min).max_element();
        let near: Vec<Light> = lights
            .iter()
            .filter(|l| l.pos.distance(middle) < l.range + span)
            .copied()
            .collect();
        for face in Face::ALL {
            decks.face(block.min, block.max, face, 1.0, 2.0, |p, n| {
                bake(arena, &near, p, n)
            });
        }
    }
    if !decks.is_empty() {
        pieces.push(Piece {
            mesh: decks.build(),
            texture: theme::of(arena.name).texture(BlockKind::Deck),
            water: false,
        });
    }
    pieces
}

fn chunk(arena: &Arena, lights: &[Light], left: usize, top: usize, out: &mut Vec<Piece>) {
    let span = CHUNK as f32 * tiles::TILE;
    let middle = corner(arena, left, top) + Vec2::splat(span / 2.0);
    let near: Vec<Light> = lights
        .iter()
        .filter(|l| l.pos.xz().distance(middle) < l.range + span * 0.75)
        .copied()
        .collect();
    let lit = |p: Vec3, n: Vec3| bake(arena, &near, p, n);
    let dim = |p: Vec3, n: Vec3| {
        let [r, g, b, torch] = bake(arena, &near, p, n);
        [r * 0.45, g * 0.45, b * 0.45, torch * 0.45]
    };

    let mut floor = MeshBuilder::default();
    let mut ceiling = MeshBuilder::default();
    let mut sky = MeshBuilder::default();
    let mut water = MeshBuilder::default();
    // Every other hall has lost its roof.
    let open_to_sky = |at: Vec3| {
        arena
            .rooms
            .iter()
            .any(|r| r.kind == RoomKind::Large && r.depth.is_multiple_of(2) && r.contains(at, 0.0))
    };
    let mut walls: [MeshBuilder; 4] = Default::default();
    let mut skirting = MeshBuilder::default();
    let mut cornice = MeshBuilder::default();
    let kinds = [
        BlockKind::Wall,
        BlockKind::Pillar,
        BlockKind::Crate,
        BlockKind::Platform,
    ];
    let slot = |kind: BlockKind| kinds.iter().position(|&k| k == kind).unwrap_or(0);

    for y in top..(top + CHUNK).min(arena.map.len()) {
        for x in left..(left + CHUNK).min(arena.map[y].len()) {
            let here = tile(arena, x, y);
            let at = corner(arena, x, y);
            let low = Vec3::new(at.x, 0.0, at.y);
            let high = low + Vec3::new(tiles::TILE, 0.0, tiles::TILE);
            if !here.full() {
                let up = surface(here);
                let (from, to) = (low + Vec3::Y * (up - 1.0), high + Vec3::Y * up);
                match here.solid {
                    // Raised floors wear the floor, not the step.
                    None | Some(BlockKind::Platform) => {
                        floor.face(from, to, Face::Up, 1.0, 3.0, lit);
                    }
                    Some(kind) => walls[slot(kind)].face(from, to, Face::Up, 1.0, 2.0, lit),
                }
                if open_to_sky(low + Vec3::new(1.0, 0.0, 1.0)) {
                    sky.face(
                        low + Vec3::Y * here.ceil,
                        high + Vec3::Y * (here.ceil + 1.0),
                        Face::Down,
                        2.0,
                        4.0,
                        |_, _| [1.0, 1.0, 1.0, 0.0],
                    );
                } else {
                    ceiling.face(
                        low + Vec3::Y * here.ceil,
                        high + Vec3::Y * (here.ceil + 1.0),
                        Face::Down,
                        2.0,
                        4.0,
                        dim,
                    );
                }
            }
            if let Some(surface) = here.water {
                water.face(
                    low + Vec3::Y * (surface - 1.0),
                    high + Vec3::Y * surface,
                    Face::Up,
                    2.0,
                    4.0,
                    lit,
                );
            }
            if let Some(up) = here.stair {
                let (min, max) = tiles::tread(at, up);
                let top = here.floor + tiles::STEP;
                let from = Vec3::new(min.x, here.floor, min.y);
                let to = Vec3::new(max.x, top, max.y);
                for face in Face::ALL {
                    walls[slot(BlockKind::Platform)].face(from, to, face, 1.0, 2.0, lit);
                }
                let lip = Vec3::new(0.05, 0.0, 0.05);
                let under = (from - lip).with_y(top - 0.09);
                let over = (to + lip).with_y(top - 0.005);
                for face in [Face::East, Face::West, Face::South, Face::North] {
                    cornice.face(under, over, face, 1.0, 2.0, lit);
                }
            }
            let sides = [
                (Face::East, x + 1, y),
                (Face::West, x.wrapping_sub(1), y),
                (Face::South, x, y + 1),
                (Face::North, x, y.wrapping_sub(1)),
            ];
            for (face, nx, ny) in sides {
                let beside = tile(arena, nx, ny);
                if beside.full() {
                    continue;
                }
                let base = surface(beside);
                // Whatever of this tile stands above the neighbour.
                if let Some(kind) = here.solid {
                    let reach = here.top.min(beside.ceil);
                    if reach > base {
                        let from = low + Vec3::Y * base;
                        let to = high + Vec3::Y * reach;
                        walls[slot(kind)].face(from, to, face, 1.0, 2.0, lit);
                        // A nosing picks out each step and ledge.
                        if kind == BlockKind::Platform {
                            let lip = Vec3::new(0.05, 0.0, 0.05);
                            let under = (low - lip).with_y(reach - 0.09);
                            let over = (high + lip).with_y(reach - 0.005);
                            cornice.face(under, over, face, 1.0, 2.0, lit);
                        }
                    }
                    if here.full() {
                        let lip = Vec3::new(0.06, 0.0, 0.06);
                        let edge = (high + lip).with_y(base + 0.45);
                        skirting.face((low - lip).with_y(base), edge, face, 1.0, 2.0, lit);
                        let under = (low - lip).with_y(beside.ceil - 0.35);
                        let over = (high + lip).with_y(beside.ceil - 0.01);
                        cornice.face(under, over, face, 1.0, 2.0, lit);
                        continue;
                    }
                }
                // The wall left over a lower roof, seen from the taller side.
                if !here.full() && beside.ceil > here.ceil {
                    let from = low + Vec3::Y * here.ceil.max(base);
                    let to = high + Vec3::Y * beside.ceil;
                    walls[slot(BlockKind::Wall)].face(from, to, face, 1.0, 2.0, lit);
                    cornice.face(
                        (low - Vec3::new(0.06, 0.0, 0.06)).with_y(here.ceil),
                        (high + Vec3::new(0.06, 0.0, 0.06)).with_y(here.ceil + 0.3),
                        face,
                        1.0,
                        2.0,
                        lit,
                    );
                }
            }
        }
    }
    let [wall, pillar, crates, platform] = walls;
    let theme = theme::of(arena.name);
    for (builder, texture) in [
        (floor, theme.floor),
        (ceiling, Tex::Plate),
        (sky, Tex::Sky),
        (wall, theme.texture(BlockKind::Wall)),
        (pillar, theme.texture(BlockKind::Pillar)),
        (crates, theme.texture(BlockKind::Crate)),
        (platform, theme.texture(BlockKind::Platform)),
        (skirting, Tex::Plate),
        (cornice, Tex::Rust),
    ] {
        if !builder.is_empty() {
            out.push(Piece {
                mesh: builder.build(),
                texture,
                water: false,
            });
        }
    }
    if !water.is_empty() {
        out.push(Piece {
            mesh: water.build(),
            texture: Tex::Water,
            water: true,
        });
    }
}
