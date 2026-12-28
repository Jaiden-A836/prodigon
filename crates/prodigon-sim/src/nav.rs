//! A flow field toward the player, shared by every pursuing enemy.

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
};

use bevy::prelude::*;

use crate::{
    arena::{Arena, Block, BlockKind, Door},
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

/// Whether a spot is on top of a walkway.
fn on_deck(deck: &Block, at: Vec3) -> bool {
    at.xz().cmpge(deck.min.xz()).all()
        && at.xz().cmple(deck.max.xz()).all()
        && at.y > deck.max.y - 0.3
}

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
    /// Walkways, which the grid sees only the floor beneath.
    decks: Vec<Block>,
    /// Top of the walkway over each cell, or negative infinity.
    lid: Vec<f32>,
    /// The walkway the target stands on.
    aloft: Option<Block>,
    /// The next cell toward the goal, per cell.
    next: Vec<Option<usize>>,
    /// Path cost past which no route is kept.
    reach: u32,
    /// Working space of the search, kept between updates.
    cost: Vec<u32>,
    queue: BinaryHeap<Reverse<(u32, usize)>>,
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
            decks: arena
                .blocks
                .iter()
                .filter(|b| b.kind == BlockKind::Deck)
                .copied()
                .collect(),
            aloft: None,
            lid: vec![f32::NEG_INFINITY; count],
            cost: Vec::new(),
            queue: BinaryHeap::new(),
        };
        for cell in 0..count {
            let at = field.center(cell);
            field.height[cell] = arena.height_at(at.xz());
            field.lid[cell] = field
                .decks
                .iter()
                .filter(|d| on_deck(d, at.with_y(d.max.y)))
                .map(|d| d.max.y)
                .filter(|&top| top > field.height[cell] + STEP_HEIGHT)
                .fold(f32::NEG_INFINITY, f32::max);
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
        // Dropping onto a walkway lands on it, not on the floor beneath.
        let caught = rise < -STEP_HEIGHT
            && self.lid[to].is_finite()
            && self.height[from] >= self.lid[to] - STEP_HEIGHT;
        self.open[to] && !caught && (-DROP..=STEP_HEIGHT).contains(&rise)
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

    /// The floor cells beside a walkway at its own height.
    fn landings(&self, deck: &Block) -> impl Iterator<Item = usize> {
        let (low, high, top) = (deck.min.xz(), deck.max.xz(), deck.max.y);
        (0..self.open.len()).filter(move |&c| {
            let at = self.center(c).xz();
            let off = at.distance(at.clamp(low, high));
            self.open[c]
                && self.main[c]
                && off > 0.0
                && off <= 1.6
                && (self.height[c] - top).abs() <= STEP_HEIGHT
        })
    }

    pub fn update(&mut self, target: Vec3) {
        if self.open.is_empty() {
            return;
        }
        let mut goal = self.cell_of(target);
        self.aloft = self.decks.iter().find(|d| on_deck(d, target)).copied();
        // One on a walkway is reached by way of the stair that meets it.
        let landing = self.aloft.and_then(|deck| {
            let far = |c| self.center(c).xz().distance_squared(target.xz());
            self.landings(&deck)
                .min_by(|&a, &b| far(a).total_cmp(&far(b)))
        });
        if let Some(landing) = landing {
            goal = landing;
        } else if !(self.open[goal] && self.main[goal]) {
            // A goal on top of something is reached by way of the nearest floor.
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
        let mut cost = std::mem::take(&mut self.cost);
        let mut queue = std::mem::take(&mut self.queue);
        cost.clear();
        cost.resize(self.open.len(), u32::MAX);
        cost[goal] = 0;
        queue.push(Reverse((0, goal)));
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
        self.cost = cost;
        self.queue = queue;
    }

    /// Like [`NavField::direction`], eased away from the blocks beside it for a
    /// body wider than the field allows for.
    pub fn direction_for(&self, pos: Vec3, radius: f32) -> Option<Vec3> {
        let dir = self.direction(pos)?;
        if radius <= CLEARANCE {
            return Some(dir);
        }
        let cell = self.cell_of(pos);
        // A cell reaches half a metre from its middle.
        let reach = radius + 0.5;
        let mut away = Vec3::ZERO;
        for (dx, dy) in AROUND {
            // A wall's top counts as open floor, so ask about the step. Past
            // the grid's edge is the outer wall.
            let near = self.offset(cell, dx, dy);
            if near.is_some_and(|near| self.steps(cell, near)) {
                continue;
            }
            let block = self.center(cell) + Vec3::new(dx as f32, 0.0, dy as f32);
            let gap = (pos - block) * Vec3::new(1.0, 0.0, 1.0);
            let short = (reach - gap.length()).max(0.0) / reach;
            away += gap.normalize_or_zero() * short;
        }
        // Only ever aside or onward, never back along the route.
        away -= dir * away.dot(dir).min(0.0);
        (dir + away * 2.0).try_normalize()
    }

    /// Horizontal direction from `pos` along the field, if the field covers it.
    pub fn direction(&self, pos: Vec3) -> Option<Vec3> {
        if self.next.is_empty() {
            return None;
        }
        // On the walkway with the target there is nothing to route round.
        if self.aloft.is_some_and(|deck| on_deck(&deck, pos)) {
            return None;
        }
        // Up on some other walkway, make for where it lets off.
        if let Some(deck) = self.decks.iter().find(|d| on_deck(d, pos)) {
            let far = |c: usize| {
                let walk = self.center(c).xz().distance(pos.xz());
                let cost = self.cost.get(c).copied().unwrap_or(u32::MAX);
                walk + cost as f32 / 10.0
            };
            let off = self
                .landings(deck)
                .min_by(|&a, &b| far(a).total_cmp(&far(b)));
            if let Some(off) = off {
                return ((self.center(off) - pos) * Vec3::new(1.0, 0.0, 1.0)).try_normalize();
            }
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

    /// Someone on a walkway is followed up the stair that meets it.
    #[test]
    fn routes_climb_to_a_walkway() {
        let map = [
            "################",
            "#..............#",
            "#.1234567......#",
            "#..............#",
            "################",
        ];
        let mut arena = Arena::new("TEST", 0, &map);
        arena.add_blocks([Block {
            min: Vec3::new(2.0, 2.5, -1.0),
            max: Vec3::new(12.0, 2.8, 1.0),
            kind: BlockKind::Deck,
        }]);
        arena.player_start = Vec3::new(-13.0, 0.0, 0.0);
        let mut field = NavField::new(&arena);
        field.update(Vec3::new(10.0, 2.8, 0.0));
        let end = follow(&field, Vec3::new(8.0, 0.0, 2.0));
        assert!(end.x < 2.0 && end.x > -2.0, "ended at {end}");
    }

    /// A wide body is held further off a wall than the route runs.
    #[test]
    fn wide_bodies_keep_off_walls() {
        let map = ["######", "#....#", "#....#", "#....#", "######"];
        let arena = Arena::new("TEST", 0, &map);
        let mut field = NavField::new(&arena);
        // The first open row, from its western end to its eastern one.
        let start = (0..field.open.len())
            .find(|&c| field.main[c])
            .expect("floor");
        let row = field.split(start).1;
        let end = (start..field.open.len())
            .rfind(|&c| field.main[c] && field.split(c).1 == row)
            .expect("floor");
        field.update(field.center(end));
        let narrow = field
            .direction_for(field.center(start), 0.4)
            .expect("a route");
        let wide = field
            .direction_for(field.center(start), 1.2)
            .expect("a route");
        assert!(wide.z > narrow.z, "{wide} against {narrow}");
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
