//! The Vanguard's portrait in the status bar, which reacts to the fight.

use bevy_egui::egui::{Color32, Painter, Rect, Vec2};

use super::widgets;
use crate::palette;

/// What the portrait is showing.
#[derive(Clone, Copy, Default)]
pub struct Mood {
    /// Zero is unhurt, three is nearly dead.
    pub wounds: u8,
    pub hurt: bool,
    pub grinning: bool,
    pub overdrive: bool,
    /// Where the eyes rest: -1, 0 or 1.
    pub gaze: i8,
}

/// The Vanguard's sealed helmet and shoulders, one letter a pixel, in the
/// steel, rust, leather and olive of the arms and weapons.
const HEAD: [&str; 24] = [
    "..........kkkk..........",
    ".......kkkRRRRkkk.......",
    ".....kkTTTRrrRTTTkk.....",
    "....kTTTTTRrrRTTTTTk....",
    "...kTTtttttrrtttttTTk...",
    "...kTtttttttttttttttk...",
    "..kRRRRRRRRRRRRRRRRRRk..",
    "..kryyYYyyYYyyYYyyYYrk..",
    "..kkkkkkkkkkkkkkkkkkkk..",
    ".kTkVVVVVVVVVVVVVVVVkTk.",
    ".kTkVVVVVVVVVVVVVVVVkTk.",
    ".kRkVVVVVVVVVVVVVVVVkRk.",
    ".kRkvvvvvvvvvvvvvvvvkRk.",
    ".kTkkkkkkkkkkkkkkkkkkTk.",
    "..ktTTTTTTkkkkTTTTTTtk..",
    "..ktTTkkTTkttkTTkkTTtk..",
    "...ktTkkTTkttkTTkkTtk...",
    "....ktTTTTkkkkTTTTtk....",
    "..GGGkkttttttttttkkGGG..",
    ".GGgggGGkkkkkkkkGGgggGG.",
    "GGgOOOgGRRRRRRRRGgOOOgGG",
    "GgOOOOOgGrrrrrrGgOOOOOgG",
    "GgOOooOOgGGGGGGgOOooOOgG",
    "gOOooooOOggggggOOooooOOg",
];

/// Visor cracks, by the wound level that opens them.
const CRACKS: [(u8, u8, u8); 14] = [
    (1, 11, 9),
    (1, 12, 10),
    (1, 11, 11),
    (2, 12, 11),
    (2, 13, 12),
    (2, 5, 11),
    (2, 4, 12),
    (3, 11, 12),
    (3, 10, 9),
    (3, 18, 9),
    (3, 19, 10),
    (3, 13, 9),
    (3, 5, 12),
    (3, 19, 12),
];

/// Pixels that bleed, by the wound level that opens them.
const BLOOD: [(u8, u8, u8); 14] = [
    (1, 6, 3),
    (1, 6, 4),
    (2, 17, 14),
    (2, 17, 15),
    (2, 17, 16),
    (2, 6, 5),
    (3, 7, 16),
    (3, 7, 17),
    (3, 7, 18),
    (3, 12, 17),
    (3, 16, 4),
    (3, 16, 5),
    (3, 4, 20),
    (3, 19, 21),
];

fn ink(letter: char) -> Option<Color32> {
    let [r, g, b] = match letter {
        'k' => palette::BLACK,
        'T' => [104, 108, 106],
        't' => [66, 68, 68],
        'R' => [128, 66, 34],
        'r' => [78, 42, 26],
        'Y' => [190, 148, 30],
        'y' => [34, 28, 22],
        'V' => [26, 34, 34],
        'v' => [44, 58, 56],
        'G' => [74, 70, 46],
        'g' => [48, 46, 30],
        'O' => [82, 56, 40],
        'o' => [52, 36, 26],
        _ => return None,
    };
    Some(Color32::from_rgb(r, g, b))
}

/// Draws the portrait filling a square.
pub fn draw(painter: &Painter, rect: Rect, mood: Mood) {
    painter.rect_filled(rect, 0.0, widgets::color(palette::BLACK));
    let pixel = rect.width() / 24.0;
    let dot = |x: u8, y: u8, tint: Color32| {
        let min = rect.min + Vec2::new(f32::from(x), f32::from(y)) * pixel;
        painter.rect_filled(
            Rect::from_min_size(min, Vec2::splat(pixel + 0.5)),
            0.0,
            tint,
        );
    };
    for (y, row) in (0u8..).zip(HEAD) {
        for (x, letter) in (0u8..).zip(row.chars()) {
            if let Some(tint) = ink(letter) {
                dot(x, y, tint);
            }
        }
    }
    // Cracks lie under the lamps, which keep their shape when badly hurt.
    for (level, x, y) in CRACKS {
        if level <= mood.wounds {
            dot(x, y, widgets::color(palette::SLATE));
        }
    }
    // The lamps behind the visor stand for the eyes: narrowed when hit, wide on
    // a kill and sulfur during overdrive.
    let lamp = widgets::color(if mood.overdrive {
        palette::SULFUR
    } else if mood.hurt {
        palette::BLOOD
    } else {
        [222, 150, 60]
    });
    let rows: &[u8] = if mood.hurt {
        &[11]
    } else if mood.grinning || mood.overdrive {
        &[9, 10, 11]
    } else {
        &[10, 11]
    };
    for left in [6u8, 14] {
        let left = left.saturating_add_signed(mood.gaze);
        for &y in rows {
            for x in left..left + 4 {
                dot(x, y, lamp);
            }
        }
    }
    // A glint across the glass.
    for (x, y) in [(5, 9), (6, 9), (5, 10)] {
        dot(x, y, Color32::from_rgb(120, 150, 146));
    }
    for (level, x, y) in BLOOD {
        if level <= mood.wounds {
            dot(x, y, widgets::color(palette::BLOOD));
        }
    }
}
