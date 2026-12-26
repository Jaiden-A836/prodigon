//! A flow field toward the player, shared by every pursuing enemy.

use bevy::prelude::*;
use pathfinding::prelude::dijkstra_all;

use crate::arena::{Arena, HALF};

const CELLS: i32 = (HALF as i32) * 2;
/// Clearance kept from blocks when marking cells as walkable.
const CLEARANCE: f32 = 0.45;

type Cell = (i32, i32);

fn cell_of(pos: Vec3) -> Cell {
    let index = |v: f32| ((v + HALF).floor() as i32).clamp(0, CELLS - 1);
    (index(pos.x), index(pos.z))
}

fn center(cell: Cell) -> Vec3 {
    Vec3::new(cell.0 as f32 - HALF + 0.5, 0.0, cell.1 as f32 - HALF + 0.5)
}

/// Shared directions that lead enemies around blocks to the player.
#[derive(Resource, Default)]
pub struct NavField {
    open: Vec<bool>,
    goal: Option<Cell>,
    /// The next cell toward the goal, per cell.
    next: Vec<Option<Cell>>,
}

fn index(cell: Cell) -> usize {
    (cell.1 * CELLS + cell.0) as usize
}

impl NavField {
    pub fn new(arena: &Arena) -> Self {
        let open = (0..CELLS * CELLS)
            .map(|i| {
                let c = center((i % CELLS, i / CELLS));
                !arena.blocks.iter().any(|b| {
                    b.max.y > 0.5
                        && c.x > b.min.x - CLEARANCE
                        && c.x < b.max.x + CLEARANCE
                        && c.z > b.min.z - CLEARANCE
                        && c.z < b.max.z + CLEARANCE
                })
            })
            .collect();
        Self {
            open,
            goal: None,
            next: vec![None; (CELLS * CELLS) as usize],
        }
    }

    /// Points the field at a new target position.
    pub fn update(&mut self, target: Vec3) {
        let goal = cell_of(target);
        if self.goal == Some(goal) {
            return;
        }
        self.goal = Some(goal);
        self.next.fill(None);
        let open = &self.open;
        let passable =
            |c: Cell| (0..CELLS).contains(&c.0) && (0..CELLS).contains(&c.1) && open[index(c)];
        // A goal on top of something is reached by way of the nearest floor.
        let start = if passable(goal) {
            goal
        } else {
            (0..CELLS * CELLS)
                .map(|i| (i % CELLS, i / CELLS))
                .filter(|&c| passable(c))
                .min_by_key(|c| (c.0 - goal.0).pow(2) + (c.1 - goal.1).pow(2))
                .unwrap_or(goal)
        };
        let reached = dijkstra_all(&start, |&(x, y)| {
            let mut out = Vec::with_capacity(8);
            for dx in -1..=1 {
                for dy in -1..=1 {
                    let to = (x + dx, y + dy);
                    let diagonal = dx != 0 && dy != 0;
                    let cuts_corner = diagonal && !(passable((x + dx, y)) && passable((x, y + dy)));
                    if (dx, dy) != (0, 0) && passable(to) && !cuts_corner {
                        out.push((to, if diagonal { 14 } else { 10 }));
                    }
                }
            }
            out
        });
        for (cell, (parent, _)) in reached {
            self.next[index(cell)] = Some(parent);
        }
    }

    /// Horizontal direction from `pos` along the field, if the field covers it.
    pub fn direction(&self, pos: Vec3) -> Option<Vec3> {
        let next = (*self.next.get(index(cell_of(pos)))?)?;
        if Some(next) == self.goal {
            return None;
        }
        let delta = (center(next) - pos) * Vec3::new(1.0, 0.0, 1.0);
        delta.try_normalize()
    }
}
