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
    let cell = Vec2::new(size * 0.6 / 8.0, size * 0.1);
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
    painter.rect_filled(body, 0.0, color(palette::SLATE));
    bevel(
        painter,
        body,
        color(palette::SLATE_LIGHT),
        color(palette::BLACK),
        1.0,
    );
}

/// The bolted iron plate every panel is made of.
pub fn panel(painter: &Painter, rect: Rect, alpha: f32) {
    painter.rect_filled(rect, 0.0, faded(palette::IRON, alpha));
    painter.rect_stroke(
        rect,
        0.0,
        Stroke::new(3.0, color(palette::BLACK)),
        StrokeKind::Outside,
    );
    bevel(
        painter,
        rect.shrink(1.0),
        color(palette::SLATE),
        color(palette::SLATE_DARK),
        2.0,
    );
    let inner = rect.shrink(9.0);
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
    painter.line_segment([left, right], Stroke::new(2.0, color(palette::BLACK)));
    painter.line_segment(
        [left + Vec2::Y * 2.0, right + Vec2::Y * 2.0],
        Stroke::new(1.0, color(palette::SLATE_DARK)),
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
        palette::BLACK
    } else if hovered {
        palette::SLATE_DARK
    } else {
        palette::IRON
    };
    painter.rect_filled(rect, 0.0, faded(fill, 0.92));
    if lit {
        let edge = color(if hovered {
            palette::SULFUR
        } else {
            palette::SLATE_LIGHT
        });
        painter.rect_stroke(rect, 0.0, Stroke::new(2.0, edge), StrokeKind::Inside);
    } else {
        bevel(
            painter,
            rect,
            color(palette::SLATE_DARK),
            color(palette::BLACK),
            2.0,
        );
    }
    let ink = color(if hovered {
        palette::BONE
    } else {
        palette::SLATE_LIGHT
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
        Stroke::new(1.0, color(palette::SLATE_DARK)),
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
    let tint = color(if hot { palette::SULFUR } else { palette::SLATE });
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
