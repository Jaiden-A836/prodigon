//! Overlays of the intro film.

use bevy::prelude::*;
use bevy_egui::{
    EguiContexts, EguiPrimaryContextPass,
    egui::{Align2, Color32, Order, Pos2, Rect, Vec2},
};

use super::{UiSet, logo, widgets};
use crate::{
    flow::Screen,
    intro::{IntroClock, SKIP_HOLD, cinema},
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

/// Letterbox bars, fades between shots, captions, the title and the skip hint.
fn overlay(
    mut contexts: EguiContexts,
    clock: Res<IntroClock>,
    mut art: Local<Option<logo::Art>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let (wordmark, _) = logo::art(ctx, &mut art);
    let t = clock.t;
    let (_, scene) = cinema::at(t);
    widgets::screen(ctx, "intro", Order::Middle, |ui, full| {
        let painter = ui.painter();
        // Each shot comes up from black and goes back into it.
        let dark = 1.0
            - ((t - scene.from) / 0.7)
                .min((scene.to - t) / 0.5)
                .clamp(0.0, 1.0);
        painter.rect_filled(full, 0.0, Color32::BLACK.gamma_multiply(dark));
        let bar = full.height() * 0.12;
        for top in [full.top(), full.bottom() - bar] {
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(full.left(), top), Vec2::new(full.width(), bar)),
                0.0,
                Color32::BLACK,
            );
        }
        // The words type themselves out.
        let typed = ((t - scene.from - 0.6).max(0.0) * 34.0) as usize;
        let said: String = scene.caption.chars().take(typed).collect();
        widgets::text(
            painter,
            Pos2::new(full.center().x, full.bottom() - bar / 2.0),
            Align2::CENTER_CENTER,
            20.0,
            widgets::color(palette::BONE),
            said,
        );
        // The name of the thing, over the last shot.
        let title = ((t - (cinema::LENGTH - 5.0)) / 1.2).clamp(0.0, 1.0);
        if title > 0.0 {
            let size = wordmark.size_vec2() * 2.4;
            painter.image(
                wordmark.id(),
                Rect::from_center_size(full.center() - Vec2::Y * full.height() * 0.16, size),
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE.gamma_multiply(title),
            );
        }
        let corner = Pos2::new(full.right() - 24.0, full.top() + bar / 2.0);
        widgets::text(
            painter,
            corner,
            Align2::RIGHT_CENTER,
            13.0,
            widgets::color(palette::BONE).gamma_multiply(0.6),
            "[HOLD SPACE TO SKIP]",
        );
        if clock.hold > 0.0 {
            widgets::gauge(
                painter,
                Rect::from_min_size(corner + Vec2::new(-130.0, 12.0), Vec2::new(130.0, 5.0)),
                10,
                clock.hold / SKIP_HOLD,
                widgets::color(palette::SULFUR),
            );
        }
    });
    Ok(())
}
