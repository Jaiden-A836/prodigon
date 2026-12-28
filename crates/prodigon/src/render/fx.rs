//! Particles, decals, short-lived lights and the camera feedback they share.

use std::collections::VecDeque;

use crate::heft::Heft;
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    time::{Real, Virtual},
};
use prodigon_sim::weapons::Nade;
use prodigon_sim::{
    arena::Arena,
    enemy::{Attack, Role},
    events::SimEvent,
    player::Player,
    weapons::Frame,
};

use super::{
    Mood, RetroMaterial, RetroParams, WorldCamera,
    actors::{linear, new_level},
    textures::{Tex, Textures, image},
};
use crate::flow::{Screen, world_moving};

const MAX_PARTICLES: usize = 4000;
const MAX_DECALS: usize = 240;

/// Quake's light flicker: one letter per tenth of a second, `m` is normal.
const FLICKER: &[u8] = b"mmnmmommommnonmmonqnmmo";

/// The colours a particle passes through as it ages.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ramp {
    Blood,
    Bile,
    Spark,
    Fire,
    Smoke,
    Dust,
    Teleport,
    Flame,
    Tracer,
    Beam,
    Slag,
    Water,
}

impl Ramp {
    /// The colour of a particle at a point in its life.
    fn color(self, t: f32) -> Vec3 {
        let (steps, bright): (&[[u8; 3]], f32) = match self {
            Self::Blood => (&[[150, 24, 16], [112, 16, 10], [70, 10, 8]], 1.0),
            Self::Bile => (&[[170, 190, 50], [116, 130, 30], [66, 74, 20]], 1.0),
            Self::Spark => (
                &[
                    [255, 240, 190],
                    [255, 190, 60],
                    [200, 100, 20],
                    [100, 50, 20],
                ],
                1.5,
            ),
            Self::Fire => (
                &[
                    [255, 248, 210],
                    [255, 210, 80],
                    [255, 140, 30],
                    [200, 70, 16],
                    [110, 34, 12],
                    [50, 26, 20],
                ],
                1.4,
            ),
            Self::Smoke => (&[[70, 62, 56], [52, 48, 46], [38, 36, 36]], 1.0),
            Self::Dust => (&[[150, 130, 108], [108, 96, 82], [70, 64, 58]], 1.0),
            Self::Water => (&[[190, 226, 232], [96, 154, 164], [40, 88, 100]], 1.0),
            Self::Teleport => (&[[255, 255, 255], [180, 200, 255], [110, 100, 200]], 1.5),
            Self::Flame => (&[[255, 236, 160], [255, 160, 40], [180, 60, 12]], 1.6),
            Self::Tracer => (&[[255, 244, 200], [255, 180, 70]], 1.6),
            Self::Beam => (&[[255, 255, 230], [255, 200, 90], [160, 100, 60]], 1.6),
            Self::Slag => (&[[255, 220, 110], [240, 120, 24], [150, 48, 10]], 1.5),
        };
        let i = (t * steps.len() as f32) as usize;
        linear(steps[i.min(steps.len() - 1)]) * bright
    }
}

/// One square speck.
#[derive(Clone, Copy)]
struct Particle {
    pos: Vec3,
    velocity: Vec3,
    age: f32,
    life: f32,
    size: f32,
    gravity: f32,
    drag: f32,
    ramp: Ramp,
}

/// How a spray of particles looks and moves.
#[derive(Clone, Copy)]
pub struct Spray {
    pub ramp: Ramp,
    pub count: usize,
    /// Fastest random speed added in any direction.
    pub spread: f32,
    pub size: f32,
    pub life: f32,
    pub gravity: f32,
    pub drag: f32,
}

/// Every live particle.
#[derive(Resource, Default)]
pub struct Particles {
    live: Vec<Particle>,
    rng: fastrand::Rng,
}

impl Particles {
    fn unit(&mut self) -> Vec3 {
        let y = self.rng.f32() * 2.0 - 1.0;
        let angle = self.rng.f32() * std::f32::consts::TAU;
        let ring = (1.0 - y * y).sqrt();
        Vec3::new(ring * angle.cos(), y, ring * angle.sin())
    }

    /// Throws a spray from a point with a shared drift.
    pub fn spray(&mut self, at: Vec3, drift: Vec3, spray: Spray) {
        for _ in 0..spray.count {
            if self.live.len() >= MAX_PARTICLES {
                return;
            }
            let pace = 0.25 + self.rng.f32() * 0.75;
            let velocity = drift * (0.5 + self.rng.f32() * 0.5) + self.unit() * spray.spread * pace;
            let life = spray.life * (0.6 + self.rng.f32() * 0.6);
            let size = spray.size * (0.7 + self.rng.f32() * 0.7);
            self.live.push(Particle {
                pos: at,
                velocity,
                age: 0.0,
                life,
                size,
                gravity: spray.gravity,
                drag: spray.drag,
                ramp: spray.ramp,
            });
        }
    }

    /// Lays specks along a line, as a tracer or a beam.
    pub fn streak(&mut self, from: Vec3, to: Vec3, ramp: Ramp, spacing: f32, size: f32, life: f32) {
        let length = from.distance(to);
        let count = (length / spacing) as usize;
        for i in 0..count {
            if self.live.len() >= MAX_PARTICLES {
                return;
            }
            let jitter = self.unit() * size;
            let velocity = self.unit() * 0.12;
            let span = life * (0.6 + self.rng.f32() * 0.6);
            self.live.push(Particle {
                pos: from.lerp(to, (i as f32 + 0.5) / count as f32) + jitter,
                velocity,
                age: 0.0,
                life: span,
                size,
                gravity: 0.0,
                drag: 0.0,
                ramp,
            });
        }
    }
}

/// A mark stuck to a surface.
#[derive(Clone, Copy)]
struct Decal {
    at: Vec3,
    normal: Vec3,
    size: f32,
    angle: f32,
    cell: u8,
    light: f32,
}

/// Which picture a decal uses.
#[derive(Clone, Copy)]
pub enum Mark {
    Hole,
    Splat,
    Scorch,
    Pool,
}

/// Every mark on the level, oldest first.
#[derive(Resource, Default)]
pub struct Decals {
    marks: VecDeque<Decal>,
    /// Marks ever made, which keeps counting once the buffer is full.
    made: usize,
    dirty: bool,
}

impl Decals {
    /// Sticks a mark on a surface.
    pub fn add(&mut self, mark: Mark, at: Vec3, normal: Vec3, size: f32, light: f32) {
        if self.marks.len() >= MAX_DECALS {
            self.marks.pop_front();
        }
        // Each mark sits a hair higher than the last to avoid flicker.
        let lift = 0.008 + 0.0001 * (self.made % 40) as f32;
        self.made = self.made.wrapping_add(1);
        self.marks.push_back(Decal {
            at: at + normal * lift,
            normal,
            size,
            angle: fastrand::f32() * std::f32::consts::TAU,
            cell: mark as u8,
            light,
        });
        self.dirty = true;
    }

    fn clear(&mut self) {
        self.marks.clear();
        self.dirty = true;
    }
}

/// A brief light from a flash or blast.
#[derive(Clone, Copy)]
struct Flash {
    at: Vec3,
    color: Vec3,
    radius: f32,
    age: f32,
    life: f32,
}

/// Lights that are burning right now.
#[derive(Resource, Default)]
pub struct Flashes(Vec<Flash>);

impl Flashes {
    /// Lights up the surroundings for a moment.
    pub fn add(&mut self, at: Vec3, color: Vec3, radius: f32, life: f32) {
        self.0.push(Flash {
            at,
            color,
            radius,
            age: 0.0,
            life,
        });
    }
}

impl Particles {
    /// A staged gunshot: a tracer, a lit muzzle and sparks where it lands.
    pub fn gunshot(&mut self, flashes: &mut Flashes, from: Vec3, to: Vec3) {
        self.streak(from, to, Ramp::Tracer, 1.4, 0.035, 0.08);
        flashes.add(from, Vec3::new(1.6, 1.0, 0.45), 7.0, 0.07);
        self.gout(to, Vec3::ZERO, Ramp::Spark, 5, 3.0, 0.05);
    }

    /// A staged wound.
    pub fn wound(&mut self, at: Vec3, drift: Vec3) {
        self.gout(at, drift, Ramp::Blood, 30, 2.6, 0.11);
    }

    /// Stone and sparks flying where a pick lands.
    pub fn chips(&mut self, at: Vec3) {
        self.gout(at, Vec3::Y * 1.6, Ramp::Dust, 14, 2.2, 0.08);
        self.gout(at, Vec3::Y * 2.0, Ramp::Spark, 6, 3.0, 0.04);
    }

    /// A staged explosion.
    pub fn blast(&mut self, flashes: &mut Flashes, at: Vec3) {
        flashes.add(at, Vec3::new(2.2, 1.2, 0.4), 14.0, 0.35);
        self.gout(at, Vec3::Y, Ramp::Fire, 90, 7.0, 0.22);
        self.gout(at, Vec3::Y * 2.0, Ramp::Smoke, 18, 2.0, 0.22);
    }

    /// Embers drifting up.
    pub fn embers(&mut self, at: Vec3, spread: f32) {
        let off = self.unit() * spread;
        self.gout(
            at + off.with_y(0.0),
            Vec3::Y * 1.6,
            Ramp::Flame,
            1,
            0.3,
            0.06,
        );
    }

    fn gout(&mut self, at: Vec3, drift: Vec3, ramp: Ramp, count: usize, spread: f32, size: f32) {
        let (life, gravity) = match ramp {
            Ramp::Blood => (0.7, 11.0),
            Ramp::Smoke => (1.6, -0.6),
            Ramp::Flame => (2.4, -0.2),
            _ => (0.5, 4.0),
        };
        self.spray(
            at,
            drift,
            Spray {
                ramp,
                count,
                spread,
                size,
                life,
                gravity,
                drag: 1.2,
            },
        );
    }
}

/// Camera and screen reactions to what just happened.
#[derive(Resource, Default)]
pub struct Feel {
    /// Upward view punch from firing, in radians.
    pub punch: f32,
    /// Pitch and roll knocked into the view by damage.
    pub kick: Vec2,
    /// Screen shake, zero to one.
    pub trauma: f32,
    /// Lean into a strafe.
    pub roll: f32,
    stride: f32,
    bob: f32,
    dip: f32,
    /// Seconds left of the crosshair's hit mark.
    pub hit: f32,
    /// Seconds left of the crosshair's kill mark.
    pub kill: f32,
    /// Strength of the red damage wash.
    pub red: f32,
    /// Strength of the amber pickup wash.
    pub gold: f32,
    /// Seconds of frozen time after a heavy kill.
    hitstop: f32,
}

impl Feel {
    /// Height offset and pitch, yaw and roll to add to the view.
    pub fn camera(&self, time: f32) -> (f32, Vec3) {
        let shake = self.trauma * self.trauma;
        let noise = |rate: f32| (time * rate).sin() * (time * rate * 1.73).cos();
        let lift = self.stride.sin().abs() * 0.05 * self.bob - self.dip;
        let tilt = Vec3::new(
            self.punch + self.kick.x + noise(37.0) * shake * 0.07,
            noise(29.0) * shake * 0.05,
            self.roll + self.kick.y + noise(43.0) * shake * 0.08,
        );
        (lift, tilt)
    }
}

/// The two meshes that hold all particles and all decals.
#[derive(Resource)]
struct Layers {
    particles: Handle<Mesh>,
    decals: Handle<Mesh>,
}

/// Paints the decal atlas: hole, splat, scorch and pool.
fn decal_atlas() -> Vec<u8> {
    const CELL: u32 = 32;
    (0..CELL * CELL * 4)
        .flat_map(|i| {
            let (x, y) = (i % (CELL * 2), i / (CELL * 2));
            let kind = y / CELL * 2 + x / CELL;
            let p = Vec2::new((x % CELL) as f32, (y % CELL) as f32) - Vec2::splat(15.5);
            let angle = p.y.atan2(p.x);
            let ragged = (angle * 5.0).sin() * 0.14 + (angle * 11.0).sin() * 0.1;
            let speck = fastrand::Rng::with_seed(u64::from(i)).f32();
            let r = p.length() / 15.0;
            match kind {
                0 if r < 0.3 => [12, 10, 8, 255],
                0 if r < 0.55 + ragged * 0.5 && speck > 0.4 => [52, 44, 36, 255],
                1 if r < 0.45 + ragged || (r < 1.0 && speck > 0.93) => [104, 14, 10, 255],
                2 if r < 0.8 + ragged && speck > r * r => [18, 14, 12, 255],
                3 if r < 0.72 + ragged => {
                    let shade = if speck > 0.8 { 92 } else { 72 };
                    [shade, 8, 6, 255]
                }
                _ => [0, 0, 0, 0],
            }
        })
        .collect()
}

/// Geometry for a list of quads with per-quad colour and atlas rectangle.
struct Quads {
    positions: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
}

impl Quads {
    fn new() -> Self {
        Self {
            positions: Vec::new(),
            uvs: Vec::new(),
            colors: Vec::new(),
        }
    }

    /// Adds one quad facing along the given axes.
    fn push(&mut self, centre: Vec3, right: Vec3, up: Vec3, area: Rect, color: Vec3) {
        let corners = [-right - up, right - up, right + up, -right + up];
        self.positions
            .extend(corners.map(|c| (centre + c).to_array()));
        self.uvs.extend([
            [area.min.x, area.max.y],
            [area.max.x, area.max.y],
            [area.max.x, area.min.y],
            [area.min.x, area.min.y],
        ]);
        self.colors.extend([[color.x, color.y, color.z, 1.0]; 4]);
    }

    /// Replaces the mesh with the collected quads.
    fn write(mut self, mesh: &mut Mesh) {
        // An empty mesh upsets the renderer, so keep one invisible quad.
        if self.positions.is_empty() {
            self.push(
                Vec3::ZERO,
                Vec3::ZERO,
                Vec3::ZERO,
                Rect::new(0.0, 0.0, 1.0, 1.0),
                Vec3::ZERO,
            );
        }
        let quads = self.positions.len() as u32 / 4;
        let indices = (0..quads)
            .flat_map(|q| [0, 1, 2, 0, 2, 3].map(|i| q * 4 + i))
            .collect();
        let normals = vec![[0.0, 1.0, 0.0]; self.positions.len()];
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colors);
        mesh.insert_indices(Indices::U32(indices));
    }
}

/// Creates the meshes that particles and decals are drawn with.
fn setup(
    mut commands: Commands,
    textures: Res<Textures>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RetroMaterial>>,
) {
    let mut blank = || {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        Quads::new().write(&mut mesh);
        meshes.add(mesh)
    };
    let layers = Layers {
        particles: blank(),
        decals: blank(),
    };
    let atlas = images.add(image(64, 64, decal_atlas()));
    for (mesh, texture) in [
        (layers.particles.clone(), textures.get(Tex::Flat)),
        (layers.decals.clone(), atlas),
    ] {
        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(materials.add(RetroMaterial {
                params: RetroParams::default(),
                texture,
            })),
            NoFrustumCulling,
        ));
    }
    commands.insert_resource(layers);
}

/// Turns simulation events into particles, marks, lights and view kicks.
#[allow(clippy::too_many_arguments)]
fn react(
    mut events: MessageReader<SimEvent>,
    mut particles: ResMut<Particles>,
    mut decals: ResMut<Decals>,
    mut flashes: ResMut<Flashes>,
    mut feel: ResMut<Feel>,
    player: Res<Player>,
    arena: Res<Arena>,
) {
    let eye = player.eye();
    let right = Vec3::new(player.yaw.cos(), 0.0, -player.yaw.sin());
    let warm = Vec3::new(1.6, 1.0, 0.45);
    // Shake from a blast falls off with distance.
    let near = |at: Vec3, reach: f32| (1.0 - at.distance(player.pos) / reach).max(0.0);
    let mut fired = false;
    for event in events.read() {
        match *event {
            SimEvent::Shot {
                frame,
                from,
                to,
                surface,
            } => {
                let Ok(dir) = Dir3::new(to - from) else {
                    continue;
                };
                let muzzle = from + *dir * 0.9 + right * 0.2 - Vec3::Y * 0.17;
                match frame {
                    Frame::Lance => {
                        particles.streak(muzzle, to, Ramp::Beam, 0.12, 0.05, 0.45);
                    }
                    Frame::Boiler => {}
                    _ => particles.streak(muzzle, to, Ramp::Tracer, 1.6, 0.028, 0.07),
                }
                if !fired {
                    fired = true;
                    let heft = Heft::of(frame);
                    let (punch, light) = (heft.punch(), heft.light());
                    feel.punch = f32::max(feel.punch, punch);
                    feel.trauma = (feel.trauma + punch * 2.0).min(1.0);
                    flashes.add(muzzle, warm, light, 0.09);
                    particles.spray(
                        muzzle,
                        *dir * 3.0,
                        Spray {
                            ramp: Ramp::Flame,
                            count: (punch * 200.0) as usize,
                            spread: 1.4,
                            size: 0.025,
                            life: 0.08,
                            gravity: 0.0,
                            drag: 6.0,
                        },
                    );
                }
                if let Some(normal) = surface {
                    let at = to + normal * 0.03;
                    particles.spray(
                        at,
                        normal * 2.5,
                        Spray {
                            ramp: Ramp::Spark,
                            count: if frame == Frame::Boiler { 3 } else { 9 },
                            spread: 3.5,
                            size: 0.022,
                            life: 0.28,
                            gravity: 11.0,
                            drag: 1.0,
                        },
                    );
                    particles.spray(
                        at,
                        normal * 0.8,
                        Spray {
                            ramp: Ramp::Dust,
                            count: 3,
                            spread: 0.6,
                            size: 0.045,
                            life: 0.5,
                            gravity: -0.3,
                            drag: 3.0,
                        },
                    );
                    let size = if frame == Frame::Lance { 0.45 } else { 0.14 };
                    // A hole in a door or lift would hang in the air once it moved.
                    if !on_mover(&arena, to) {
                        decals.add(Mark::Hole, to, normal, size, 1.0);
                    }
                }
            }
            SimEvent::EnemyHit {
                pos, dir, damage, ..
            } => {
                feel.hit = 0.14;
                let count = (damage * 0.5).clamp(8.0, 50.0) as usize;
                particles.spray(
                    pos,
                    dir * 3.0 + Vec3::Y,
                    Spray {
                        ramp: Ramp::Blood,
                        count,
                        spread: 2.2,
                        size: 0.045,
                        life: 0.55,
                        gravity: 13.0,
                        drag: 1.0,
                    },
                );
                // Spatter on whatever stands behind.
                if let Ok(ray) = Dir3::new(dir - Vec3::Y * 0.35)
                    && let Some((distance, normal)) = arena.surface(pos, ray, 3.0)
                {
                    let size = 0.25 + damage.min(80.0) * 0.006;
                    decals.add(Mark::Splat, pos + *ray * distance, normal, size, 0.9);
                }
            }
            SimEvent::PartLost { pos, dir, .. } => {
                particles.spray(
                    pos,
                    dir * 2.0 + Vec3::Y * 3.0,
                    Spray {
                        ramp: Ramp::Blood,
                        count: 70,
                        spread: 2.4,
                        gravity: 14.0,
                        life: 0.9,
                        drag: 0.8,
                        size: 0.075,
                    },
                );
            }
            SimEvent::Slammed { pos } => {
                particles.spray(
                    pos,
                    Vec3::Y * 1.5,
                    Spray {
                        ramp: Ramp::Blood,
                        count: 30,
                        spread: 3.0,
                        gravity: 13.0,
                        life: 0.6,
                        drag: 1.0,
                        size: 0.07,
                    },
                );
                decals.add(
                    Mark::Splat,
                    pos.with_y(arena.floor_at(pos)),
                    Vec3::Y,
                    0.8,
                    0.9,
                );
            }
            SimEvent::CorpseGibbed { pos, .. } => {
                particles.spray(
                    pos + Vec3::Y * 0.3,
                    Vec3::Y * 2.5,
                    Spray {
                        ramp: Ramp::Blood,
                        count: 60,
                        spread: 4.0,
                        gravity: 14.0,
                        life: 0.8,
                        drag: 0.8,
                        size: 0.09,
                    },
                );
            }
            SimEvent::EnemyKilled {
                species,
                pos,
                dir,
                gib,
                ..
            } => {
                feel.kill = 0.3;
                let (bulk, stop): (f32, f32) = match species.role() {
                    Role::Fodder => (1.0, 0.0),
                    Role::Duelist | Role::Support => (1.8, 0.07),
                    Role::Anchor => (3.0, 0.14),
                };
                feel.hitstop = feel.hitstop.max(if gib { stop + 0.04 } else { stop });
                let chest = pos + Vec3::Y * 0.6 * bulk.min(2.0);
                particles.spray(
                    chest,
                    dir * 2.0 + Vec3::Y * 2.0,
                    Spray {
                        ramp: Ramp::Blood,
                        count: (30.0 * bulk) as usize * if gib { 3 } else { 1 },
                        spread: 4.0,
                        size: 0.06,
                        life: 0.8,
                        gravity: 14.0,
                        drag: 0.8,
                    },
                );
                let floor = pos.with_y(arena.floor_at(pos));
                decals.add(Mark::Pool, floor, Vec3::Y, 0.7 * bulk.sqrt() * 1.6, 0.85);
                if gib {
                    for _ in 0..5 {
                        let throw = particles.unit() * 2.2 * bulk.sqrt();
                        let at = floor + Vec3::new(throw.x, 0.0, throw.z);
                        decals.add(Mark::Splat, at, Vec3::Y, 0.5, 0.85);
                    }
                }
            }
            SimEvent::Burst { kind, pos } => {
                // Each kind has its own colour; the loud ones shake too.
                let (ramp, count, spread) = match kind {
                    Nade::Cold | Nade::Ward | Nade::Blink => (Ramp::Beam, 160, 7.0),
                    Nade::Web => (Ramp::Spark, 180, 10.0),
                    Nade::Tar | Nade::Vacuum => (Ramp::Smoke, 120, 5.0),
                    Nade::Slag => (Ramp::Fire, 180, 8.0),
                    Nade::Leech | Nade::Madness | Nade::Parasite => (Ramp::Bile, 150, 7.0),
                    Nade::Bell | Nade::Frag => (Ramp::Spark, 120, 12.0),
                };
                flashes.add(pos + Vec3::Y * 0.4, Vec3::new(1.2, 1.2, 1.2), 10.0, 0.3);
                feel.trauma = (feel.trauma + near(pos, 14.0) * 0.3).min(1.0);
                particles.spray(
                    pos + Vec3::Y * 0.3,
                    Vec3::Y,
                    Spray {
                        ramp,
                        count,
                        spread,
                        size: 0.08,
                        life: 0.8,
                        gravity: 3.0,
                        drag: 3.0,
                    },
                );
            }
            SimEvent::Ridden { pos, .. } => {
                particles.spray(pos, Vec3::Y, fine(Ramp::Bile, 60, 4.0));
            }
            SimEvent::Reaction { pos, name } => {
                let ramp = if name == "SHATTER" {
                    Ramp::Beam
                } else {
                    Ramp::Spark
                };
                flashes.add(pos, Vec3::new(0.6, 0.9, 1.4), 7.0, 0.2);
                particles.spray(pos, Vec3::Y, fine(ramp, 90, 9.0));
            }
            SimEvent::Explosion { pos } => {
                flashes.add(pos + Vec3::Y * 0.4, Vec3::new(2.6, 1.4, 0.5), 15.0, 0.55);
                feel.trauma = (feel.trauma + near(pos, 18.0) * 0.8).min(1.0);
                for (ramp, count, spread, size, life, gravity, drag) in [
                    (Ramp::Fire, 260, 11.0, 0.11, 0.55, 3.0, 3.5),
                    (Ramp::Spark, 90, 15.0, 0.035, 0.9, 14.0, 0.8),
                    (Ramp::Smoke, 60, 3.5, 0.2, 1.4, -1.0, 1.8),
                ] {
                    particles.spray(
                        pos + Vec3::Y * 0.25,
                        Vec3::Y,
                        Spray {
                            ramp,
                            count,
                            spread,
                            size,
                            life,
                            gravity,
                            drag,
                        },
                    );
                }
                let floor = pos.with_y(arena.floor_at(pos));
                if pos.y - floor.y < 1.5 {
                    decals.add(Mark::Scorch, floor, Vec3::Y, 3.4, 1.0);
                }
            }
            SimEvent::EnemySpawned { pos, species, .. } => {
                let height = if species.role() == Role::Fodder {
                    0.6
                } else {
                    1.3
                };
                flashes.add(pos + Vec3::Y * height, Vec3::new(0.7, 0.8, 1.8), 6.0, 0.4);
                for i in 0..110 {
                    let angle = i as f32 * 2.399_963;
                    let up = (i as f32 / 110.0) * height * 2.0;
                    particles.spray(
                        pos + Vec3::new(angle.cos() * 0.6, up, angle.sin() * 0.6),
                        Vec3::new(-angle.sin(), 0.4, angle.cos()) * 1.6,
                        Spray {
                            ramp: Ramp::Teleport,
                            count: 1,
                            spread: 0.5,
                            size: 0.035,
                            life: 0.45,
                            gravity: -2.0,
                            drag: 2.0,
                        },
                    );
                }
            }
            SimEvent::EnemyExecute { attack, pos, .. } => match attack {
                Attack::Shockwave => {
                    feel.trauma = (feel.trauma + near(pos, 22.0) * 0.7).min(1.0);
                    for i in 0..48 {
                        let angle = i as f32 / 48.0 * std::f32::consts::TAU;
                        let out = Vec3::new(angle.cos(), 0.0, angle.sin());
                        particles.spray(
                            pos + out,
                            out * 7.0 + Vec3::Y * 1.5,
                            Spray {
                                ramp: Ramp::Dust,
                                count: 3,
                                spread: 1.0,
                                size: 0.1,
                                life: 0.6,
                                gravity: 3.0,
                                drag: 3.0,
                            },
                        );
                    }
                }
                Attack::Bolt | Attack::Barrage => {
                    flashes.add(pos + Vec3::Y * 1.4, warm, 8.0, 0.18);
                }
                Attack::Spit => {
                    flashes.add(pos + Vec3::Y * 0.8, Vec3::new(0.6, 1.1, 0.2), 4.0, 0.12);
                }
                _ => {}
            },
            SimEvent::GrenadeBounced { pos } | SimEvent::BarrelShoved { pos } => {
                particles.spray(
                    pos,
                    Vec3::Y,
                    Spray {
                        ramp: Ramp::Spark,
                        count: 6,
                        spread: 2.0,
                        size: 0.02,
                        life: 0.25,
                        gravity: 9.0,
                        drag: 1.0,
                    },
                );
            }
            SimEvent::Melee { hit } => {
                feel.punch = f32::max(feel.punch, 0.03);
                if hit {
                    feel.trauma = (feel.trauma + 0.3).min(1.0);
                    feel.hitstop = feel.hitstop.max(0.05);
                }
            }
            SimEvent::Splash { pos } => {
                particles.spray(
                    pos.with_y(pos.y + arena.water_depth(pos)),
                    Vec3::Y * 2.5,
                    Spray {
                        ramp: Ramp::Water,
                        count: 34,
                        spread: 2.6,
                        size: 0.07,
                        life: 0.6,
                        gravity: 1.0,
                        drag: 1.5,
                    },
                );
            }
            SimEvent::Landed { speed } => {
                feel.dip = (speed * 0.012).min(0.18);
                particles.spray(
                    player.pos + Vec3::Y * 0.05,
                    Vec3::ZERO,
                    Spray {
                        ramp: Ramp::Dust,
                        count: 14,
                        spread: 1.8,
                        size: 0.05,
                        life: 0.4,
                        gravity: 1.0,
                        drag: 4.0,
                    },
                );
            }
            SimEvent::Hurt { from } => {
                let toward = (from - eye).with_y(0.0).normalize_or_zero();
                let forward = Vec3::new(-player.yaw.sin(), 0.0, -player.yaw.cos());
                feel.kick = Vec2::new(toward.dot(forward) * 0.07, -toward.dot(right) * 0.09);
                feel.trauma = (feel.trauma + 0.25).min(1.0);
            }
            SimEvent::HealthHit => feel.red = (feel.red + 0.35).min(0.7),
            SimEvent::PlatingHit => feel.red = (feel.red + 0.15).min(0.7),
            SimEvent::PlayerDied => feel.red = 0.8,
            SimEvent::Healed { burst: true, .. } => feel.gold = 0.3,
            SimEvent::SectorStarted { .. } | SimEvent::Extracted => {
                decals.clear();
                particles.live.clear();
                flashes.0.clear();
            }
            _ => {}
        }
    }
}

/// Keeps torches burning and slag bubbling.
fn ambient(
    time: Res<Time>,
    arena: Res<Arena>,
    player: Res<Player>,
    mut particles: ResMut<Particles>,
    mut flashes: ResMut<Flashes>,
    mut mood: ResMut<Mood>,
    mut budget: Local<(f32, f32)>,
) {
    let t = time.elapsed_secs();
    let letter = FLICKER[(t * 10.0) as usize % FLICKER.len()];
    let level = f32::from(letter - b'a') / f32::from(b'm' - b'a');
    mood.torch = Vec3::new(1.15, 0.58, 0.2) * level;

    budget.0 += time.delta_secs() * 14.0;
    while budget.0 >= 1.0 {
        budget.0 -= 1.0;
        // Only the torches near enough to matter burn.
        for torch in &arena.torches {
            if torch.pos.distance_squared(player.pos) > 30.0 * 30.0 {
                continue;
            }
            particles.spray(
                torch.pos + Vec3::Y * 0.12,
                Vec3::Y * 0.7,
                Spray {
                    ramp: Ramp::Flame,
                    count: 1,
                    spread: 0.18,
                    size: 0.06,
                    life: 0.32,
                    gravity: -1.5,
                    drag: 1.0,
                },
            );
        }
    }

    budget.1 += time.delta_secs() * 9.0;
    while budget.1 >= 1.0 {
        budget.1 -= 1.0;
        for &(centre, half) in &arena.pools {
            let x = (fastrand::f32() * 2.0 - 1.0) * half.x;
            let z = (fastrand::f32() * 2.0 - 1.0) * half.y;
            particles.spray(
                centre + Vec3::new(x, 0.08, z),
                Vec3::Y * 1.2,
                Spray {
                    ramp: Ramp::Slag,
                    count: 2,
                    spread: 0.5,
                    size: 0.04,
                    life: 0.7,
                    gravity: 2.5,
                    drag: 1.0,
                },
            );
            if fastrand::u8(..24) == 0 {
                flashes.add(centre + Vec3::Y * 0.5, Vec3::new(0.8, 0.35, 0.08), 6.0, 0.6);
            }
        }
    }
}

/// Moves particles and fades lights and view reactions.
fn advance(
    time: Res<Time>,
    arena: Res<Arena>,
    player: Res<Player>,
    state: Res<State<Screen>>,
    camera: Single<&Transform, With<WorldCamera>>,
    mut particles: ResMut<Particles>,
    mut flashes: ResMut<Flashes>,
    mut feel: ResMut<Feel>,
    mut mood: ResMut<Mood>,
) {
    let dt = time.delta_secs();
    particles.live.retain_mut(|p| {
        p.age += dt;
        p.velocity.y -= p.gravity * dt;
        p.velocity *= (1.0 - p.drag * dt).max(0.0);
        p.pos += p.velocity * dt;
        let ground = arena.floor_at(p.pos - p.velocity * dt) + 0.01;
        if p.pos.y < ground {
            p.pos.y = ground;
            p.velocity = Vec3::ZERO;
        }
        p.age < p.life
    });

    flashes.0.retain_mut(|f| {
        f.age += dt;
        f.age < f.life
    });
    // The shader takes four: keep the ones that matter most to the view.
    let weight = |f: &Flash| f.radius - f.at.distance(camera.translation) * 0.5;
    flashes.0.sort_by(|a, b| weight(b).total_cmp(&weight(a)));
    let mut lights = [Vec4::ZERO; 8];
    for (i, flash) in flashes.0.iter().take(4).enumerate() {
        let left = 1.0 - flash.age / flash.life;
        lights[i * 2] = flash.at.extend(flash.radius * (0.4 + 0.6 * left));
        lights[i * 2 + 1] = (flash.color * left).extend(0.0);
    }
    mood.lights = lights;

    let fade = |value: &mut f32, rate: f32| *value = (*value - rate * dt).max(0.0);
    let ease = |rate: f32| (rate * dt).min(1.0);
    feel.punch *= 1.0 - ease(11.0);
    feel.kick *= 1.0 - ease(7.0);
    fade(&mut feel.trauma, 1.8);
    fade(&mut feel.hit, 1.0);
    fade(&mut feel.kill, 1.0);
    fade(&mut feel.red, 0.8);
    fade(&mut feel.gold, 0.9);
    fade(&mut feel.dip, 0.7);
    if *state.get() == Screen::InGame {
        let right = Vec3::new(player.yaw.cos(), 0.0, -player.yaw.sin());
        let side = player.velocity.dot(right);
        feel.roll += (-(side / 8.0).clamp(-1.0, 1.0) * 0.035 - feel.roll) * ease(9.0);
        let speed = player.velocity.xz().length();
        let walking = if player.grounded && player.slide <= 0.0 {
            (speed / 8.0).min(1.3)
        } else {
            0.0
        };
        feel.bob += (walking - feel.bob) * ease(8.0);
        feel.stride += dt * speed * 1.25;
    }
}

/// Freezes the world for an instant so that heavy kills land.
fn hitstop(
    real: Res<Time<Real>>,
    state: Res<State<Screen>>,
    mut feel: ResMut<Feel>,
    mut time: ResMut<Time<Virtual>>,
) {
    let frozen = feel.hitstop > 0.0 && *state.get() == Screen::InGame;
    feel.hitstop = (feel.hitstop - real.delta_secs()).max(0.0);
    let speed = if frozen { 0.08 } else { 1.0 };
    if time.relative_speed() != speed {
        time.set_relative_speed(speed);
    }
}

/// Rebuilds the particle and decal meshes.
fn draw(
    particles: Res<Particles>,
    mut decals: ResMut<Decals>,
    layers: Res<Layers>,
    camera: Single<&Transform, With<WorldCamera>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (right, up) = (camera.right(), camera.up());
    let whole = Rect::new(0.0, 0.0, 1.0, 1.0);
    let mut quads = Quads::new();
    for p in &particles.live {
        let half = p.size / 2.0;
        quads.push(
            p.pos,
            *right * half,
            *up * half,
            whole,
            p.ramp.color(p.age / p.life),
        );
    }
    if let Some(mut mesh) = meshes.get_mut(&layers.particles) {
        quads.write(&mut mesh);
    }
    if !decals.dirty {
        return;
    }
    decals.dirty = false;
    let mut quads = Quads::new();
    for d in &decals.marks {
        let (a, b) = d.normal.any_orthonormal_pair();
        let (sin, cos) = d.angle.sin_cos();
        let half = d.size / 2.0;
        let corner = Vec2::new(f32::from(d.cell % 2), f32::from(d.cell / 2)) * 0.5;
        quads.push(
            d.at,
            (a * cos + b * sin) * half,
            (b * cos - a * sin) * half,
            Rect::from_corners(corner, corner + Vec2::splat(0.5)),
            Vec3::splat(d.light * 0.8),
        );
    }
    if let Some(mut mesh) = meshes.get_mut(&layers.decals) {
        quads.write(&mut mesh);
    }
}

/// Whether a point is on the face of a door or a lift.
fn on_mover(arena: &Arena, at: Vec3) -> bool {
    let doors = arena.doors.iter().filter(|d| d.solid()).map(|d| &d.block);
    doors
        .chain(arena.lifts.iter().map(|l| &l.block))
        .any(|b| at.cmpge(b.min - 0.02).all() && at.cmple(b.max + 0.02).all())
}

/// Wipes marks when a run ends so the next one starts clean.
fn clear(
    mut decals: ResMut<Decals>,
    mut particles: ResMut<Particles>,
    mut flashes: ResMut<Flashes>,
    mut feel: ResMut<Feel>,
) {
    decals.clear();
    particles.live.clear();
    flashes.0.clear();
    *feel = Feel::default();
}

/// Owns the effects that decorate simulation events.
pub struct FxPlugin;

impl Plugin for FxPlugin {
    /// Registers effect resources and systems.
    fn build(&self, app: &mut App) {
        app.init_resource::<Particles>()
            .init_resource::<Decals>()
            .init_resource::<Flashes>()
            .init_resource::<Feel>()
            .add_systems(Startup, setup)
            .add_systems(
                Update,
                (
                    react,
                    ambient.run_if(world_moving),
                    advance.run_if(world_moving),
                    hitstop,
                    draw,
                )
                    .chain(),
            )
            // A new arena starts clean, whether by restart or by moving on.
            .add_systems(Update, clear.run_if(new_level).before(react))
            .add_systems(OnEnter(Screen::MainMenu), clear)
            .add_systems(OnExit(Screen::GameOver), clear);
    }
}

/// A short burst of small pieces.
fn fine(ramp: Ramp, count: u32, spread: f32) -> Spray {
    Spray {
        ramp,
        count: count as _,
        spread,
        size: 0.06,
        life: 0.6,
        gravity: 8.0,
        drag: 2.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_buffers_stay_capped_and_keep_marks_apart() {
        let mut decals = Decals::default();
        for _ in 0..MAX_DECALS + 2 {
            decals.add(Mark::Hole, Vec3::ZERO, Vec3::Y, 0.1, 1.0);
        }
        let marks = &decals.marks;
        assert_eq!(marks.len(), MAX_DECALS);
        assert_ne!(marks[MAX_DECALS - 1].at.y, marks[MAX_DECALS - 2].at.y);
    }
}
