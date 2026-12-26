//! The operator's portrait in the status bar, which reacts to the fight.

use bevy_egui::egui::{Color32, Painter, Pos2, Rect, Vec2};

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

/// Helmet, face and collar, one letter a pixel.
const HEAD: [&str; 16] = [
    "....hhhhhhhh....",
    "..hhHHHHHHHHhh..",
    ".hHHHHHHHHHHHHh.",
    ".hHhhhhhhhhhhHh.",
    ".hSSSSSSSSSSSSh.",
    ".sSbbbSSSSbbbSs.",
    ".sSEEESsSSEEESs.",
    ".sSSSSSssSSSSSs.",
    ".sSSSSssssSSSSs.",
    ".sSSSSSSSSSSSSs.",
    "..sSSMMMMMMSSs..",
    "..sSSSSSSSSSSs..",
    "...sSSSSSSSSs...",
    "....ssssssss....",
    "..CCCCssssCCCC..",
    ".CCCCCCCCCCCCCC.",
];

/// Pixels that bleed, by the wound level that opens them.
const BLOOD: [(u8, u8, u8); 22] = [
    (1, 11, 4),
    (1, 12, 5),
    (1, 4, 8),
    (2, 3, 7),
    (2, 3, 8),
    (2, 3, 9),
    (2, 12, 7),
    (2, 8, 9),
    (2, 7, 11),
    (2, 6, 4),
    (3, 5, 4),
    (3, 4, 9),
    (3, 4, 11),
    (3, 11, 9),
    (3, 11, 10),
    (3, 11, 11),
    (3, 8, 12),
    (3, 9, 4),
    (3, 8, 5),
    (3, 2, 6),
    (3, 13, 8),
    (3, 5, 12),
];

fn ink(letter: char) -> Option<Color32> {
    let [r, g, b] = match letter {
        'H' => palette::RUST,
        'h' => [74, 40, 24],
        'S' => [176, 126, 90],
        's' => [126, 84, 60],
        'b' => [70, 44, 28],
        'E' => [214, 204, 180],
        'M' => [70, 28, 22],
        'C' => [62, 66, 70],
        _ => return None,
    };
    Some(Color32::from_rgb(r, g, b))
}

/// Draws the portrait filling a square.
pub fn draw(painter: &Painter, rect: Rect, mood: Mood) {
    painter.rect_filled(rect, 0.0, widgets::color(palette::BLACK));
    let pixel = rect.width() / 16.0;
    let dot = |x: usize, y: usize, tint: Color32| {
        let min = Pos2::new(
            rect.left() + x as f32 * pixel,
            rect.top() + y as f32 * pixel,
        );
        painter.rect_filled(
            Rect::from_min_size(min, Vec2::splat(pixel + 0.5)),
            0.0,
            tint,
        );
    };
    for (y, row) in HEAD.iter().enumerate() {
        for (x, letter) in row.chars().enumerate() {
            if let Some(tint) = ink(letter) {
                dot(x, y, tint);
            }
        }
    }
    // Eyes: squeezed shut when hit, lit from within during overdrive.
    for left in [3, 10] {
        if mood.hurt {
            for x in left..left + 3 {
                dot(x, 6, Color32::from_rgb(70, 44, 28));
            }
        } else if mood.overdrive {
            for x in left..left + 3 {
                dot(x, 6, widgets::color(palette::SULFUR));
            }
        } else {
            let pupil = (left as i8 + 1 + mood.gaze) as usize;
            dot(pupil, 6, Color32::from_rgb(20, 14, 10));
        }
    }
    let teeth = Color32::from_rgb(226, 218, 192);
    let throat = Color32::from_rgb(58, 16, 12);
    if mood.hurt {
        for x in 6..10 {
            dot(x, 10, throat);
            dot(x, 11, throat);
        }
    } else if mood.grinning || mood.overdrive {
        for x in 5..11 {
            dot(x, 10, teeth);
        }
        for x in 6..10 {
            dot(x, 11, throat);
        }
    } else if mood.wounds == 3 {
        for x in [6, 8] {
            dot(x, 10, teeth);
        }
    }
    for (level, x, y) in BLOOD {
        if level <= mood.wounds {
            dot(x as usize, y as usize, widgets::color(palette::BLOOD));
        }
    }
}
