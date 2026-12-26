//! Hand-coded paint for the monster skin atlases.

use noise::{Fbm, MultiFractal, NoiseFn, Perlin};

use super::monsters::{Kind, tile};

/// Side of a skin atlas in pixels: four by four cells.
pub const SIZE: u32 = 128;

const CELL: u32 = SIZE / 4;

type Rgb = [u8; 3];

/// The colours that tell one monster from another.
struct Coat {
    hide: Rgb,
    belly: Rgb,
    plate: Rgb,
    leather: Rgb,
    trim: Rgb,
    eye: Rgb,
}

/// The colours of one kind of monster.
fn coat(kind: Kind) -> Coat {
    match kind {
        Kind::Gnasher => Coat {
            hide: [134, 72, 50],
            belly: [166, 112, 84],
            plate: [96, 88, 80],
            leather: [78, 48, 32],
            trim: [120, 68, 36],
            eye: [255, 214, 64],
        },
        Kind::Retcher => Coat {
            hide: [112, 104, 52],
            belly: [146, 134, 74],
            plate: [96, 88, 70],
            leather: [70, 60, 34],
            trim: [110, 90, 40],
            eye: [214, 255, 80],
        },
        Kind::Warden => Coat {
            hide: [120, 96, 84],
            belly: [140, 116, 100],
            plate: [98, 108, 114],
            leather: [86, 60, 40],
            trim: [142, 80, 40],
            eye: [255, 62, 30],
        },
        Kind::Hulk => Coat {
            hide: [176, 156, 138],
            belly: [188, 164, 146],
            plate: [112, 92, 76],
            leather: [120, 96, 84],
            trim: [132, 76, 42],
            eye: [255, 150, 40],
        },
    }
}

const BONE_WHITE: Rgb = [206, 190, 148];
const BLOOD: Rgb = [122, 22, 16];
const DARK: Rgb = [30, 22, 18];

fn scale(color: Rgb, factor: f32) -> Rgb {
    color.map(|c| (f32::from(c) * factor).clamp(0.0, 255.0) as u8)
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| (f32::from(a[i]) * (1.0 - t) + f32::from(b[i]) * t) as u8)
}

fn hash(x: u32, y: u32) -> f32 {
    let h = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263));
    let h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    (h >> 24) as f32 / 255.0
}

/// The colour of one pixel of one cell; `n` and `m` are two noise fields.
fn texel(coat: &Coat, cell: u8, x: u32, y: u32, n: f32, m: f32) -> Rgb {
    let speck = (hash(x + u32::from(cell) * 71, y) - 0.5) * 0.22;
    let base = 1.0 + n * 0.55 + speck;
    let edge = x.min(y).min(CELL - 1 - x).min(CELL - 1 - y);
    let (fx, fy) = (x as f32, y as f32);
    match cell {
        tile::HIDE | tile::BACK => {
            // Muscle striations that bend with the noise, scars and sores.
            let fibre = ((fy * 0.55 + m * 5.0 + (fx * 0.2).sin()).sin()).abs();
            let shadow = if fibre < 0.28 { 0.66 } else { 1.0 };
            let back = if cell == tile::BACK { 0.72 } else { 1.0 };
            let mut color = scale(coat.hide, base * shadow * back);
            if m > 0.42 {
                color = mix(color, BLOOD, (m - 0.42) * 4.0);
            }
            if (x + 2 * y).is_multiple_of(29) && n > 0.05 {
                color = scale(color, 1.35);
            }
            color
        }
        tile::BELLY => {
            let rib = if (y + (m * 4.0) as u32) % 7 < 2 {
                0.7
            } else {
                1.05
            };
            let vein = (fx * 0.35 + m * 9.0).sin().abs() < 0.09;
            let color = scale(coat.belly, base * rib);
            if vein { mix(color, BLOOD, 0.55) } else { color }
        }
        tile::PLATE | tile::TRIM => {
            let paint = if cell == tile::TRIM {
                coat.trim
            } else {
                coat.plate
            };
            let bevel = match edge {
                0 => 0.45,
                1 => 1.45,
                _ => 1.0,
            };
            let rivet = (x % 16 == 3 || x % 16 == 4) && (y % 16 == 3 || y % 16 == 4);
            let scratch = (x * 3 + y * 5).is_multiple_of(37) && m > -0.1;
            let mut color = scale(paint, base * bevel);
            if rivet {
                color = scale(paint, if (x + y).is_multiple_of(2) { 1.7 } else { 0.6 });
            }
            if scratch {
                color = scale(paint, 1.6);
            }
            if m > 0.2 {
                color = mix(color, [110, 56, 26], (m - 0.2) * 3.0);
            }
            if n < -0.4 {
                color = mix(color, BLOOD, 0.6);
            }
            color
        }
        tile::LEATHER => {
            let stitch = x % 11 == 5 && y % 4 < 2;
            let crease = if (y + (n * 6.0).abs() as u32).is_multiple_of(9) {
                0.62
            } else {
                1.0
            };
            if stitch {
                scale(BONE_WHITE, 0.7)
            } else {
                scale(coat.leather, base * crease)
            }
        }
        tile::BONE => {
            let tip = 1.15 - fy / CELL as f32 * 0.5;
            let crack = (fx * 0.6 + m * 11.0).sin().abs() < 0.07;
            scale(BONE_WHITE, base * tip * if crack { 0.55 } else { 1.0 })
        }
        tile::FACE => {
            // Riveted faceplate: brow ridge, sockets and a slotted mouth.
            let brow = (7..11).contains(&y);
            let slot = (21..29).contains(&y) && (6..26).contains(&x) && x % 4 < 2;
            let socket = (11..15).contains(&y) && (4..28).contains(&x);
            if slot || socket {
                DARK
            } else if brow {
                scale(coat.plate, 1.35 * base)
            } else {
                scale(coat.plate, base * if edge < 2 { 0.5 } else { 0.85 })
            }
        }
        tile::EYE => {
            let core = fx - 16.0;
            if core.abs() < 3.0 {
                [255, 250, 220]
            } else {
                coat.eye
            }
        }
        tile::MAW => {
            let tooth =
                (y < 7 && (x % 6) as i32 - 3 < 4 - y as i32 / 2) || (y > 24 && (x % 7) > (31 - y));
            if tooth && !x.is_multiple_of(6) {
                scale(BONE_WHITE, base)
            } else {
                scale(mix(BLOOD, DARK, (m + 0.4) * 0.9), 1.0 + speck)
            }
        }
        tile::MEAT => {
            let fat = m > 0.3;
            let color = if fat { [190, 140, 110] } else { [140, 26, 20] };
            scale(color, base * if n < -0.2 { 0.6 } else { 1.0 })
        }
        tile::CLAW => {
            let shine = if x % 13 == 2 { 1.8 } else { 1.0 };
            scale([58, 46, 38], base * shine)
        }
        tile::EMBER => {
            // A fire seen through a grille.
            let heat = 1.0 - ((fx - 16.0).hypot(fy - 18.0) / 22.0) + n * 0.5;
            let color = mix([150, 34, 8], [255, 190, 60], heat);
            let color = if heat > 0.85 { [255, 244, 190] } else { color };
            if y % 8 < 1 { scale(color, 0.45) } else { color }
        }
        tile::SORE => {
            let heat = 0.7 + n * 0.8 + speck;
            mix(scale(coat.eye, 0.35), coat.eye, heat)
        }
        _ => scale(coat.hide, base),
    }
}

/// The RGBA pixels of a monster's atlas.
pub fn paint(kind: Kind) -> Vec<u8> {
    let coat = coat(kind);
    let grain = Fbm::<Perlin>::new(11 + kind as u32)
        .set_frequency(0.13)
        .set_octaves(4);
    let blotch = Fbm::<Perlin>::new(53 + kind as u32)
        .set_frequency(0.07)
        .set_octaves(3);
    (0..SIZE * SIZE)
        .flat_map(|i| {
            let (x, y) = (i % SIZE, i / SIZE);
            let cell = (y / CELL * 4 + x / CELL) as u8;
            let at = [f64::from(x) + 0.5, f64::from(y) + 0.5];
            let n = grain.get(at) as f32;
            let m = blotch.get(at) as f32;
            let [r, g, b] = texel(&coat, cell, x % CELL, y % CELL, n, m);
            [r, g, b, 255]
        })
        .collect()
}
