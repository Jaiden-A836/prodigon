//! Overlays of the intro: fade, visor slit, HUD flicker and the title slam.

use bevy::prelude::*;
use bevy_egui::{
    EguiContexts, EguiPrimaryContextPass,
    egui::{Align2, Color32, Order, Pos2, Rect, Vec2},
};

use super::{UiSet, hud, logo, widgets};
use crate::{
    flow::Screen,
    intro::{AWAKENING, END, IntroClock, SKIP_HOLD, TITLE},
    palette,
};

/// Draws the intro's screen overlays.
pub struct IntroUiPlugin;

impl Plugin for IntroUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            EguiPrimaryContextPass,
            overlay
                .in_set(UiSet::Screens)
                .run_if(in_state(Screen::Intro)),
        );
    }
}

/// Fades, visor bars, title and skip hint for the intro.
fn overlay(
    mut contexts: EguiContexts,
    clock: Res<IntroClock>,
    mut art: Local<Option<logo::Art>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let (wordmark, _) = logo::art(ctx, &mut art);
    let t = clock.t;
    widgets::screen(ctx, "intro", Order::Middle, |ui, full| {
        let painter = ui.painter();
        if t < 2.5 {
            let dark = 1.0 - t / 2.5;
            painter.rect_filled(full, 0.0, Color32::from_black_alpha((dark * 255.0) as u8));
        }
        if clock.awake() {
            // Two bars part like a visor booting up.
            let open = ((t - AWAKENING) / 1.4).clamp(0.0, 1.0);
            let lid = full.height() * 0.5 * (1.0 - open * open * 0.86);
            for (top, height) in [(full.top(), lid), (full.bottom() - lid, lid)] {
                painter.rect_filled(
                    Rect::from_min_size(
                        Pos2::new(full.left(), top),
                        Vec2::new(full.width(), height),
                    ),
                    0.0,
                    Color32::BLACK,
                );
            }
            // The indicator stutters before it holds.
            let online = t > 12.9 && (t > 13.7 || (t * 17.0).fract() < 0.5);
            if online {
                hud::boot(painter, full);
            }
        }
        if t >= TITLE {
            painter.rect_filled(full, 0.0, Color32::BLACK);
            let slam = ((t - TITLE) / 0.14).min(1.0);
            let fade = ((END - 0.2 - t) / 1.2).clamp(0.0, 1.0);
            let size = wordmark.size_vec2() * (3.0 + (1.0 - slam) * 2.4);
            let plate = Rect::from_center_size(full.center(), size + Vec2::splat(56.0));
            widgets::panel(painter, plate, fade);
            painter.image(
                wordmark.id(),
                Rect::from_center_size(full.center(), size),
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE.gamma_multiply(fade),
            );
            if fade < 1.0 {
                painter.rect_filled(
                    full,
                    0.0,
                    Color32::from_black_alpha(((1.0 - fade) * 255.0) as u8),
                );
            }
        }
        if clock.hold > 0.0 {
            let corner = full.max - Vec2::new(24.0, 24.0);
            widgets::text(
                painter,
                corner,
                Align2::RIGHT_BOTTOM,
                15.0,
                widgets::color(palette::BONE),
                "[HOLD TO SKIP]",
            );
            widgets::gauge(
                painter,
                Rect::from_min_size(corner + Vec2::new(-130.0, 4.0), Vec2::new(130.0, 5.0)),
                10,
                clock.hold / SKIP_HOLD,
                widgets::color(palette::SULFUR),
            );
        }
    });
    Ok(())
}
