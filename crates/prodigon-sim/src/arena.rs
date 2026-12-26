//! Arena modules: solid blocks and the points the director uses.

use bevy::{
    prelude::*,
    shape::{Aabb3d, RayCast3d},
};

/// Half extent of the square arena floor.
pub const HALF: f32 = 20.0;
const WALL_HEIGHT: f32 = 7.0;

/// What a solid block is, which decides how it looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    Wall,
    Pillar,
    Crate,
    Platform,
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

/// The layout of the module being fought in.
#[derive(Resource, Clone, Debug)]
pub struct Arena {
    pub name: &'static str,
    pub blocks: Vec<Block>,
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
    /// Wall torches.
    pub torches: Vec<Vec3>,
}

pub const LAYOUTS: u32 = 3;

impl Arena {
    /// The module used by a sector (sectors start at 1).
    pub fn for_sector(sector: u32) -> Self {
        use BlockKind::{Crate, Pillar, Platform};

        let mut blocks = walls();
        let mut add = |kind, x, z, w, h, d| blocks.push(Block::new(kind, x, z, w, h, d));
        let barrels: &[(f32, f32)];
        let pools: &[(f32, f32, f32, f32)];
        let name = match (sector.saturating_sub(1)) % LAYOUTS {
            0 => {
                for x in [-8.0, 8.0] {
                    for z in [-7.0, 7.0] {
                        add(Pillar, x, z, 2.0, WALL_HEIGHT, 2.0);
                    }
                }
                add(Crate, -3.0, -3.0, 2.0, 1.2, 2.0);
                add(Crate, 14.0, 4.0, 2.4, 2.4, 2.4);
                add(Crate, -14.0, -9.0, 2.4, 1.2, 4.0);
                add(Platform, -15.0, 14.0, 8.0, 0.4, 8.0);
                barrels = &[
                    (-5.0, -10.0),
                    (5.5, -10.5),
                    (11.0, 1.0),
                    (-11.5, 1.5),
                    (3.0, 3.5),
                ];
                pools = &[(15.5, -15.0, 6.0, 6.0)];
                "RELAY HALL"
            }
            1 => {
                for x in [-7.0, 7.0] {
                    add(Pillar, x, -8.0, 1.5, 3.5, 7.0);
                    add(Pillar, x, 6.0, 1.5, 3.5, 7.0);
                }
                add(Crate, 0.0, -1.0, 3.0, 1.2, 1.5);
                add(Crate, -15.0, 2.0, 2.0, 2.0, 2.0);
                add(Crate, 15.0, -3.0, 2.0, 2.0, 2.0);
                add(Platform, -16.0, -14.0, 6.0, 0.4, 6.0);
                add(Platform, 16.0, -14.0, 6.0, 0.4, 6.0);
                barrels = &[
                    (-3.5, -6.0),
                    (3.5, -6.0),
                    (-12.0, 9.0),
                    (12.0, 9.0),
                    (0.0, -10.0),
                ];
                pools = &[
                    (-12.0, -3.0, 4.0, 9.0),
                    (12.0, -3.0, 4.0, 9.0),
                    (0.0, 8.0, 5.0, 3.0),
                ];
                "FURNACE LANES"
            }
            _ => {
                add(Platform, 0.0, -2.0, 10.0, 0.4, 10.0);
                add(Platform, 0.0, -2.0, 6.0, 0.8, 6.0);
                for (x, z) in [(-12.0, -12.0), (12.0, -12.0), (-12.0, 8.0), (12.0, 8.0)] {
                    add(Pillar, x, z, 3.0, WALL_HEIGHT, 3.0);
                }
                add(Crate, -6.0, 11.0, 4.0, 1.2, 1.5);
                add(Crate, 6.0, 11.0, 4.0, 1.2, 1.5);
                barrels = &[(-8.0, -9.0), (8.0, -9.0), (-9.0, 4.0), (9.0, 4.0)];
                pools = &[(-16.0, -2.0, 4.0, 10.0), (16.0, -2.0, 4.0, 10.0)];
                "GANTRY CORE"
            }
        };

        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        Self {
            name,
            blocks,
            player_start: at(0.0, 16.0),
            gates: [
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
            ],
            anchor_posts: vec![at(0.0, -11.0), at(12.0, 0.0), at(-12.0, 0.0)],
            terminal: at(0.0, -18.8),
            vents: vec![at(-4.0, 4.0), at(10.0, -4.0), at(-10.0, -15.0)],
            barrels: barrels.iter().map(|&(x, z)| at(x, z)).collect(),
            pools: pools
                .iter()
                .map(|&(x, z, w, d)| (at(x, z), Vec2::new(w, d) / 2.0))
                .collect(),
            torches: [-13.0, -5.0, 5.0, 13.0]
                .iter()
                .flat_map(|&v| {
                    let edge = HALF - 0.25;
                    [
                        Vec3::new(v, 3.0, -edge),
                        Vec3::new(v, 3.0, edge),
                        Vec3::new(-edge, 3.0, v),
                        Vec3::new(edge, 3.0, v),
                    ]
                })
                .collect(),
        }
    }

    /// Distance to the first block or the floor along a ray.
    pub fn raycast(&self, origin: Vec3, dir: Dir3, max: f32) -> Option<f32> {
        let ray = RayCast3d::new(origin, dir, max);
        let floor = (dir.y < 0.0)
            .then(|| -origin.y / dir.y)
            .filter(|d| (0.0..=max).contains(d));
        self.blocks
            .iter()
            .filter_map(|b| ray.aabb_intersection_at(&b.aabb()))
            .chain(floor)
            .min_by(f32::total_cmp)
    }

    /// Like [`Arena::raycast`], with the normal of the surface that was struck.
    pub fn surface(&self, origin: Vec3, dir: Dir3, max: f32) -> Option<(f32, Vec3)> {
        let distance = self.raycast(origin, dir, max)?;
        let point = origin + *dir * distance;
        let mut best = (point.y.abs(), Vec3::Y);
        for block in &self.blocks {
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

    /// Whether a point on the ground lies in a slag pool.
    pub fn in_slag(&self, at: Vec3) -> bool {
        at.y < 0.15
            && self.pools.iter().any(|(centre, half)| {
                (at.x - centre.x).abs() < half.x && (at.z - centre.z).abs() < half.y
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

/// The four outer walls shared by every layout.
fn walls() -> Vec<Block> {
    let span = HALF * 2.0 + 2.0;
    [
        (0.0, -HALF - 0.5, span, 1.0),
        (0.0, HALF + 0.5, span, 1.0),
        (-HALF - 0.5, 0.0, 1.0, span),
        (HALF + 0.5, 0.0, 1.0, span),
    ]
    .into_iter()
    .map(|(x, z, w, d)| Block::new(BlockKind::Wall, x, z, w, WALL_HEIGHT, d))
    .collect()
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
}
