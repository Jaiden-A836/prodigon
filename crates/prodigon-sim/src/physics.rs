//! Kinematic box bodies moving against the arena.

use bevy::{prelude::*, shape::Aabb3d};

use crate::{
    arena::{Arena, Block},
    tuning::player::STEP_HEIGHT,
};

/// The box of a body standing with its feet at `pos`.
pub fn body_aabb(pos: Vec3, radius: f32, height: f32) -> Aabb3d {
    Aabb3d {
        min: (pos - Vec3::new(radius, 0.0, radius)).into(),
        max: (pos + Vec3::new(radius, height, radius)).into(),
    }
}

/// What a body ran into during a move.
#[derive(Clone, Copy, Debug, Default)]
pub struct Moved {
    pub grounded: bool,
    pub blocked: bool,
}

const SKIN: f32 = 0.001;

/// Moves one axis at a time, stepping up low ledges and sliding along walls.
/// The velocity component of a blocked axis is cleared.
pub fn move_body(
    arena: &Arena,
    pos: &mut Vec3,
    velocity: &mut Vec3,
    radius: f32,
    height: f32,
    dt: f32,
) -> Moved {
    let mut moved = Moved::default();
    depenetrate(arena, pos, radius, height);

    for axis in [0, 2] {
        let delta = velocity[axis] * dt;
        if delta == 0.0 {
            continue;
        }
        pos[axis] += delta;
        while let Some(block) = hit(arena, *pos, radius, height) {
            let rise = block.max.y - pos.y;
            let top = *pos + Vec3::Y * (rise + SKIN);
            if rise <= STEP_HEIGHT && !collides(arena, top, radius, height) {
                *pos = top;
                continue;
            }
            pos[axis] = if delta > 0.0 {
                block.min[axis] - radius - SKIN
            } else {
                block.max[axis] + radius + SKIN
            };
            velocity[axis] = 0.0;
            moved.blocked = true;
        }
    }

    let head = pos.y + height;
    pos.y += velocity.y * dt;
    // The roof stops a rise from below. A body already over a lower one, on a
    // ledge or a wall top, is left where it is.
    let ceil = arena.tile(*pos).ceil;
    if velocity.y > 0.0 && head <= ceil && pos.y + height > ceil {
        pos.y = ceil - height;
        velocity.y = 0.0;
    }
    for block in around(arena, *pos, radius) {
        if !overlaps(*pos, radius, height, block.min, block.max) {
            continue;
        }
        if velocity.y <= 0.0 {
            pos.y = block.max.y;
            moved.grounded = true;
        } else {
            pos.y = block.min.y - height - SKIN;
        }
        velocity.y = 0.0;
    }
    if pos.y <= 0.0 {
        pos.y = 0.0;
        velocity.y = velocity.y.max(0.0);
        moved.grounded = true;
    }
    moved
}

/// Puts a body that was shoved into a block back out by the shortest way, so
/// that the sweep below never mistakes it for a head-on hit and snaps it to the
/// far end of a wall.
pub(crate) fn depenetrate(arena: &Arena, pos: &mut Vec3, radius: f32, height: f32) {
    // Collected first, since each push changes where the body is.
    let near: Vec<&Block> = around(arena, *pos, radius).collect();
    for block in near {
        if !overlaps(*pos, radius, height, block.min, block.max) {
            continue;
        }
        let rise = block.max.y - pos.y;
        let top = *pos + Vec3::Y * (rise + SKIN);
        if rise <= STEP_HEIGHT && !collides(arena, top, radius, height) {
            *pos = top;
            continue;
        }
        let exits = [
            (0, block.min.x - radius - SKIN - pos.x),
            (0, block.max.x + radius + SKIN - pos.x),
            (2, block.min.z - radius - SKIN - pos.z),
            (2, block.max.z + radius + SKIN - pos.z),
        ];
        let (axis, shift) = exits
            .into_iter()
            .fold(exits[0], |a, b| if b.1.abs() < a.1.abs() { b } else { a });
        pos[axis] += shift;
    }
}

/// Whether a body at this spot would overlap any block.
pub fn collides(arena: &Arena, pos: Vec3, radius: f32, height: f32) -> bool {
    hit(arena, pos, radius, height).is_some()
}

/// Solids that could touch a body standing at `pos`.
fn around(arena: &Arena, pos: Vec3, radius: f32) -> impl Iterator<Item = &Block> {
    arena.solids(pos.xz() - radius, pos.xz() + radius)
}

/// A solid the body overlaps.
fn hit(arena: &Arena, pos: Vec3, radius: f32, height: f32) -> Option<&Block> {
    around(arena, pos, radius).find(|b| overlaps(pos, radius, height, b.min, b.max))
}

fn overlaps(pos: Vec3, radius: f32, height: f32, min: Vec3, max: Vec3) -> bool {
    pos.x + radius > min.x
        && pos.x - radius < max.x
        && pos.z + radius > min.z
        && pos.z - radius < max.z
        && pos.y + height > min.y
        && pos.y < max.y
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing is thrown up through the roof.
    #[test]
    fn a_rising_body_stops_at_the_ceiling() {
        let arena = Arena::new("TEST", 0, &["#####", "#...#", "#####"]);
        let mut pos = Vec3::ZERO;
        let ceil = arena.tile(pos).ceil;
        let mut velocity = Vec3::Y * 40.0;
        for _ in 0..60 {
            move_body(&arena, &mut pos, &mut velocity, 0.35, 1.8, 1.0 / 60.0);
            assert!(pos.y + 1.8 <= ceil + SKIN, "rose to {pos}");
        }
    }

    /// A body shoved into a wall slides along it and stays inside the arena.
    #[test]
    fn a_shoved_body_stays_in_the_arena() {
        let arena = Arena::for_sector(1);
        let mut pos = Vec3::new(-2.0, 0.0, -19.75);
        let mut velocity = Vec3::new(7.0, 0.0, 0.0);
        for _ in 0..13 {
            move_body(&arena, &mut pos, &mut velocity, 0.35, 1.8, 1.0 / 60.0);
        }
        assert!(pos.x > -2.0 && pos.x < 0.0, "ended at {pos}");
        assert!(!collides(&arena, pos, 0.35, 1.8));
    }
}
