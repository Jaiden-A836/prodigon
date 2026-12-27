//! A coarse lookup from a patch of ground to the blocks that touch it.

use bevy::prelude::*;

use super::Block;

const CELL: f32 = 4.0;

/// Block indices per cell. A block that spans cells is listed in each.
#[derive(Clone, Debug, Default)]
pub struct Grid {
    origin: Vec2,
    cols: usize,
    rows: usize,
    cells: Vec<Vec<u32>>,
}

impl Grid {
    pub fn new(blocks: &[Block]) -> Self {
        let mut min = Vec2::splat(f32::MAX);
        let mut max = Vec2::splat(f32::MIN);
        for block in blocks {
            min = min.min(block.min.xz());
            max = max.max(block.max.xz());
        }
        if blocks.is_empty() {
            return Self::default();
        }
        let size = ((max - min) / CELL).ceil().max(Vec2::ONE);
        let mut grid = Self {
            origin: min,
            cols: size.x as usize,
            rows: size.y as usize,
            cells: vec![Vec::new(); size.x as usize * size.y as usize],
        };
        for (index, block) in blocks.iter().enumerate() {
            for cell in grid.span(block.min.xz(), block.max.xz()) {
                grid.cells[cell].push(index as u32);
            }
        }
        grid
    }

    /// The cells under a rectangle, clamped to the grid.
    fn span(&self, min: Vec2, max: Vec2) -> impl Iterator<Item = usize> + use<> {
        let cols = self.cols;
        let at = |v: f32, len: usize| ((v / CELL).floor().max(0.0) as usize).min(len.max(1) - 1);
        let (low, high) = (min - self.origin, max - self.origin);
        let across = at(low.x, cols)..=at(high.x, cols);
        let down = at(low.y, self.rows)..=at(high.y, self.rows);
        down.flat_map(move |y| across.clone().map(move |x| y * cols + x))
    }

    /// Indices of the blocks that may touch a rectangle; some can repeat.
    pub fn near(&self, min: Vec2, max: Vec2) -> impl Iterator<Item = usize> {
        self.span(min, max)
            .filter_map(|cell| self.cells.get(cell))
            .flatten()
            .map(|&index| index as usize)
    }
}
