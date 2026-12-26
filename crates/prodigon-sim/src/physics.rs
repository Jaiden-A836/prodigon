//! Kinematic box bodies moving against the arena.

use bevy::{prelude::*, shape::Aabb3d};

use crate::{arena::Arena, tuning::player::STEP_HEIGHT};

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

    for axis in [0, 2] {
        let delta = velocity[axis] * dt;
        if delta == 0.0 {
            continue;
        }
        pos[axis] += delta;
        while let Some(block) = arena
            .blocks
            .iter()
            .find(|b| overlaps(*pos, radius, height, b.min, b.max))
        {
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

    pos.y += velocity.y * dt;
    for block in &arena.blocks {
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

/// Whether a body at this spot would overlap any block.
pub fn collides(arena: &Arena, pos: Vec3, radius: f32, height: f32) -> bool {
    arena
        .blocks
        .iter()
        .any(|b| overlaps(pos, radius, height, b.min, b.max))
}

fn overlaps(pos: Vec3, radius: f32, height: f32, min: Vec3, max: Vec3) -> bool {
    pos.x + radius > min.x
        && pos.x - radius < max.x
        && pos.z + radius > min.z
        && pos.z - radius < max.z
        && pos.y + height > min.y
        && pos.y < max.y
}
