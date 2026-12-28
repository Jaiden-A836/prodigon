//! Main menu, pause overlay and death screen.

use bevy::prelude::*;
use bevy_egui::{
    EguiContexts, EguiPrimaryContextPass,
    egui::{self, Align2, Color32, Order, Pos2, Rect, Vec2},
};
use prodigon_sim::{Stats, base::Base, director::Director, player::Player};

use super::{UiSet, UiSounds, logo, showing, widgets};
use crate::{
    flow::{DEATH_FREEZE, Intent, Screen, ScreenTime, SettingsOrigin},
    palette,
};

/// Draws the main, pause and game over menus.
pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            EguiPrimaryContextPass,
            (main_menu, paused, game_over).in_set(UiSet::Screens),
        );
    }
}

/// Behind Settings a menu stays visible but must not react.
fn order_of(screen: Screen, own: Screen) -> (Order, bool) {
    if screen == own {
        (Order::Middle, true)
    } else {
        (Order::Background, false)
    }
}

/// The title screen with play, settings and quit.
fn main_menu(
    mut contexts: EguiContexts,
    state: Res<State<Screen>>,
    origin: Res<SettingsOrigin>,
    mut art: Local<Option<logo::Art>>,
    mut sounds: ResMut<UiSounds>,
    mut intents: MessageWriter<Intent>,
) -> Result {
    let screen = *state.get();
    if !showing(screen, &origin, Screen::MainMenu) {
        return Ok(());
    }
    let ctx = contexts.ctx_mut()?;
    let (wordmark, _) = logo::art(ctx, &mut art);
    let (order, active) = order_of(screen, Screen::MainMenu);
    widgets::screen(ctx, "main_menu", order, |ui, full| {
        if !active {
            ui.disable();
        }
        let painter = ui.painter();
        // Darken the left side so the menu stays legible over the pan.
        for i in 0..12 {
            let band =
                Rect::from_min_size(full.min, Vec2::new(720.0 - i as f32 * 40.0, full.height()));
            painter.rect_filled(band, 0.0, Color32::from_black_alpha(16));
        }
        let left = full.left() + 72.0;
        let size = wordmark.size_vec2() * 1.9;
        let plate = Rect::from_min_size(
            Pos2::new(left - 16.0, full.top() + 90.0),
            size + Vec2::splat(32.0),
        );
        widgets::panel(painter, plate, 0.82);
        painter.image(
            wordmark.id(),
            Rect::from_min_size(plate.min + Vec2::splat(16.0), size),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        widgets::text(
            painter,
            Pos2::new(full.right() - 24.0, full.bottom() - 20.0),
            Align2::RIGHT_BOTTOM,
            14.0,
            widgets::color(palette::SLATE),
            concat!("[v", env!("CARGO_PKG_VERSION"), "]"),
        );
        let entries = [
            ("PLAY", Intent::Play),
            ("SAVES", Intent::OpenSaves),
            ("NEW WAR", Intent::NewWar),
            ("SETTINGS", Intent::OpenSettings),
            ("QUIT", Intent::Quit),
        ];
        for (i, (label, intent)) in entries.into_iter().enumerate() {
            let rect = Rect::from_min_size(
                Pos2::new(left, plate.bottom() + 56.0 + i as f32 * 58.0),
                Vec2::new(320.0, 50.0),
            );
            if widgets::button(ui, rect, label, 21.0, i == 0, &mut sounds.0) {
                intents.write(intent);
            }
        }
    });
    Ok(())
}

/// The pause panel over the frozen fight.
fn paused(
    mut contexts: EguiContexts,
    state: Res<State<Screen>>,
    origin: Res<SettingsOrigin>,
    base: Option<Res<Base>>,
    mut sounds: ResMut<UiSounds>,
    mut intents: MessageWriter<Intent>,
) -> Result {
    // The Settings panel replaces the pause panel over the same frozen frame.
    let screen = *state.get();
    if !showing(screen, &origin, Screen::Paused) {
        return Ok(());
    }
    let ctx = contexts.ctx_mut()?;
    let (order, _) = order_of(screen, Screen::Paused);
    widgets::screen(ctx, "paused", order, |ui, full| {
        ui.painter()
            .rect_filled(full, 0.0, Color32::from_black_alpha(110));
        if screen != Screen::Paused {
            return;
        }
        let panel = Rect::from_center_size(full.center(), Vec2::new(380.0, 350.0));
        widgets::panel(ui.painter(), panel, 0.95);
        widgets::text(
            ui.painter(),
            Pos2::new(panel.center().x, panel.top() + 40.0),
            Align2::CENTER_CENTER,
            30.0,
            widgets::color(palette::BONE),
            "PAUSED",
        );
        widgets::rule(
            ui.painter(),
            Pos2::new(panel.left() + 24.0, panel.top() + 70.0),
            panel.width() - 48.0,
        );
        // Slots are only written from home, between missions.
        let third = if base.is_some() {
            ("SAVES", Intent::OpenSaves)
        } else {
            ("ABANDON", Intent::Restart)
        };
        let entries = [
            ("RESUME", Intent::Resume),
            third,
            ("SETTINGS", Intent::OpenSettings),
            ("MAIN MENU", Intent::MainMenu),
        ];
        for (i, (label, intent)) in entries.into_iter().enumerate() {
            let rect = Rect::from_center_size(
                Pos2::new(panel.center().x, panel.top() + 110.0 + i as f32 * 58.0),
                Vec2::new(300.0, 48.0),
            );
            if widgets::button(ui, rect, label, 20.0, false, &mut sounds.0) {
                intents.write(intent);
            }
        }
    });
    Ok(())
}

/// The death screen with run results and retry.
fn game_over(
    mut contexts: EguiContexts,
    state: Res<State<Screen>>,
    time: Res<ScreenTime>,
    player: Res<Player>,
    director: Res<Director>,
    mission: Option<Res<prodigon_sim::mission::Mission>>,
    stats: Res<Stats>,
    campaign: Res<crate::campaign::Campaign>,
    mut art: Local<Option<logo::Art>>,
    mut sounds: ResMut<UiSounds>,
    mut intents: MessageWriter<Intent>,
) -> Result {
    if *state.get() != Screen::GameOver {
        return Ok(());
    }
    let ctx = contexts.ctx_mut()?;
    let (_, skull) = logo::art(ctx, &mut art);
    let frozen = time.0 < DEATH_FREEZE;
    widgets::screen(ctx, "game_over", egui::Order::Middle, |ui, full| {
        ui.painter().rect_filled(
            full,
            0.0,
            Color32::from_black_alpha(if frozen { 40 } else { 150 }),
        );
        if frozen {
            return;
        }
        let painter = ui.painter();
        let center = full.center().x;
        let skull_size = skull.size_vec2() * 9.0;
        painter.image(
            skull.id(),
            Rect::from_min_size(
                Pos2::new(center - skull_size.x / 2.0, full.top() + 110.0),
                skull_size,
            ),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        let top = full.top() + 110.0 + skull_size.y + 44.0;
        widgets::text(
            painter,
            Pos2::new(center, top),
            Align2::CENTER_CENTER,
            34.0,
            widgets::color(palette::BONE),
            format!("[ KILLS: {} ]", stats.kills),
        );
        let details = [
            match mission {
                Some(_) => campaign
                    .toll
                    .clone()
                    .unwrap_or_else(|| "WHAT YOU CARRIED IS LOST".into()),
                None => format!("SECTOR REACHED: {:02}", director.sector),
            },
            format!("CAUSE OF DEATH: {}", player.death.unwrap_or("UNKNOWN")),
        ];
        for (i, line) in details.iter().enumerate() {
            widgets::text(
                painter,
                Pos2::new(center, top + 44.0 + i as f32 * 26.0),
                Align2::CENTER_CENTER,
                17.0,
                widgets::color(palette::PARCHMENT),
                line,
            );
        }
        let entries = [
            ("RETURN TO BASE", Intent::Restart, -130.0),
            ("MAIN MENU", Intent::MainMenu, 130.0),
        ];
        for (label, intent, offset) in entries {
            let rect = Rect::from_center_size(
                Pos2::new(center + offset, top + 136.0),
                Vec2::new(220.0, 50.0),
            );
            let selected = intent == Intent::Restart;
            if widgets::button(ui, rect, label, 21.0, selected, &mut sounds.0) {
                intents.write(intent);
            }
        }
    });
    Ok(())
}
