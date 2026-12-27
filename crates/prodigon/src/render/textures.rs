//! Small procedural textures, sampled nearest-neighbour.

use std::collections::HashMap;

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use noise::{Fbm, MultiFractal, NoiseFn, Perlin};

use crate::palette::{self, Rgb};

const SIZE: u32 = 64;

/// The surfaces of the level and its props; monsters and weapons have atlases.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tex {
    /// White, for flat coloured parts.
    Flat,
    /// Cracked flagstones underfoot.
    Concrete,
    /// Riveted iron panels.
    Plate,
    /// Corrugated, streaked rust.
    Rust,
    Crate,
    Grate,
    Hazard,
    Console,
    /// Pitted metal for props.
    Grime,
    /// Mortared stone blocks for the walls.
    Stone,
    /// Molten slag.
    Slag,
    /// Brick overgrown with slime.
    Moss,
    /// Iron plate under rime.
    Frost,
    /// Great blocks of dark dressed stone.
    Ashlar,
    /// Water with current running through it.
    Water,
    /// Something thick and unwholesome.
    Murk,
    /// Drifts of cinder over burnt ground.
    Ash,
    /// Square glazed tiles, cracked and stained.
    Tile,
    /// Heavy cloud lit from below by the works, seen where a roof is gone.
    Sky,
}

impl Tex {
    const ALL: [Self; 19] = [
        Self::Flat,
        Self::Concrete,
        Self::Plate,
        Self::Rust,
        Self::Crate,
        Self::Grate,
        Self::Hazard,
        Self::Console,
        Self::Grime,
        Self::Stone,
        Self::Slag,
        Self::Moss,
        Self::Frost,
        Self::Ashlar,
        Self::Water,
        Self::Murk,
        Self::Sky,
        Self::Ash,
        Self::Tile,
    ];
}

/// The generated images, looked up by surface.
#[derive(Resource)]
pub struct Textures(HashMap<Tex, Handle<Image>>);

impl Textures {
    /// The image for a surface.
    pub fn get(&self, tex: Tex) -> Handle<Image> {
        self.0[&tex].clone()
    }
}

/// Generates all textures at startup.
pub fn build(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let grain = Fbm::<Perlin>::new(7).set_frequency(0.11).set_octaves(4);
    let blotch = Fbm::<Perlin>::new(19).set_frequency(0.055).set_octaves(3);
    let map = Tex::ALL
        .into_iter()
        .map(|tex| {
            let data = (0..SIZE * SIZE)
                .flat_map(|i| {
                    let (x, y) = (i % SIZE, i / SIZE);
                    let at = [f64::from(x), f64::from(y)];
                    let n = grain.get(at) as f32;
                    let m = blotch.get(at) as f32;
                    let [r, g, b] = texel(tex, x, y, n, m);
                    [r, g, b, 255]
                })
                .collect();
            (tex, images.add(image(SIZE, SIZE, data)))
        })
        .collect();
    commands.insert_resource(Textures(map));
}

/// A tiling, nearest-filtered image from RGBA bytes.
pub fn image(width: u32, height: u32, data: Vec<u8>) -> Image {
    let mut image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::nearest()
    });
    image
}

fn shade(color: Rgb, factor: f32) -> Rgb {
    color.map(|c| (f32::from(c) * factor).clamp(0.0, 255.0) as u8)
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| (f32::from(a[i]) * (1.0 - t) + f32::from(b[i]) * t) as u8)
}

/// Cheap per-pixel speckle.
fn hash(x: u32, y: u32) -> f32 {
    let h = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263));
    let h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    (h >> 24) as f32 / 255.0
}

/// Position inside a course of offset masonry: block id and pixel within it.
fn masonry(x: u32, y: u32, width: u32, height: u32) -> (u32, u32, u32) {
    let row = y / height;
    let shifted = (x + (row % 2) * width / 2) % SIZE;
    (row * 7 + shifted / width, shifted % width, y % height)
}

/// The colour of one pixel of a surface; `n` and `m` are two noise fields.
fn texel(tex: Tex, x: u32, y: u32, n: f32, m: f32) -> Rgb {
    let speck = (hash(x, y) - 0.5) * 0.24;
    let base = 1.0 + n * 0.55 + speck;
    // Distance to the edge of a square tile of the given size.
    let edge = |size: u32| {
        let (u, v) = (x % size, y % size);
        u.min(v).min(size - 1 - u).min(size - 1 - v)
    };
    let rivet = |size: u32, inset: u32| {
        let (u, v) = (x % size, y % size);
        let near = |a: u32| a.abs_diff(inset) <= 1 || a.abs_diff(size - 1 - inset) <= 1;
        near(u) && near(v)
    };
    let grime = |color: Rgb| mix(color, [52, 36, 22], (m - 0.05) * 1.8);
    match tex {
        Tex::Flat => [255, 255, 255],
        Tex::Grime => grime(shade([186, 176, 164], 0.95 + n * 0.45 + speck)),
        Tex::Concrete => {
            let (block, u, v) = masonry(x, y, 32, 32);
            let tone = 0.82 + hash(block, 3) * 0.32;
            let crack = (n * 9.0 + m * 5.0).sin().abs() < 0.08 && hash(block, 9) > 0.35;
            let color = shade([96, 84, 70], base * tone);
            if u == 0 || v == 0 {
                shade(color, 0.45)
            } else if u == 1 || v == 1 {
                shade(color, 1.28)
            } else if crack {
                shade(color, 0.55)
            } else {
                grime(color)
            }
        }
        Tex::Stone => {
            let (block, u, v) = masonry(x, y, 32, 16);
            let tone = 0.7 + hash(block, 5) * 0.55;
            let color = if hash(block, 11) > 0.72 {
                [112, 82, 58]
            } else {
                [98, 90, 78]
            };
            let color = shade(color, base * tone);
            // Mortar, then a lit top edge and a shadowed bottom edge.
            if v == 0 || u == 0 {
                shade([48, 40, 32], base)
            } else if v <= 2 {
                shade(color, 1.34)
            } else if v >= 14 {
                shade(color, 0.62)
            } else {
                grime(color)
            }
        }
        Tex::Plate => {
            let bevel = match edge(32) {
                0 => 0.4,
                1 => 1.4,
                _ => 1.0,
            };
            let streak = 1.0 + (hash(x / 2, 1) - 0.5) * 0.3 * (y as f32 / SIZE as f32);
            if rivet(32, 4) {
                shade([150, 138, 118], 0.95 + speck * 2.0)
            } else {
                grime(shade([92, 86, 78], base * bevel * streak))
            }
        }
        Tex::Rust => {
            let drip = 1.0 + (hash(x / 3, 0) - 0.5) * 0.45;
            let color = if m > 0.08 {
                palette::RUST
            } else {
                palette::RUST_DARK
            };
            let rib = match x % 16 {
                0 | 1 => 0.55,
                2 | 3 => 1.35,
                _ => 1.0,
            };
            let band = if y % 32 < 3 { 0.6 } else { 1.0 };
            shade(color, base * drip * rib * band)
        }
        Tex::Crate => {
            let frame = edge(64) < 6 || x.abs_diff(y) < 4 || x.abs_diff(63 - y) < 4;
            let plank = if x.is_multiple_of(9) { 0.55 } else { 0.95 };
            let wood = 1.0 + ((y as f32 * 0.7 + n * 8.0).sin()) * 0.1;
            if rivet(64, 3) {
                shade([140, 128, 108], 0.95)
            } else if frame {
                let lip = if edge(64) == 0 { 0.5 } else { 1.0 };
                grime(shade([92, 62, 38], base * lip))
            } else {
                grime(shade([134, 96, 52], base * plank * wood))
            }
        }
        Tex::Grate => {
            let hole = x % 8 >= 2 && y % 8 >= 2;
            if hole {
                shade([34, 28, 24], 0.8 + speck)
            } else {
                let lit = if x.is_multiple_of(8) || y.is_multiple_of(8) {
                    1.3
                } else {
                    0.9
                };
                grime(shade([108, 98, 84], base * lit))
            }
        }
        Tex::Hazard => {
            let stripe = ((x + y) / 11).is_multiple_of(2);
            let color = if stripe {
                palette::SULFUR
            } else {
                palette::IRON
            };
            let worn = if m > 0.18 { 0.6 } else { 0.95 };
            grime(shade(color, base * worn))
        }
        Tex::Console => {
            if edge(64) < 4 {
                shade(palette::SLATE_DARK, base)
            } else if y % 6 < 2 && hash(x / 4, y / 6) > 0.4 {
                [235, 225, 150]
            } else {
                [46, 44, 26]
            }
        }
        Tex::Moss => {
            let (block, u, v) = masonry(x, y, 16, 8);
            let tone = 0.7 + hash(block, 7) * 0.5;
            let brick = shade([104, 72, 54], base * tone);
            let slime = mix(brick, [58, 84, 40], (n + m + 0.25) * 1.6);
            if u == 0 || v == 0 {
                shade([40, 44, 30], base)
            } else if v == 1 {
                shade(slime, 1.25)
            } else {
                slime
            }
        }
        Tex::Frost => {
            let bevel = match edge(32) {
                0 => 0.5,
                1 => 1.25,
                _ => 1.0,
            };
            let iron = shade([86, 96, 104], base * bevel);
            let rime = ((m * 2.2 + 0.2) + (y as f32 / SIZE as f32 - 0.5) * 0.5).clamp(0.0, 1.0);
            if rivet(32, 4) {
                [160, 172, 180]
            } else {
                mix(iron, shade([176, 190, 196], 1.0 + speck), rime)
            }
        }
        Tex::Ashlar => {
            let (block, u, v) = masonry(x, y, 64, 32);
            let tone = 0.72 + hash(block, 13) * 0.4;
            let color = shade([70, 62, 68], base * tone);
            let crack = (n * 11.0 - m * 6.0).sin().abs() < 0.06;
            if u <= 1 || v <= 1 {
                shade([26, 22, 26], base)
            } else if v <= 4 {
                shade(color, 1.3)
            } else if v >= 29 || crack {
                shade(color, 0.6)
            } else {
                color
            }
        }
        Tex::Water => {
            let ripple = (n * 8.0 + m * 6.0 + y as f32 * 0.2).sin();
            if ripple.abs() < 0.07 {
                [178, 220, 226]
            } else if ripple > 0.5 {
                shade([44, 92, 96], 1.0 + speck)
            } else {
                shade([22, 56, 66], base)
            }
        }
        Tex::Ash => {
            let tone = 58.0 + n * 34.0 + m * 26.0;
            let ember = if m > 0.42 && n > 0.3 { 90.0 } else { 0.0 };
            [
                (tone + ember) as u8,
                (tone * 0.92 + ember * 0.35) as u8,
                (tone * 0.86) as u8,
            ]
        }
        Tex::Tile => {
            let grout = x.is_multiple_of(16) || y.is_multiple_of(16);
            let stain = (m * 90.0).max(0.0);
            let tone = if grout { 74.0 } else { 150.0 + n * 24.0 } - stain;
            let blood = if m > 0.45 { 46.0 } else { 0.0 };
            [
                (tone + blood) as u8,
                (tone * 0.98 - blood * 0.5) as u8,
                (tone * 0.9 - blood * 0.5) as u8,
            ]
        }
        Tex::Murk => {
            let swirl = (n * 6.0 - m * 10.0).sin().abs();
            if swirl < 0.12 {
                [150, 188, 72]
            } else if swirl < 0.4 {
                shade([72, 88, 34], 1.0 + speck)
            } else {
                shade([28, 26, 30], base)
            }
        }
        Tex::Sky => {
            let cloud = (n * 3.0 + m * 4.0).sin() * 0.5 + 0.5;
            mix([46, 24, 30], [150, 74, 40], cloud * cloud + speck * 0.2)
        }
        Tex::Slag => {
            // Dark crust floating on bright cracks.
            let vein = (n * 7.0 + m * 9.0).sin().abs();
            if vein < 0.18 {
                [255, 222, 110]
            } else if vein < 0.45 {
                shade([232, 108, 22], 1.0 + speck)
            } else {
                shade([112, 34, 10], base)
            }
        }
    }
}
