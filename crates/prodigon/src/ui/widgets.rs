//! Frames, readouts and controls shared by every screen.

use bevy_egui::egui::{
    self, Align2, Color32, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
};
use font8x8::{BASIC_FONTS, UnicodeFonts};

use crate::{
    audio::Sfx,
    palette::{self, Rgb},
};

/// A palette colour for the interface.
pub fn color(c: Rgb) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// A palette colour with transparency.
pub fn faded(c: Rgb, alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (alpha.clamp(0.0, 1.0) * 255.0) as u8)
}

/// Bitmap text with a hard one-step shadow. Returns its bounds. A character
/// is as wide as in a monospace font of the same size.
pub fn text(
    painter: &Painter,
    pos: Pos2,
    align: Align2,
    size: f32,
    tint: Color32,
    content: impl ToString,
) -> Rect {
    let content = content.to_string();
    let cell = cell(size, painter.ctx().pixels_per_point());
    let extent = Vec2::new(content.chars().count() as f32 * 8.0 * cell.x, 8.0 * cell.y);
    let rect = align.anchor_size(pos, extent);
    let drop = (size / 12.0).max(1.0);
    glyphs(
        painter,
        rect.min + Vec2::splat(drop),
        cell,
        Color32::from_black_alpha(tint.a()),
        &content,
    );
    glyphs(painter, rect.min, cell, tint, &content);
    rect
}

/// The size of one bitmap pixel of text. Never under a screen pixel, or thin
/// strokes vanish.
fn cell(size: f32, scale: f32) -> Vec2 {
    Vec2::new(size * 0.6 / 8.0, size * 0.1).max(Vec2::splat(1.0 / scale))
}

/// How many letters of this size fit across a width.
pub fn columns(width: f32, size: f32) -> usize {
    (width / (size * 0.6)) as usize
}

/// Breaks text into rows of at most so many letters, between words.
pub fn wrap(text: &str, letters: usize) -> Vec<String> {
    let mut rows = vec![String::new()];
    for word in text.split_whitespace() {
        let row = rows.last_mut().expect("there is always a row");
        if !row.is_empty() && row.len() + 1 + word.len() > letters {
            rows.push(word.into());
        } else {
            if !row.is_empty() {
                row.push(' ');
            }
            row.push_str(word);
        }
    }
    rows
}

/// Cuts text short, marked with dots, if it has more than so many letters.
pub fn clip(text: &str, letters: usize) -> String {
    if text.chars().count() <= letters {
        return text.into();
    }
    let kept: String = text.chars().take(letters.saturating_sub(2)).collect();
    format!("{kept}..")
}

/// Draws a line of 8x8 bitmap characters whose pixels measure `cell`.
fn glyphs(painter: &Painter, origin: Pos2, cell: Vec2, tint: Color32, content: &str) {
    let scale = painter.ctx().pixels_per_point();
    let snap = |v: f32| (v * scale).round() / scale;
    for (i, c) in content.chars().enumerate() {
        let rows = BASIC_FONTS
            .get(c)
            .or_else(|| BASIC_FONTS.get('?'))
            .unwrap_or_default();
        let left = origin.x + i as f32 * 8.0 * cell.x;
        for (y, row) in rows.into_iter().enumerate() {
            // Neighbouring pixels are drawn as one bar.
            let mut x = 0;
            while x < 8 {
                if row & (1 << x) == 0 {
                    x += 1;
                    continue;
                }
                let start = x;
                while x < 8 && row & (1 << x) != 0 {
                    x += 1;
                }
                let min = Pos2::new(
                    snap(left + start as f32 * cell.x),
                    snap(origin.y + y as f32 * cell.y),
                );
                let max = Pos2::new(
                    snap(left + x as f32 * cell.x),
                    snap(origin.y + (y + 1) as f32 * cell.y),
                );
                painter.rect_filled(Rect::from_min_max(min, max), 0.0, tint);
            }
        }
    }
}

/// Light catches the top and left edges, the others fall into shadow.
pub fn bevel(painter: &Painter, rect: Rect, light: Color32, dark: Color32, width: f32) {
    let stroke = |c| Stroke::new(width, c);
    painter.line_segment([rect.left_top(), rect.right_top()], stroke(light));
    painter.line_segment([rect.left_top(), rect.left_bottom()], stroke(light));
    painter.line_segment([rect.left_bottom(), rect.right_bottom()], stroke(dark));
    painter.line_segment([rect.right_top(), rect.right_bottom()], stroke(dark));
}

/// Draws one bolt head on a panel.
fn rivet(painter: &Painter, at: Pos2) {
    let body = Rect::from_center_size(at, Vec2::splat(6.0));
    painter.rect_filled(body, 0.0, color(palette::BRONZE));
    bevel(
        painter,
        body,
        color(palette::GOLD),
        color(palette::BLACK),
        1.0,
    );
}

/// Pits and flecks that make a flat fill read as cut stone. The same place
/// always gets the same marks, so that it does not crawl.
fn grain(painter: &Painter, rect: Rect, alpha: f32) {
    const CELL: f32 = 8.0;
    let columns = (rect.width() / CELL) as u32;
    let rows = (rect.height() / CELL) as u32;
    for y in 0..rows {
        for x in 0..columns {
            let n = (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663)) % 97;
            let tone = match n {
                0..10 => palette::STONE_DARK,
                10..15 => palette::STONE_LIGHT,
                _ => continue,
            };
            let at = rect.min + Vec2::new(x as f32, y as f32) * CELL;
            let size = Vec2::new(if n % 2 == 0 { 6.0 } else { 3.0 }, 3.0);
            painter.rect_filled(
                Rect::from_min_size(at, size),
                0.0,
                faded(tone, alpha * 0.55),
            );
        }
    }
}

/// The riveted stone slab every panel is cut from.
pub fn panel(painter: &Painter, rect: Rect, alpha: f32) {
    painter.rect_filled(rect, 0.0, faded(palette::STONE, alpha));
    grain(painter, rect.shrink(6.0), alpha);
    painter.rect_stroke(
        rect,
        0.0,
        Stroke::new(3.0, color(palette::BLACK)),
        StrokeKind::Outside,
    );
    // A raised rim round a sunken face.
    bevel(
        painter,
        rect.shrink(2.0),
        color(palette::BRONZE),
        color(palette::STONE_DARK),
        3.0,
    );
    bevel(
        painter,
        rect.shrink(6.0),
        color(palette::STONE_DARK),
        color(palette::STONE_LIGHT),
        2.0,
    );
    let inner = rect.shrink(11.0);
    for corner in [
        inner.left_top(),
        inner.right_top(),
        inner.left_bottom(),
        inner.right_bottom(),
    ] {
        rivet(painter, corner);
    }
}

/// Draws a divider line across a panel.
pub fn rule(painter: &Painter, left: Pos2, width: f32) {
    let right = left + Vec2::new(width, 0.0);
    painter.line_segment([left, right], Stroke::new(2.0, color(palette::STONE_DARK)));
    painter.line_segment(
        [left + Vec2::Y * 2.0, right + Vec2::Y * 2.0],
        Stroke::new(1.0, color(palette::BRONZE)),
    );
}

/// True once when the pointer first enters a widget.
fn entered(ui: &Ui, id: egui::Id, hovered: bool) -> bool {
    ui.ctx().data_mut(|data| {
        let was: bool = data.get_temp(id).unwrap_or(false);
        data.insert_temp(id, hovered);
        hovered && !was
    })
}

/// A clickable plate. Hover lights the border and shifts the `>` indicator.
/// `selected` marks the choice the keyboard would activate.
pub fn button(
    ui: &mut Ui,
    rect: Rect,
    label: &str,
    size: f32,
    selected: bool,
    sounds: &mut Vec<Sfx>,
) -> bool {
    let id = ui.id().with((label, rect.min.x as i32, rect.min.y as i32));
    let response = ui.interact(rect, id, Sense::click());
    let hovered = response.hovered();
    if entered(ui, id, hovered) {
        sounds.push(Sfx::Hover);
    }
    if response.clicked() {
        sounds.push(Sfx::Click);
    }
    let lit = hovered || selected;
    let painter = ui.painter();
    let fill = if response.is_pointer_button_down_on() {
        palette::STONE_DARK
    } else if hovered {
        palette::STONE_LIGHT
    } else {
        palette::STONE
    };
    painter.rect_filled(rect, 0.0, faded(fill, 0.95));
    painter.rect_stroke(
        rect,
        0.0,
        Stroke::new(2.0, color(palette::BLACK)),
        StrokeKind::Outside,
    );
    let pressed = response.is_pointer_button_down_on();
    let (high, low) = if lit {
        (palette::GOLD, palette::BRONZE)
    } else {
        (palette::STONE_LIGHT, palette::STONE_DARK)
    };
    let (high, low) = if pressed { (low, high) } else { (high, low) };
    bevel(painter, rect.shrink(1.0), color(high), color(low), 2.0);
    let ink = color(if hovered {
        palette::BONE
    } else if lit {
        palette::GOLD
    } else {
        palette::BRONZE
    });
    if lit {
        let shift = if hovered { 16.0 } else { 9.0 };
        text(
            painter,
            Pos2::new(rect.left() + shift, rect.center().y),
            Align2::LEFT_CENTER,
            size,
            ink,
            ">",
        );
    }
    text(
        painter,
        rect.center(),
        Align2::CENTER_CENTER,
        size,
        ink,
        label,
    );
    response.clicked()
}

/// A segmented gauge. `fill` is 0 to 1.
pub fn gauge(painter: &Painter, rect: Rect, segments: u32, fill: f32, tint: Color32) {
    painter.rect_filled(rect, 0.0, color(palette::BLACK));
    let step = rect.width() / segments as f32;
    for i in 0..segments {
        let amount = (fill * segments as f32 - i as f32).clamp(0.0, 1.0);
        let cell = Rect::from_min_size(
            rect.min + Vec2::new(i as f32 * step + 1.0, 1.0),
            Vec2::new((step - 2.0) * amount, rect.height() - 2.0),
        );
        if amount > 0.0 {
            painter.rect_filled(cell, 0.0, tint);
            painter.line_segment(
                [cell.left_top(), cell.right_top()],
                Stroke::new(1.0, Color32::from_white_alpha(50)),
            );
        }
    }
    painter.rect_stroke(
        rect,
        0.0,
        Stroke::new(1.0, color(palette::BRONZE)),
        StrokeKind::Outside,
    );
}

/// Drag or click to set a value; drawn as `[=====|----]`.
pub fn slider(ui: &mut Ui, rect: Rect, value: &mut f32, min: f32, max: f32) {
    let id = ui.id().with(("slider", rect.min.y as i32));
    let response = ui.interact(rect.expand(4.0), id, Sense::click_and_drag());
    if let Some(pointer) = response.interact_pointer_pos() {
        let at = ((pointer.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        *value = min + at * (max - min);
    }
    let fraction = ((*value - min) / (max - min)).clamp(0.0, 1.0);
    let hot = response.hovered() || response.dragged();
    let painter = ui.painter();
    let tint = color(if hot { palette::GOLD } else { palette::BRONZE });
    gauge(painter, rect, 20, fraction, tint);
    let knob = Rect::from_center_size(
        Pos2::new(rect.left() + fraction * rect.width(), rect.center().y),
        Vec2::new(5.0, rect.height() + 8.0),
    );
    painter.rect_filled(knob, 0.0, color(palette::BONE));
}

/// Fills the window with an area that widgets can be placed in freely.
pub fn screen(
    ctx: &egui::Context,
    name: &str,
    order: egui::Order,
    add: impl FnOnce(&mut Ui, Rect),
) {
    let rect = ctx.content_rect();
    egui::Area::new(egui::Id::new(name))
        .order(order)
        .fixed_pos(rect.min)
        .fade_in(false)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            ui.set_clip_rect(rect);
            add(ui, rect);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_text_keeps_every_column() {
        assert_eq!(cell(8.0, 1.0), Vec2::splat(1.0));
        assert_eq!(cell(40.0, 1.0), Vec2::new(3.0, 4.0));
    }

    #[test]
    fn long_names_are_cut_to_fit() {
        assert_eq!(clip("SLAG MORTAR", 11), "SLAG MORTAR");
        assert_eq!(clip("SLAG MORTAR", 8), "SLAG M..");
    }
}
