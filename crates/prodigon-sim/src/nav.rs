//! A flow field toward the player, shared by every pursuing enemy.

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
};

use bevy::prelude::*;

use crate::{
    arena::{Arena, Door},
    tuning::player::STEP_HEIGHT,
};

/// Clearance kept from blocks when marking cells as walkable.
const CLEARANCE: f32 = 0.45;
/// The highest ledge an enemy steps off.
const DROP: f32 = 3.0;
/// Routes longer than this are not worked out; ten per metre.
const REACH: u32 = 3000;
const AROUND: [(i32, i32); 8] = [
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
];

/// Shared directions that lead enemies around blocks to the player, on a grid
/// of one metre cells.
#[derive(Resource, Default)]
pub struct NavField {
    origin: Vec2,
    cols: i32,
    rows: i32,
    /// Height of the surface in each cell.
    height: Vec<f32>,
    open: Vec<bool>,
    /// Cells that can be walked to from where the level starts.
    main: Vec<bool>,
    goal: Option<usize>,
    /// The next cell toward the goal, per cell.
    next: Vec<Option<usize>>,
    /// Path cost past which no route is kept.
    reach: u32,
}

impl NavField {
    pub fn new(arena: &Arena) -> Self {
        let size = (arena.max - arena.min).ceil().max(Vec2::ONE);
        let (cols, rows) = (size.x as i32, size.y as i32);
        let count = (cols * rows) as usize;
        let mut field = Self {
            reach: REACH,
            origin: arena.min,
            cols,
            rows,
            height: vec![0.0; count],
            open: vec![false; count],
            main: vec![false; count],
            goal: None,
            next: vec![None; count],
        };
        for cell in 0..count {
            field.height[cell] = arena.height_at(field.center(cell).xz());
        }
        // Reach is judged with every door open, since doors only delay.
        field.block(arena, |_| false);
        field.main = field.connected(field.cell_of(arena.player_start));
        field.refresh(arena);
        field
    }

    /// Works out again which cells are free, after a door has moved.
    pub fn refresh(&mut self, arena: &Arena) {
        // Unlocked doors open for whoever walks up to them.
        self.block(arena, |door| door.locked && !door.open);
    }

    /// Whether this spot can be walked to from the start.
    pub fn walkable(&self, at: Vec3) -> bool {
        self.main.get(self.cell_of(at)).copied().unwrap_or(false)
    }

    fn block(&mut self, arena: &Arena, shut: impl Fn(&Door) -> bool) {
        for cell in 0..self.open.len() {
            let at = self.center(cell).xz();
            let (low, high) = (at - CLEARANCE, at + CLEARANCE);
            let ceiling = self.height[cell] + STEP_HEIGHT;
            let doors = arena.doors.iter().filter(|d| shut(d)).map(|d| &d.block);
            // What hangs clear overhead is walked under.
            let head = self.height[cell] + 2.0;
            self.open[cell] = !arena.fixed(low, high).chain(doors).any(|b| {
                b.max.y > ceiling
                    && b.min.y < head
                    && at.x > b.min.x - CLEARANCE
                    && at.x < b.max.x + CLEARANCE
                    && at.y > b.min.z - CLEARANCE
                    && at.y < b.max.z + CLEARANCE
            });
        }
        self.goal = None;
    }

    fn cell_of(&self, pos: Vec3) -> usize {
        let at = (pos.xz() - self.origin).floor();
        let x = (at.x as i32).clamp(0, self.cols - 1);
        let y = (at.y as i32).clamp(0, self.rows - 1);
        (y * self.cols + x) as usize
    }

    fn center(&self, cell: usize) -> Vec3 {
        let (x, y) = self.split(cell);
        let at = self.origin + Vec2::new(x as f32, y as f32) + 0.5;
        Vec3::new(at.x, 0.0, at.y)
    }

    fn split(&self, cell: usize) -> (i32, i32) {
        (cell as i32 % self.cols, cell as i32 / self.cols)
    }

    fn offset(&self, cell: usize, dx: i32, dy: i32) -> Option<usize> {
        let (x, y) = self.split(cell);
        let (x, y) = (x + dx, y + dy);
        ((0..self.cols).contains(&x) && (0..self.rows).contains(&y))
            .then(|| (y * self.cols + x) as usize)
    }

    /// Whether an enemy can go from one cell onto a neighbouring one.
    fn steps(&self, from: usize, to: usize) -> bool {
        let rise = self.height[to] - self.height[from];
        self.open[to] && (-DROP..=STEP_HEIGHT).contains(&rise)
    }

    /// A move in one of the eight directions, never cutting across a corner.
    fn walk(&self, from: usize, dx: i32, dy: i32) -> Option<usize> {
        let to = self.offset(from, dx, dy)?;
        let sides = dx == 0
            || dy == 0
            || [(dx, 0), (0, dy)]
                .into_iter()
                .all(|(x, y)| self.offset(from, x, y).is_some_and(|s| self.steps(from, s)));
        (sides && self.steps(from, to)).then_some(to)
    }

    fn connected(&self, start: usize) -> Vec<bool> {
        let mut seen = vec![false; self.open.len()];
        seen[start] = true;
        let mut queue = VecDeque::from([start]);
        while let Some(cell) = queue.pop_front() {
            for (dx, dy) in AROUND {
                if let Some(to) = self.walk(cell, dx, dy)
                    && !seen[to]
                {
                    seen[to] = true;
                    queue.push_back(to);
                }
            }
        }
        seen
    }

    /// Points the field at a new target position.
    /// Routes from any distance, for something crossing a whole level.
    pub fn unlimited(mut self) -> Self {
        self.reach = u32::MAX;
        self.goal = None;
        self
    }

    pub fn update(&mut self, target: Vec3) {
        if self.open.is_empty() {
            return;
        }
        let mut goal = self.cell_of(target);
        // A goal on top of something is reached by way of the nearest floor.
        if !(self.open[goal] && self.main[goal]) {
            let (gx, gy) = self.split(goal);
            goal = (0..self.open.len())
                .filter(|&c| self.open[c] && self.main[c])
                .min_by_key(|&c| {
                    let (x, y) = self.split(c);
                    (x - gx).pow(2) + (y - gy).pow(2)
                })
                .unwrap_or(goal);
        }
        if self.goal == Some(goal) {
            return;
        }
        self.goal = Some(goal);
        self.next.fill(None);
        let mut cost = vec![u32::MAX; self.open.len()];
        cost[goal] = 0;
        let mut queue = BinaryHeap::from([Reverse((0, goal))]);
        while let Some(Reverse((so_far, cell))) = queue.pop() {
            if so_far > cost[cell] {
                continue;
            }
            for (dx, dy) in AROUND {
                let Some(from) = self.offset(cell, dx, dy) else {
                    continue;
                };
                // The search runs backwards, so ask whether `from` leads here.
                if self.walk(from, -dx, -dy) != Some(cell) {
                    continue;
                }
                let total = so_far + if dx != 0 && dy != 0 { 14 } else { 10 };
                if total <= self.reach && total < cost[from] {
                    cost[from] = total;
                    self.next[from] = Some(cell);
                    queue.push(Reverse((total, from)));
                }
            }
        }
    }

    /// Horizontal direction from `pos` along the field, if the field covers it.
    pub fn direction(&self, pos: Vec3) -> Option<Vec3> {
        if self.next.is_empty() {
            return None;
        }
        let next = self.next[self.cell_of(pos)]?;
        if Some(next) == self.goal {
            return None;
        }
        let delta = (self.center(next) - pos) * Vec3::new(1.0, 0.0, 1.0);
        delta.try_normalize()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cells visited by following the field, ending where it stops.
    fn follow(field: &NavField, from: Vec3) -> Vec3 {
        let mut pos = from;
        for _ in 0..200 {
            let Some(dir) = field.direction(pos) else {
                break;
            };
            pos += dir * 0.5;
        }
        pos
    }

    /// Stairs are climbed and a ledge too high to step onto is not.
    #[test]
    fn routes_climb_stairs_only() {
        let map = [
            "##########",
            "#........#",
            "#.123333.#",
            "#........#",
            "##########",
        ];
        let mut arena = Arena::new("TEST", 0, &map);
        arena.player_start = Vec3::new(-7.0, 0.0, 0.0);
        let mut field = NavField::new(&arena);
        let top = Vec3::new(3.0, 1.2, 0.0);
        field.update(top);
        let end = follow(&field, arena.player_start);
        assert!(end.distance(top.with_y(0.0)) < 2.0, "ended at {end}");
        // The first step up from the floor is the west end of the stairs.
        let from_south = Vec3::new(3.0, 0.0, 2.0);
        let dir = field.direction(from_south).expect("a route");
        assert!(dir.x < 0.0, "went {dir} instead of toward the stairs");
    }
}
