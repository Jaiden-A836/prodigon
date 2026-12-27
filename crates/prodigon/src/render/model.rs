//! Low polygon models made of tubes, each vertex bound to one bone.

use bevy::{
    asset::RenderAssetUsages,
    math::Affine3A,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};

/// Number of bones in the shared skeleton.
pub const BONES: usize = 12;

/// The joints every monster shares. Parents come before their children.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bone {
    Hips,
    Chest,
    Head,
    Jaw,
    ArmL,
    ForeL,
    ArmR,
    ForeR,
    LegL,
    ShinL,
    LegR,
    ShinR,
}

const PARENT: [usize; BONES] = [0, 0, 1, 2, 1, 4, 1, 6, 0, 8, 0, 10];

/// Where the key light of a model comes from, in model space.
const KEY: Vec3 = Vec3::new(0.34, 0.82, -0.46);

/// One frame of a skeleton: a rotation per joint and a shift of the hips.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub turns: [Vec3; BONES],
    pub offset: Vec3,
    /// A bit for every bone that has been taken off.
    pub gone: u16,
}

impl Default for Pose {
    fn default() -> Self {
        Self {
            turns: [Vec3::ZERO; BONES],
            offset: Vec3::ZERO,
            gone: 0,
        }
    }
}

impl Pose {
    /// Adds a rotation in radians to one joint.
    pub fn turn(&mut self, bone: Bone, x: f32, y: f32, z: f32) -> &mut Self {
        self.turns[bone as usize] += Vec3::new(x, y, z);
        self
    }
}

/// A cross section of a tube: the bone it follows, its centre and half widths.
pub type Ring = (Bone, Vec3, Vec2);

#[derive(Clone)]
struct Point {
    bone: usize,
    at: Vec3,
}

#[derive(Clone)]
struct Quad {
    corners: [u32; 4],
    /// Two points behind the face, used to find which way is out.
    inside: [u32; 2],
    uv: [[f32; 2]; 4],
    glow: bool,
}

/// Geometry in rest position together with the joints it hangs from.
#[derive(Clone, Default)]
pub struct Model {
    pivots: [Vec3; BONES],
    points: Vec<Point>,
    quads: Vec<Quad>,
}

/// The UV rectangle of a cell in a four by four atlas, inset from its border.
fn cell(tile: u8) -> Rect {
    let size = 0.25;
    let corner = Vec2::new(f32::from(tile % 4), f32::from(tile / 4)) * size;
    let inset = Vec2::splat(0.25 / 128.0);
    Rect::from_corners(corner + inset, corner + Vec2::splat(size) - inset)
}

impl Model {
    /// Moves every point up.
    pub fn lift(&mut self, by: f32) {
        for point in &mut self.points {
            point.at.y += by;
        }
    }

    /// Takes off every face painted from one of these atlas cells.
    pub fn strip(&mut self, tiles: &[u8]) {
        self.quads.retain(|quad| {
            let sum: Vec2 = quad.uv.iter().map(|&uv| Vec2::from(uv)).sum();
            let at = sum / 4.0 * 4.0;
            !tiles.contains(&(at.x as u8 + at.y as u8 * 4))
        });
    }

    /// An empty model on the given joint positions.
    pub fn new(pivots: [Vec3; BONES]) -> Self {
        Self {
            pivots,
            ..default()
        }
    }

    fn point(&mut self, bone: Bone, at: Vec3) -> u32 {
        self.points.push(Point {
            bone: bone as usize,
            at: at - self.pivots[bone as usize],
        });
        self.points.len() as u32 - 1
    }

    /// Adds a tube through the cross sections, lit or glowing.
    fn loft(&mut self, tile: u8, sides: usize, glow: bool, rings: &[Ring]) {
        let area = cell(tile);
        let around = |i: usize| area.min.x + area.width() * i as f32 / sides as f32;
        let along = |j: usize| area.min.y + area.height() * j as f32 / (rings.len() - 1) as f32;
        // Corner radius that keeps the flat faces at the requested half width.
        let reach = 1.0 / (std::f32::consts::PI / sides as f32).cos();
        let mut loops = Vec::with_capacity(rings.len());
        for (j, &(bone, at, radius)) in rings.iter().enumerate() {
            let before = rings[j.saturating_sub(1)].1;
            let after = rings[(j + 1).min(rings.len() - 1)].1;
            let dir = (after - before).normalize_or(Vec3::Y);
            let reference = if dir.z.abs() > 0.9 { Vec3::Y } else { Vec3::Z };
            let mut u = dir.cross(reference).normalize_or(Vec3::X);
            if u.x < 0.0 {
                u = -u;
            }
            let mut v = u.cross(dir).normalize_or(Vec3::Z);
            if v.dot(reference) < 0.0 {
                v = -v;
            }
            let centre = self.point(bone, at);
            let around: Vec<u32> = (0..sides)
                .map(|i| {
                    let angle = (i as f32 + 0.5) / sides as f32 * std::f32::consts::TAU;
                    let offset = u * angle.cos() * radius.x + v * angle.sin() * radius.y;
                    self.point(bone, at + offset * reach)
                })
                .collect();
            loops.push((centre, around));
        }
        for j in 0..rings.len() - 1 {
            for i in 0..sides {
                let next = (i + 1) % sides;
                self.quads.push(Quad {
                    corners: [
                        loops[j].1[i],
                        loops[j].1[next],
                        loops[j + 1].1[next],
                        loops[j + 1].1[i],
                    ],
                    inside: [loops[j].0, loops[j + 1].0],
                    uv: [
                        [around(i), along(j)],
                        [around(i + 1), along(j)],
                        [around(i + 1), along(j + 1)],
                        [around(i), along(j + 1)],
                    ],
                    glow,
                });
            }
        }
        let last = rings.len() - 1;
        for (end, other) in [(0, 1), (last, last - 1)] {
            let (centre, ring) = loops[end].clone();
            let behind = loops[other].0;
            for i in 0..sides {
                let next = (i + 1) % sides;
                let mid = area.center();
                let edge = [around(i), area.min.y];
                self.quads.push(Quad {
                    corners: [centre, ring[i], ring[next], ring[next]],
                    inside: [behind, behind],
                    uv: [
                        [mid.x, mid.y],
                        edge,
                        [around(i + 1), area.min.y],
                        [around(i + 1), area.min.y],
                    ],
                    glow,
                });
            }
        }
    }

    /// A closed tube through the given cross sections.
    pub fn tube(&mut self, tile: u8, sides: usize, rings: &[Ring]) {
        self.loft(tile, sides, false, rings);
    }

    /// A tube that ignores the lighting.
    pub fn glow_tube(&mut self, tile: u8, sides: usize, rings: &[Ring]) {
        self.loft(tile, sides, true, rings);
    }

    /// A pointed cone: claw, tooth, horn or blade tip.
    pub fn spike(&mut self, tile: u8, bone: Bone, base: Vec3, tip: Vec3, radius: f32) {
        let rings = [
            (bone, base, Vec2::splat(radius)),
            (bone, tip, Vec2::splat(0.003)),
        ];
        self.loft(tile, 4, false, &rings);
    }

    /// A box.
    pub fn block(&mut self, tile: u8, bone: Bone, centre: Vec3, size: Vec3) {
        let half = size / 2.0;
        let flat = Vec2::new(half.x, half.z);
        let rings = [
            (bone, centre - Vec3::Y * half.y, flat),
            (bone, centre + Vec3::Y * half.y, flat),
        ];
        self.loft(tile, 4, false, &rings);
    }

    /// A flat picture facing forward that shows a whole atlas cell.
    pub fn card(&mut self, tile: u8, bone: Bone, centre: Vec3, size: Vec2, glow: bool) {
        let half = size / 2.0;
        let area = cell(tile);
        let corners = [
            Vec3::new(-half.x, half.y, 0.0),
            Vec3::new(half.x, half.y, 0.0),
            Vec3::new(half.x, -half.y, 0.0),
            Vec3::new(-half.x, -half.y, 0.0),
        ]
        .map(|c| self.point(bone, centre + c));
        let behind = self.point(bone, centre + Vec3::Z * 0.1);
        // Facing -Z, so the viewer's left is +X.
        self.quads.push(Quad {
            corners,
            inside: [behind, behind],
            uv: [
                [area.max.x, area.min.y],
                [area.min.x, area.min.y],
                [area.min.x, area.max.y],
                [area.max.x, area.max.y],
            ],
            glow,
        });
    }

    /// Position of every point under a pose.
    fn solve(&self, pose: &Pose) -> Vec<Vec3> {
        let mut joints = [Affine3A::IDENTITY; BONES];
        for bone in 0..BONES {
            let turn = pose.turns[bone];
            let rotation = Quat::from_euler(EulerRot::YXZ, turn.y, turn.x, turn.z);
            joints[bone] = if bone == 0 {
                Affine3A::from_rotation_translation(rotation, self.pivots[0] + pose.offset)
            } else {
                let parent = PARENT[bone];
                joints[parent]
                    * Affine3A::from_rotation_translation(
                        rotation,
                        self.pivots[bone] - self.pivots[parent],
                    )
            };
        }
        self.points
            .iter()
            .map(|p| {
                if pose.gone & (1 << p.bone) == 0 {
                    return joints[p.bone].transform_point3(p.at);
                }
                // What is gone folds away into the joint it came off at.
                let mut root = p.bone;
                while pose.gone & (1 << PARENT[root]) != 0 && PARENT[root] != root {
                    root = PARENT[root];
                }
                joints[root].translation.into()
            })
            .collect()
    }

    /// Positions, normals and colours of the drawn vertices under a pose.
    fn surface(&self, pose: &Pose, light: Vec3) -> (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 4]>) {
        let points = self.solve(pose);
        let count = self.quads.len() * 4;
        let mut positions = Vec::with_capacity(count);
        let mut normals = Vec::with_capacity(count);
        let mut colors = Vec::with_capacity(count);
        let key = KEY.normalize();
        for quad in &self.quads {
            let corners = quad.corners.map(|i| points[i as usize]);
            let middle = corners.iter().sum::<Vec3>() / 4.0;
            let inner = (points[quad.inside[0] as usize] + points[quad.inside[1] as usize]) / 2.0;
            let mut normal = (corners[2] - corners[0])
                .cross(corners[3] - corners[1])
                .normalize_or(Vec3::Y);
            if normal.dot(middle - inner) < 0.0 {
                normal = -normal;
            }
            let lit = 0.42 + 0.78 * normal.dot(key).max(0.0) + 0.16 * (-normal.z).max(0.0);
            for corner in corners {
                let color = if quad.glow {
                    Vec3::splat(1.5)
                } else {
                    // Darker towards the floor, as a cheap contact shadow.
                    light * lit * (0.68 + 0.32 * (corner.y / 1.4).clamp(0.0, 1.0))
                };
                positions.push(corner.to_array());
                normals.push(normal.to_array());
                colors.push([color.x, color.y, color.z, 1.0]);
            }
        }
        (positions, normals, colors)
    }

    /// Builds the mesh in the given pose.
    pub fn mesh(&self, pose: &Pose, light: Vec3) -> Mesh {
        let (positions, normals, colors) = self.surface(pose, light);
        let uvs: Vec<[f32; 2]> = self.quads.iter().flat_map(|q| q.uv).collect();
        let indices: Vec<u32> = (0..self.quads.len() as u32)
            .flat_map(|q| [0, 1, 2, 0, 2, 3].map(|i| q * 4 + i))
            .collect();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(indices))
    }

    /// Moves an existing mesh of this model into another pose.
    pub fn repose(&self, mesh: &mut Mesh, pose: &Pose, light: Vec3) {
        let (positions, normals, colors) = self.surface(pose, light);
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_COLOR,
            VertexAttributeValues::Float32x4(colors),
        );
    }

    /// The part of the model that follows the given bones, for severed pieces.
    pub fn severed(&self, bones: &[Bone]) -> Self {
        let kept = |i: u32| {
            let bone = self.points[i as usize].bone;
            bones.iter().any(|&b| b as usize == bone)
        };
        Self {
            pivots: self.pivots,
            points: self.points.clone(),
            quads: self
                .quads
                .iter()
                .filter(|q| q.corners.iter().all(|&i| kept(i)))
                .cloned()
                .collect(),
        }
    }

    /// Shifts the whole model so that a joint sits at the origin.
    pub fn centred_on(mut self, bone: Bone) -> Self {
        let shift = self.pivots[bone as usize];
        for pivot in &mut self.pivots {
            *pivot -= shift;
        }
        self
    }

    /// How many faces the model has.
    #[cfg(test)]
    pub fn faces(&self) -> usize {
        self.quads.len()
    }
}
