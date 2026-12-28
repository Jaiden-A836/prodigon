//! The Vanguard's portrait in the status bar: the player's own head and
//! shoulders, in the skin, leather and riveted plate of the arms in view. It
//! breathes, blinks, glares about and answers the fight.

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
    /// A weapon is going off.
    pub firing: bool,
    /// Seconds, which paces the breathing and the idle habits.
    pub time: f32,
}

/// Side of the portrait in pixels.
const SIDE: i32 = 32;

/// The left half of the trunk and neck from row `TRUNK_TOP` down, mirrored for
/// the right: a neck as wide as the jaw, heaped traps and plate pauldrons over
/// bare arms.
const TRUNK: [&str; 13] = [
    "................",
    "........kdssSSSS",
    ".......ksSSSSSdS",
    ".....kksSsSSSSdS",
    "..kkksSSSssSSSdS",
    "kkPPPPksSSSSSSdS",
    "PPPPPPPPksSSSSdS",
    "PPiPPPPPPkOOsSSd",
    "PPPPPPPPPkOOOOsd",
    "pPPPPPPipkOOOOOO",
    "ppppppppkkoOOOOO",
    "sLLSSSSppkkOOOOO",
    "sSLSSSSskkooOOOO",
];
const TRUNK_TOP: i32 = SIDE - 13;

/// The left half of the head: an open iron helm with its brim low, a heavy
/// brow and a square jaw.
const HEAD: [&str; 23] = [
    "................",
    "...........kkkkk",
    ".........kkHHHRR",
    "........kHHHHHRr",
    ".......kHHHHHHRr",
    ".......kHhhhhhRr",
    "......kHhhhhhhRr",
    "......kRRRRRRRRR",
    "......kriiririri",
    "......khBBBBSSsS",
    "......khkBBBBBBs",
    "......khSdddddsS",
    "......khSsdddsSS",
    "......khSSSSSSsS",
    "......khLSSSSsLS",
    "......khSSSSsssd",
    "......kHsSSSSSSS",
    ".......kSSSSSSSS",
    ".......kdSSSSSSS",
    ".......kdddSSSSS",
    "........kdddddSS",
    ".........kkddddd",
    "...........kkkkk",
];

/// Old scars, over the brow and down one cheek.
const SCARS: [(i32, i32); 6] = [(19, 9), (20, 10), (20, 13), (21, 14), (21, 15), (22, 16)];

/// Blood and bruising, by the wound level that opens them.
const BLOOD: [(u8, i32, i32); 18] = [
    (1, 11, 8),
    (1, 11, 9),
    (1, 18, 18),
    (2, 11, 10),
    (2, 10, 11),
    (2, 17, 16),
    (2, 17, 19),
    (2, 17, 20),
    (2, 6, 26),
    (3, 10, 12),
    (3, 10, 13),
    (3, 10, 14),
    (3, 21, 9),
    (3, 22, 10),
    (3, 22, 11),
    (3, 14, 20),
    (3, 14, 21),
    (3, 24, 27),
];

fn ink(letter: char) -> Option<Color32> {
    let [r, g, b] = match letter {
        'k' => palette::BLACK,
        // Skin, the same as the hands, from lit to deep shadow.
        'L' => [214, 162, 126],
        'S' => [188, 138, 104],
        's' => [146, 102, 76],
        'd' => [106, 72, 54],
        'B' => [52, 34, 22],
        // Helm steel, plate and leather.
        'H' => [112, 116, 114],
        'h' => [72, 74, 74],
        'P' => [96, 92, 76],
        'p' => [62, 60, 48],
        'i' => [176, 170, 150],
        'O' => [92, 62, 40],
        'o' => [58, 38, 26],
        'R' => [128, 66, 34],
        'r' => [78, 42, 26],
        _ => return None,
    };
    Some(Color32::from_rgb(r, g, b))
}

/// Draws the portrait filling a square.
pub fn draw(painter: &Painter, rect: Rect, mood: Mood) {
    painter.rect_filled(rect, 0.0, widgets::color(palette::BLACK));
    let pixel = rect.width() / SIDE as f32;
    let dot = |x: i32, y: i32, tint: Color32| {
        if !(0..SIDE).contains(&x) || !(0..SIDE).contains(&y) {
            return;
        }
        let min = rect.min + Vec2::new(x as f32, y as f32) * pixel;
        painter.rect_filled(
            Rect::from_min_size(min, Vec2::splat(pixel + 0.5)),
            0.0,
            tint,
        );
    };
    let letter = |x: i32, y: i32, c: char| {
        if let Some(tint) = ink(c) {
            dot(x, y, tint);
        }
    };
    let mirrored = |art: &[&str], dx: i32, dy: i32| {
        for (y, row) in (0..).zip(art) {
            for (x, c) in (0..).zip(row.chars()) {
                letter(x + dx, y + dy, c);
                letter(SIDE - 1 - x + dx, y + dy, c);
            }
        }
    };

    // Slow, deep breaths; quick and ragged when badly hurt.
    let pace = if mood.wounds >= 2 { 4.5 } else { 1.8 };
    let breath = i32::from((mood.time * pace).sin() > 0.3);
    // A blow snaps the head aside; a shot drives it down behind the weapon.
    let jolt = if mood.hurt {
        if (mood.time * 14.0) as i32 % 2 == 0 {
            2
        } else {
            1
        }
    } else {
        0
    };
    let duck = i32::from(mood.firing);
    let (dx, dy) = (-jolt, breath.max(duck));
    mirrored(&TRUNK, 0, TRUNK_TOP + breath);
    mirrored(&HEAD, dx, dy);
    let face = |x: i32, y: i32, c: char| letter(x + dx, y + dy, c);
    for (x, y) in SCARS {
        face(x, y, 'L');
    }

    // The eyes: hard slits that sweep the room, shut against a blow, blazing
    // over a kill.
    let gaze = [0, 0, -1, 0, 1, 0][(mood.time / 0.9) as usize % 6];
    let blink = mood.time % 3.7 < 0.12;
    let white = Color32::from_rgb(222, 212, 196);
    let iris = if mood.wounds >= 3 {
        Color32::from_rgb(170, 40, 28)
    } else {
        Color32::from_rgb(40, 26, 20)
    };
    for left in [10, 18] {
        if mood.hurt || blink {
            for x in left..left + 4 {
                face(x, 11, 'k');
            }
            continue;
        }
        for x in left..left + 4 {
            dot(x + dx, 11 + dy, white);
            if mood.grinning {
                dot(x + dx, 12 + dy, white);
            }
        }
        for x in [left + 1 + gaze, left + 2 + gaze] {
            dot(x + dx, 11 + dy, iris);
        }
    }

    // Every few seconds the lip curls.
    let sneer = !mood.hurt && !mood.firing && mood.time % 7.0 > 6.1;
    let teeth = Color32::from_rgb(206, 196, 170);
    if mood.hurt || mood.grinning || mood.firing {
        // Bared: clenched against pain and recoil, open in a snarl.
        let open = mood.grinning;
        for x in 11..21 {
            face(x, 16, 'k');
            let gap = x % 3 == 0;
            if !gap {
                dot(x + dx, 17 + dy, teeth);
            } else {
                face(x, 17, 'd');
            }
            if open {
                face(x, 18, 'k');
                if !gap {
                    dot(x + dx, 19 + dy, teeth);
                }
            } else {
                face(x, 18, 'k');
            }
        }
    } else {
        // A set mouth with the corners drawn down.
        for x in 12..20 {
            face(x, 17, 'k');
        }
        face(11, 18, 'k');
        face(20, if sneer { 16 } else { 18 }, 'k');
        if sneer {
            dot(18 + dx, 18 + dy, teeth);
            dot(19 + dx, 17 + dy, teeth);
        }
    }

    for (level, x, y) in BLOOD {
        if level <= mood.wounds {
            let at = if y < 23 {
                (x + dx, y + dy)
            } else {
                (x, y + breath)
            };
            dot(at.0, at.1, widgets::color(palette::BLOOD));
        }
    }
    // The helm splits when the end is near.
    if mood.wounds >= 3 {
        for (x, y) in [(18, 2), (17, 3), (18, 4), (19, 5), (19, 6)] {
            face(x, y, 'k');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn art_is_whole_and_known() {
        for row in TRUNK.iter().chain(&HEAD) {
            assert_eq!(row.len(), SIDE as usize / 2, "{row}");
            assert!(row.chars().all(|c| c == '.' || ink(c).is_some()), "{row}");
        }
    }
}
