//! The geometry of a generated level. It is built from the tile map, in chunks,
//! and each chunk is lit only by what is near it.

use bevy::prelude::*;
use prodigon_sim::arena::{Arena, BlockKind, tiles};

use super::{CEILING, Light, bake, theme};
use crate::render::{
    geometry::{Face, MeshBuilder},
    textures::Tex,
};

/// Tiles along one side of a chunk.
const CHUNK: usize = 10;
/// Height at which a solid tile reaches the ceiling.
const FULL: f32 = 6.9;

/// One mesh and the texture it wears.
pub struct Piece {
    pub mesh: Mesh,
    pub texture: Tex,
}

/// Height of a tile and what it is made of.
fn tile(arena: &Arena, x: usize, y: usize) -> (f32, Option<BlockKind>) {
    match arena.map.get(y).and_then(|row| row.get(x)) {
        Some(&mark) => tiles::solid(mark).map_or((0.0, None), |(kind, h)| (h, Some(kind))),
        None => (7.0, Some(BlockKind::Wall)),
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
            let (height, kind) = tile(arena, x, y);
            let at = corner(arena, x, y);
            let low = Vec3::new(at.x, 0.0, at.y);
            let high = low + Vec3::new(tiles::TILE, 0.0, tiles::TILE);
            if height < FULL {
                match kind {
                    None => floor.face(low - Vec3::Y, high, Face::Up, 1.0, 3.0, lit),
                    Some(kind) => walls[slot(kind)].face(
                        low,
                        high + Vec3::Y * height,
                        Face::Up,
                        1.0,
                        2.0,
                        lit,
                    ),
                }
                ceiling.face(
                    low + Vec3::Y * CEILING,
                    high + Vec3::Y * (CEILING + 1.0),
                    Face::Down,
                    2.0,
                    4.0,
                    dim,
                );
            }
            let Some(kind) = kind else { continue };
            // Only the sides that stand above a neighbour can be seen.
            let sides = [
                (Face::East, x + 1, y),
                (Face::West, x.wrapping_sub(1), y),
                (Face::South, x, y + 1),
                (Face::North, x, y.wrapping_sub(1)),
            ];
            for (face, nx, ny) in sides {
                let beside = tile(arena, nx, ny).0;
                if beside >= height {
                    continue;
                }
                let reach = if height >= FULL { CEILING } else { height };
                let from = low + Vec3::Y * beside;
                let to = high + Vec3::Y * reach;
                walls[slot(kind)].face(from, to, face, 1.0, 2.0, lit);
                if height >= FULL {
                    let lip = Vec3::new(0.06, 0.0, 0.06);
                    let base = (high + lip).with_y(beside + 0.45);
                    skirting.face(from - lip, base, face, 1.0, 2.0, lit);
                    let under = (low - lip).with_y(height - 0.35);
                    let over = (high + lip).with_y(height - 0.01);
                    cornice.face(under, over, face, 1.0, 2.0, lit);
                }
            }
        }
    }
    let [wall, pillar, crates, platform] = walls;
    let theme = theme::of(arena.name);
    for (builder, texture) in [
        (floor, theme.floor),
        (ceiling, Tex::Plate),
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
            });
        }
    }
}
