//! Hand-coded paint for the monster skin atlases.

use noise::{Fbm, MultiFractal, NoiseFn, Perlin};

use prodigon_sim::enemy::Species;

use super::monsters::tile;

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

/// The colours of one species.
fn coat(species: Species) -> Coat {
    use Species as S;
    let of = |hide, belly, plate, leather, trim, eye| Coat {
        hide,
        belly,
        plate,
        leather,
        trim,
        eye,
    };
    match species {
        S::Ramhound => of(
            [120, 74, 58],
            [150, 104, 84],
            [112, 102, 92],
            [72, 46, 36],
            [120, 37, 29],
            [255, 214, 64],
        ),
        S::Leechling => of(
            [92, 34, 44],
            [134, 58, 66],
            [70, 40, 42],
            [72, 46, 36],
            [92, 17, 22],
            [255, 214, 64],
        ),
        S::Carver => of(
            [140, 120, 104],
            [170, 150, 128],
            [120, 124, 132],
            [72, 46, 36],
            [140, 60, 52],
            [255, 214, 64],
        ),
        S::Kilnback => of(
            [104, 70, 52],
            [136, 96, 70],
            [72, 56, 46],
            [72, 46, 36],
            [104, 35, 26],
            [255, 214, 64],
        ),
        S::Smelter => of(
            [150, 86, 40],
            [182, 120, 62],
            [82, 60, 44],
            [72, 46, 36],
            [150, 43, 20],
            [255, 214, 64],
        ),
        S::Drowner => of(
            [58, 96, 92],
            [92, 134, 122],
            [96, 92, 66],
            [72, 46, 36],
            [58, 48, 46],
            [255, 214, 64],
        ),
        S::Frostjaw => of(
            [120, 146, 166],
            [168, 190, 204],
            [92, 108, 130],
            [72, 46, 36],
            [120, 73, 83],
            [255, 214, 64],
        ),
        S::Slab => of(
            [96, 96, 100],
            [128, 126, 124],
            [110, 112, 120],
            [72, 46, 36],
            [96, 48, 50],
            [255, 214, 64],
        ),
        S::Mimic => of(
            [116, 82, 44],
            [146, 110, 64],
            [124, 104, 58],
            [72, 46, 36],
            [116, 41, 22],
            [255, 214, 64],
        ),
        S::Wraith => of(
            [66, 58, 86],
            [104, 94, 130],
            [48, 42, 64],
            [72, 46, 36],
            [66, 29, 43],
            [255, 214, 64],
        ),
        S::Cinderwasp => of(
            [140, 62, 26],
            [196, 108, 36],
            [52, 36, 30],
            [72, 46, 36],
            [140, 31, 13],
            [255, 214, 64],
        ),
        S::Gasbag => of(
            [130, 140, 66],
            [170, 178, 96],
            [84, 88, 48],
            [72, 46, 36],
            [130, 70, 33],
            [255, 214, 64],
        ),
        S::Hookwing => of(
            [86, 52, 48],
            [122, 84, 72],
            [60, 54, 60],
            [72, 46, 36],
            [86, 26, 24],
            [255, 214, 64],
        ),
        S::VultureEngine => of(
            [104, 88, 70],
            [132, 116, 94],
            [86, 80, 76],
            [72, 46, 36],
            [104, 44, 35],
            [255, 214, 64],
        ),
        S::Censer => of(
            [78, 96, 48],
            [112, 132, 70],
            [104, 88, 40],
            [72, 46, 36],
            [78, 48, 24],
            [255, 214, 64],
        ),
        S::Gravecaller => of(
            [52, 48, 56],
            [138, 132, 120],
            [40, 36, 44],
            [72, 46, 36],
            [52, 24, 28],
            [255, 214, 64],
        ),
        S::ValvePriest => of(
            [132, 62, 50],
            [170, 96, 70],
            [136, 112, 58],
            [72, 46, 36],
            [132, 31, 25],
            [255, 214, 64],
        ),
        S::Mender => of(
            [150, 150, 124],
            [188, 188, 160],
            [86, 110, 84],
            [72, 46, 36],
            [150, 75, 62],
            [255, 214, 64],
        ),
        S::Shellbearer => of(
            [72, 84, 96],
            [104, 118, 128],
            [96, 100, 108],
            [72, 46, 36],
            [72, 42, 48],
            [255, 214, 64],
        ),
        S::Drummer => of(
            [136, 54, 30],
            [170, 86, 48],
            [92, 58, 36],
            [72, 46, 36],
            [136, 27, 15],
            [255, 214, 64],
        ),
        S::Lamplighter => of(
            [156, 128, 72],
            [190, 164, 100],
            [80, 64, 40],
            [72, 46, 36],
            [156, 64, 36],
            [255, 214, 64],
        ),
        S::Puppeteer => of(
            [92, 40, 78],
            [128, 66, 108],
            [56, 34, 52],
            [72, 46, 36],
            [92, 20, 39],
            [255, 214, 64],
        ),
        S::Skullcap => of(
            [170, 158, 130],
            [206, 194, 162],
            [110, 86, 70],
            [72, 46, 36],
            [170, 79, 65],
            [255, 214, 64],
        ),
        S::Spinegraft => of(
            [102, 66, 82],
            [138, 94, 110],
            [90, 84, 80],
            [72, 46, 36],
            [102, 33, 41],
            [255, 214, 64],
        ),
        S::Swellworm => of(
            [168, 104, 112],
            [204, 144, 148],
            [120, 72, 76],
            [72, 46, 36],
            [168, 52, 56],
            [255, 214, 64],
        ),
        S::Splitlouse => of(
            [96, 104, 52],
            [134, 142, 74],
            [62, 66, 36],
            [72, 46, 36],
            [96, 52, 26],
            [255, 214, 64],
        ),
        S::Gnasher => of(
            [134, 72, 50],
            [166, 112, 84],
            [96, 88, 80],
            [78, 48, 32],
            [120, 68, 36],
            [255, 214, 64],
        ),
        S::Retcher => of(
            [112, 104, 52],
            [146, 134, 74],
            [96, 88, 70],
            [70, 60, 34],
            [110, 90, 40],
            [214, 255, 80],
        ),
        S::Warden => of(
            [120, 96, 84],
            [140, 116, 100],
            [98, 108, 114],
            [86, 60, 40],
            [142, 80, 40],
            [255, 62, 30],
        ),
        S::Hulk => of(
            [176, 156, 138],
            [188, 164, 146],
            [112, 92, 76],
            [120, 96, 84],
            [132, 76, 42],
            [255, 150, 40],
        ),
        S::Skitter => of(
            [74, 52, 40],
            [110, 76, 56],
            [64, 56, 50],
            [50, 36, 26],
            [96, 52, 28],
            [255, 90, 40],
        ),
        S::Bloater => of(
            [140, 110, 60],
            [180, 150, 90],
            [90, 80, 60],
            [80, 60, 34],
            [120, 90, 40],
            [255, 170, 40],
        ),
        S::Creeper => of(
            [150, 140, 126],
            [170, 158, 140],
            [80, 76, 72],
            [90, 80, 68],
            [110, 80, 56],
            [255, 62, 30],
        ),
        S::Shrike => of(
            [90, 62, 66],
            [130, 96, 90],
            [84, 70, 70],
            [96, 56, 50],
            [120, 60, 40],
            [255, 214, 64],
        ),
        S::Tether => of(
            [110, 70, 62],
            [132, 90, 76],
            [120, 74, 52],
            [60, 40, 34],
            [164, 96, 44],
            [255, 150, 40],
        ),
        S::Sightline => of(
            [96, 92, 82],
            [116, 108, 96],
            [70, 78, 70],
            [54, 50, 40],
            [100, 84, 52],
            [255, 40, 30],
        ),
        S::Bulwark => of(
            [150, 120, 104],
            [170, 142, 124],
            [104, 100, 96],
            [100, 72, 56],
            [150, 96, 48],
            [255, 214, 64],
        ),
        S::Stitcher => of(
            [160, 150, 120],
            [180, 168, 140],
            [86, 70, 80],
            [70, 40, 44],
            [110, 46, 40],
            [190, 255, 90],
        ),
        S::Nest => of(
            [120, 60, 48],
            [160, 88, 68],
            [90, 70, 56],
            [80, 40, 30],
            [110, 60, 36],
            [255, 190, 60],
        ),
        S::FurnaceTitan => of(
            [80, 62, 54],
            [120, 84, 60],
            [86, 66, 52],
            [60, 40, 30],
            [180, 92, 34],
            [255, 200, 70],
        ),
        S::DrownedEngine => of(
            [86, 106, 92],
            [110, 128, 108],
            [96, 112, 104],
            [60, 70, 56],
            [130, 110, 56],
            [180, 255, 160],
        ),
        S::MotherStitch => of(
            [168, 128, 116],
            [190, 150, 132],
            [100, 80, 80],
            [96, 46, 40],
            [130, 40, 34],
            [255, 80, 50],
        ),
        S::Bellkeeper => of(
            [96, 92, 104],
            [120, 112, 120],
            [70, 68, 78],
            [50, 42, 46],
            [176, 130, 56],
            [255, 244, 190],
        ),
        S::Stormkite => of(
            [92, 84, 96],
            [128, 112, 120],
            [60, 54, 70],
            [70, 30, 34],
            [180, 60, 40],
            [255, 200, 90],
        ),
        S::Hivemind => of(
            [150, 104, 96],
            [186, 138, 116],
            [96, 70, 74],
            [110, 40, 46],
            [150, 50, 40],
            [190, 255, 90],
        ),
        S::SlagSerpent => of(
            [104, 58, 40],
            [160, 84, 44],
            [60, 34, 28],
            [50, 30, 26],
            [210, 110, 40],
            [255, 230, 120],
        ),
        S::Twins => of(
            [150, 140, 128],
            [186, 174, 156],
            [86, 80, 78],
            [60, 40, 42],
            [130, 44, 40],
            [120, 220, 255],
        ),
        S::Chorister => of(
            [196, 188, 170],
            [218, 210, 190],
            [120, 110, 100],
            [90, 30, 36],
            [160, 120, 50],
            [255, 220, 140],
        ),
        S::Ashwalker => of(
            [86, 82, 80],
            [118, 112, 108],
            [52, 48, 48],
            [40, 30, 28],
            [150, 70, 30],
            [255, 150, 60],
        ),
        S::Surgeon => of(
            [170, 178, 170],
            [198, 204, 196],
            [104, 112, 108],
            [110, 24, 20],
            [140, 150, 150],
            [170, 255, 190],
        ),
        S::Keystone => of(
            [96, 74, 70],
            [130, 100, 92],
            [62, 50, 50],
            [80, 30, 30],
            [170, 40, 32],
            [255, 120, 70],
        ),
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
pub fn paint(species: Species) -> Vec<u8> {
    let coat = coat(species);
    let grain = Fbm::<Perlin>::new(11 + species as u32)
        .set_frequency(0.13)
        .set_octaves(4);
    let blotch = Fbm::<Perlin>::new(53 + species as u32)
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
