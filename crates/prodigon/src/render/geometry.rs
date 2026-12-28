//! A tiny mesh builder for tessellated, vertex-coloured boxes and rings.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

/// Linear RGBA baked into a vertex.
pub type Color4 = [f32; 4];

/// One side of a box.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Face {
    East,
    West,
    Up,
    Down,
    South,
    North,
}

impl Face {
    pub const ALL: [Self; 6] = [
        Self::East,
        Self::West,
        Self::Up,
        Self::Down,
        Self::South,
        Self::North,
    ];

    /// Origin corner and the two edges of a face, wound so `u × v` points out.
    fn frame(self, min: Vec3, max: Vec3) -> (Vec3, Vec3, Vec3) {
        let d = max - min;
        let (x, y, z) = (Vec3::X * d.x, Vec3::Y * d.y, Vec3::Z * d.z);
        match self {
            Self::East => (Vec3::new(max.x, min.y, max.z), -z, y),
            Self::West => (min, z, y),
            Self::Up => (Vec3::new(min.x, max.y, max.z), x, -z),
            Self::Down => (min, x, z),
            Self::South => (Vec3::new(min.x, min.y, max.z), x, y),
            Self::North => (Vec3::new(max.x, min.y, min.z), -x, y),
        }
    }
}

/// Collects vertices for a mesh with baked colours.
#[derive(Default)]
pub struct MeshBuilder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<Color4>,
    indices: Vec<u32>,
}

impl MeshBuilder {
    fn vertex(&mut self, position: Vec3, normal: Vec3, uv: Vec2, color: Color4) -> u32 {
        let index = self.positions.len() as u32;
        self.positions.push(position.to_array());
        self.normals.push(normal.to_array());
        self.uvs.push(uv.to_array());
        self.colors.push(color);
        index
    }

    /// Four indices wound counter-clockwise.
    fn quad(&mut self, [a, b, c, d]: [u32; 4]) {
        self.indices.extend([a, b, c, a, c, d]);
    }

    /// One box face split into cells of at most `tile`, lit per vertex.
    pub fn face(
        &mut self,
        min: Vec3,
        max: Vec3,
        face: Face,
        tile: f32,
        uv_size: f32,
        light: impl Fn(Vec3, Vec3) -> Color4,
    ) {
        let (origin, u, v) = face.frame(min, max);
        let normal = u.cross(v).normalize_or_zero();
        let cells = |edge: Vec3| (edge.length() / tile).ceil().max(1.0) as u32;
        let (nu, nv) = (cells(u), cells(v));
        let start = self.positions.len() as u32;
        for j in 0..=nv {
            for i in 0..=nu {
                let (s, t) = (i as f32 / nu as f32, j as f32 / nv as f32);
                let p = origin + u * s + v * t;
                let uv = Vec2::new(s * u.length(), -t * v.length()) / uv_size;
                self.vertex(p, normal, uv, light(p, normal));
            }
        }
        for j in 0..nv {
            for i in 0..nu {
                let at = |i, j| start + j * (nu + 1) + i;
                self.quad([at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]);
            }
        }
    }

    /// Adds a lit and textured box.
    pub fn cuboid(
        &mut self,
        min: Vec3,
        max: Vec3,
        tile: f32,
        uv_size: f32,
        light: impl Fn(Vec3, Vec3) -> Color4,
    ) {
        for face in Face::ALL {
            self.face(min, max, face, tile, uv_size, &light);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    /// Finishes the collected geometry as a mesh.
    pub fn build(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// A unit cube with per-face shading, scaled into every actor part and effect.
pub fn unit_cube() -> Mesh {
    let mut mesh = MeshBuilder::default();
    let half = Vec3::splat(0.5);
    mesh.cuboid(-half, half, 1.0, 1.0, |_, n| cube_shade(n));
    mesh.build()
}

/// How the faces of a small fitting are shaded, lit flat from above.
pub fn cube_shade(n: Vec3) -> [f32; 4] {
    let k = if n.y > 0.5 {
        1.0
    } else if n.y < -0.5 {
        0.3
    } else if n.z.abs() > 0.5 {
        0.7
    } else {
        0.5
    };
    [k, k, k, 1.0]
}

/// A flat annulus of outer radius 1 lying on the ground. `inner` 0 is a disc.
pub fn ring(inner: f32) -> Mesh {
    const SEGMENTS: u32 = 40;
    let mut mesh = MeshBuilder::default();
    for i in 0..=SEGMENTS {
        let angle = i as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
        let dir = Vec3::new(angle.cos(), 0.0, angle.sin());
        for radius in [inner, 1.0] {
            let p = dir * radius;
            mesh.vertex(p, Vec3::Y, p.xz() * 2.0, [1.0; 4]);
        }
    }
    for i in 0..SEGMENTS {
        let a = i * 2;
        mesh.quad([a, a + 2, a + 3, a + 1]);
    }
    mesh.build()
}

/// An open cylinder wall of radius 1 and height 1, visible from both sides.
pub fn band() -> Mesh {
    const SEGMENTS: u32 = 40;
    let mut mesh = MeshBuilder::default();
    for i in 0..=SEGMENTS {
        let angle = i as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
        let dir = Vec3::new(angle.cos(), 0.0, angle.sin());
        for y in [0.0, 1.0] {
            let k = 1.0 - y * 0.6;
            mesh.vertex(
                dir + Vec3::Y * y,
                dir,
                Vec2::new(angle * 4.0, y),
                [k, k, k, 1.0],
            );
        }
    }
    for i in 0..SEGMENTS {
        let a = i * 2;
        mesh.quad([a, a + 1, a + 3, a + 2]);
        mesh.quad([a, a + 2, a + 3, a + 1]);
    }
    mesh.build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn face_windings_point_outward() {
        let (min, max) = (Vec3::splat(-1.0), Vec3::splat(1.0));
        for face in Face::ALL {
            let (origin, u, v) = face.frame(min, max);
            let center = origin + (u + v) / 2.0;
            assert!(u.cross(v).dot(center) > 0.0);
        }
    }
}
