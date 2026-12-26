//! The wordmark and death skull, rasterised from their pixel drawings.

use bevy::prelude::*;
use bevy_egui::egui::{self, Color32, ColorImage, TextureHandle, TextureOptions};

use crate::palette::{self, Rgb};

/// Title design variant A, the heavy bevelled block.
const WORDMARK: [&str; 6] = [
    "██████╗  ██████╗   ██████╗  ██████╗  ██╗  ██████╗   ██████╗  ███╗   ██╗",
    "██╔══██╗ ██╔══██╗ ██╔═══██╗ ██╔══██╗ ██║ ██╔════╝  ██╔═══██╗ ████╗  ██║",
    "██████╔╝ ██████╔╝ ██║   ██║ ██║  ██║ ██║ ██║  ███╗ ██║   ██║ ██╔██╗ ██║",
    "██╔═══╝  ██╔══██╗ ██║   ██║ ██║  ██║ ██║ ██║   ██║ ██║   ██║ ██║╚██╗██║",
    "██║      ██║  ██║ ╚██████╔╝ ██████╔╝ ██║ ╚██████╔╝ ╚██████╔╝ ██║ ╚████║",
    "╚═╝      ╚═╝  ╚═╝  ╚═════╝  ╚═════╝  ╚═╝  ╚═════╝   ╚═════╝  ╚═╝  ╚═══╝",
];

const SKULL: [&str; 14] = [
    "....########....",
    "..############..",
    ".##############.",
    "################",
    "###....##....###",
    "##......#.....##",
    "##......#.....##",
    "###....###....##",
    "######.##.######",
    ".#####....#####.",
    "..############..",
    "...#.##.##.#....",
    "...#.##.##.#....",
    "....########....",
];

/// Pixels per character cell, keeping the drawing's terminal aspect.
const CELL: (usize, usize) = (4, 8);

/// The title and skull textures.
#[derive(Resource)]
pub struct Art {
    pub wordmark: TextureHandle,
    pub skull: TextureHandle,
}

/// egui's context only exists during its pass, so textures load on first use.
pub fn load_art_pending() {}

/// The title and skull textures, created on first use.
pub fn art(ctx: &egui::Context, cache: &mut Option<Art>) -> (TextureHandle, TextureHandle) {
    let art = cache.get_or_insert_with(|| Art {
        wordmark: ctx.load_texture("wordmark", wordmark(), TextureOptions::NEAREST),
        skull: ctx.load_texture("skull", skull(), TextureOptions::NEAREST),
    });
    (art.wordmark.clone(), art.skull.clone())
}

fn shade(c: Rgb, factor: f32) -> Color32 {
    let k = |v: u8| (f32::from(v) * factor).clamp(0.0, 255.0) as u8;
    Color32::from_rgb(k(c[0]), k(c[1]), k(c[2]))
}

fn noise(x: usize, y: usize) -> f32 {
    let h = (x as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((y as u32).wrapping_mul(668_265_263));
    let h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    (h >> 24) as f32 / 255.0
}

/// Which sides a box drawing glyph connects to: up, down, left, right.
fn links(glyph: char) -> Option<[bool; 4]> {
    Some(match glyph {
        '║' => [true, true, false, false],
        '═' => [false, false, true, true],
        '╔' => [false, true, false, true],
        '╗' => [false, true, true, false],
        '╚' => [true, false, false, true],
        '╝' => [true, false, true, false],
        _ => return None,
    })
}

/// Draws the PRODIGON title bitmap.
fn wordmark() -> ColorImage {
    let grid: Vec<Vec<char>> = WORDMARK.iter().map(|row| row.chars().collect()).collect();
    let columns = grid.iter().map(Vec::len).max().unwrap_or(0);
    let (width, height) = (columns * CELL.0 + 2, grid.len() * CELL.1 + 2);
    let mut pixels = vec![Color32::TRANSPARENT; width * height];

    // Raised faces first, as a mask of solid pixels.
    let mut solid = vec![false; width * height];
    for (row, line) in grid.iter().enumerate() {
        for (column, &glyph) in line.iter().enumerate() {
            if glyph == '█' {
                for y in 0..CELL.1 {
                    for x in 0..CELL.0 {
                        solid[(row * CELL.1 + y) * width + column * CELL.0 + x] = true;
                    }
                }
            }
        }
    }
    let at = |x: isize, y: isize| {
        x >= 0
            && y >= 0
            && (x as usize) < width
            && (y as usize) < height
            && solid[y as usize * width + x as usize]
    };

    // The box drawing strokes form the extruded outline behind the faces.
    for (row, line) in grid.iter().enumerate() {
        for (column, &glyph) in line.iter().enumerate() {
            let Some([up, down, left, right]) = links(glyph) else {
                continue;
            };
            let (x0, y0) = (column * CELL.0, row * CELL.1);
            let (cx, cy) = (CELL.0 / 2 - 1, CELL.1 / 2 - 1);
            for y in 0..CELL.1 {
                for x in 0..CELL.0 {
                    let across =
                        (cy..cy + 2).contains(&y) && ((left && x <= cx + 1) || (right && x >= cx));
                    let along =
                        (cx..cx + 2).contains(&x) && ((up && y <= cy + 1) || (down && y >= cy));
                    if across || along {
                        let tone = if noise(x0 + x, y0 + y) > 0.6 {
                            1.0
                        } else {
                            0.7
                        };
                        pixels[(y0 + y) * width + x0 + x] = shade(palette::RUST, tone);
                    }
                }
            }
        }
    }

    // Crushed black drop shadow.
    for y in 0..height {
        for x in 0..width {
            if !at(x as isize, y as isize) && at(x as isize - 2, y as isize - 2) {
                pixels[y * width + x] = shade(palette::BLACK, 1.0);
            }
        }
    }

    for y in 0..height {
        for x in 0..width {
            let (ix, iy) = (x as isize, y as isize);
            if !at(ix, iy) {
                continue;
            }
            let fall = 1.12 - 0.34 * y as f32 / height as f32;
            let grain = noise(x, y);
            pixels[y * width + x] = if !at(ix, iy - 1) || !at(ix - 1, iy) {
                shade(palette::BONE, 1.0)
            } else if !at(ix, iy + 1) || !at(ix + 1, iy) {
                shade(palette::SLATE_DARK, 1.0)
            } else if grain > 0.9 {
                shade(palette::OCHRE, fall)
            } else {
                shade(palette::SLATE_LIGHT, fall * (0.86 + grain * 0.14))
            };
        }
    }
    ColorImage::new([width, height], pixels)
}

/// Draws the death screen skull bitmap.
fn skull() -> ColorImage {
    let pixels = SKULL
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.chars().enumerate().map(move |(x, c)| {
                if c == '#' {
                    shade(palette::BONE, 1.05 - y as f32 * 0.03 - noise(x, y) * 0.1)
                } else {
                    Color32::TRANSPARENT
                }
            })
        })
        .collect();
    ColorImage::new([16, SKULL.len()], pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawings_are_rectangular() {
        assert!(SKULL.iter().all(|row| row.chars().count() == 16));
        assert!(wordmark().size[0] > 250);
    }
}
