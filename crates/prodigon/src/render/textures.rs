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

/// Every surface texture in the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tex {
    /// White, for flat coloured parts.
    Flat,
    Concrete,
    Plate,
    Rust,
    Crate,
    Grate,
    Hazard,
    Console,
    /// Pitted metal for actors.
    Grime,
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
    let map = [
        Tex::Flat,
        Tex::Concrete,
        Tex::Plate,
        Tex::Rust,
        Tex::Crate,
        Tex::Grate,
        Tex::Hazard,
        Tex::Console,
        Tex::Grime,
    ]
    .into_iter()
    .map(|tex| {
        let data = (0..SIZE * SIZE)
            .flat_map(|i| {
                let (x, y) = (i % SIZE, i / SIZE);
                let n = grain.get([f64::from(x), f64::from(y)]) as f32;
                let [r, g, b] = texel(tex, x, y, n);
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

/// Cheap per-pixel speckle.
fn hash(x: u32, y: u32) -> f32 {
    let h = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263));
    let h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    (h >> 24) as f32 / 255.0
}

/// The colour of one pixel of a surface.
fn texel(tex: Tex, x: u32, y: u32, n: f32) -> Rgb {
    let speck = (hash(x, y) - 0.5) * 0.18;
    let base = 1.0 + n * 0.45 + speck;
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
    match tex {
        Tex::Flat => [255, 255, 255],
        Tex::Grime => shade([214, 210, 204], 0.95 + n * 0.35 + speck),
        Tex::Concrete => {
            let seam = if edge(32) == 0 { 0.55 } else { 1.0 };
            let stain = if n > 0.28 {
                palette::RUST_DARK
            } else {
                palette::SLATE
            };
            shade(stain, base * seam)
        }
        Tex::Plate => {
            let bevel = match edge(32) {
                0 => 0.45,
                1 => 1.3,
                _ => 1.0,
            };
            if rivet(32, 4) {
                shade(palette::SLATE_LIGHT, 0.95 + speck)
            } else {
                shade(palette::SLATE, base * bevel * 0.9)
            }
        }
        Tex::Rust => {
            let drip = 1.0 + (hash(x / 3, 0) - 0.5) * 0.35;
            let color = if n > 0.1 {
                palette::RUST
            } else {
                palette::RUST_DARK
            };
            let band = if y % 16 < 2 { 0.6 } else { 1.0 };
            shade(color, base * drip * band)
        }
        Tex::Crate => {
            let frame = edge(64) < 5 || x.abs_diff(y) < 3 || x.abs_diff(63 - y) < 3;
            if rivet(64, 3) {
                shade(palette::SLATE_LIGHT, 0.9)
            } else if frame {
                shade(palette::RUST, base * 0.9)
            } else {
                shade(
                    palette::OCHRE,
                    base * if x.is_multiple_of(9) { 0.6 } else { 0.9 },
                )
            }
        }
        Tex::Grate => {
            let hole = x % 8 >= 2 && y % 8 >= 2;
            if hole {
                shade(palette::IRON, 0.6 + speck)
            } else {
                shade(palette::SLATE, base)
            }
        }
        Tex::Hazard => {
            let stripe = ((x + y) / 11).is_multiple_of(2);
            shade(
                if stripe {
                    palette::SULFUR
                } else {
                    palette::IRON
                },
                base * 0.9,
            )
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
    }
}
