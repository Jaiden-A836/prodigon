//! The list of saved games: load, rename, copy, overwrite and delete them.

use bevy::prelude::*;
use bevy_egui::{
    EguiContexts, EguiPrimaryContextPass,
    egui::{self, Align2, Color32, Order, Pos2, Rect, Vec2},
};
use prodigon_sim::base::Base;

use super::{UiSet, UiSounds, widgets};
use crate::{
    campaign::Campaign,
    flow::{Capturing, Intent, Screen, SettingsOrigin},
    palette,
    saves::{self, Entry, NAME_LENGTH, Saves},
    settings::Store,
};

/// Slots shown at once.
const PAGE: usize = 6;

/// What the screen remembers between frames.
#[derive(Default)]
struct View {
    selected: Option<String>,
    page: usize,
    /// The new name being typed.
    renaming: Option<String>,
    /// The action waiting to be pressed a second time.
    sure: Option<Action>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Delete,
    Overwrite,
}

/// Draws the saves screen.
pub struct SavesScreenPlugin;

impl Plugin for SavesScreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(EguiPrimaryContextPass, screen.in_set(UiSet::Screens));
    }
}

/// How long a slot has been played.
fn played(seconds: u64) -> String {
    format!("{}H {:02}M", seconds / 3600, seconds / 60 % 60)
}

/// The line under a slot's name.
fn summary(entry: &Entry) -> String {
    let profile = &entry.slot.profile;
    let place = profile
        .history
        .last()
        .map_or("THE BASTION", |(region, _)| region.name());
    format!(
        "{} CLEARED  -  {}  -  {}  -  {}",
        profile.completed,
        place.to_uppercase(),
        played(entry.slot.played),
        saves::date(entry.slot.saved_at),
    )
}

/// Shows the saved games and what can be done with each.
#[allow(clippy::too_many_arguments)]
fn screen(
    mut contexts: EguiContexts,
    state: Res<State<Screen>>,
    origin: Res<SettingsOrigin>,
    base: Option<Res<Base>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut capturing: ResMut<Capturing>,
    store: Res<Store>,
    mut saves: ResMut<Saves>,
    mut campaign: ResMut<Campaign>,
    mut view: Local<View>,
    mut sounds: ResMut<UiSounds>,
    mut intents: MessageWriter<Intent>,
) -> Result {
    if *state.get() != Screen::Saves {
        if view.renaming.is_some() {
            capturing.0 = false;
        }
        *view = View::default();
        return Ok(());
    }
    let ctx = contexts.ctx_mut()?;
    if view.renaming.is_some() && keys.just_pressed(KeyCode::Escape) {
        view.renaming = None;
        capturing.0 = false;
    }
    let under_way = origin.0 != Screen::MainMenu;
    // Saving into a slot only makes sense from the base.
    let playing = under_way && base.is_some();
    widgets::screen(ctx, "saves", Order::Middle, |ui, full| {
        ui.painter()
            .rect_filled(full, 0.0, Color32::from_black_alpha(150));
        let panel = Rect::from_center_size(full.center(), Vec2::new(940.0, 560.0));
        widgets::panel(ui.painter(), panel, 0.97);
        let text = |ui: &egui::Ui, at: Pos2, size: f32, color: palette::Rgb, what: &str| {
            widgets::text(
                ui.painter(),
                at,
                Align2::LEFT_CENTER,
                size,
                widgets::color(color),
                what,
            );
        };
        let corner = panel.min + Vec2::new(28.0, 40.0);
        text(ui, corner, 30.0, palette::BONE, "SAVES");
        widgets::rule(
            ui.painter(),
            corner + Vec2::new(0.0, 30.0),
            panel.width() - 56.0,
        );

        let pages = saves.list.len().div_ceil(PAGE).max(1);
        view.page = view.page.min(pages - 1);
        let top = corner.y + 50.0;
        if saves.list.is_empty() {
            text(
                ui,
                Pos2::new(corner.x, top + 20.0),
                18.0,
                palette::SLATE,
                "NO SAVES YET",
            );
        }
        for (row, entry) in saves
            .list
            .iter()
            .skip(view.page * PAGE)
            .take(PAGE)
            .enumerate()
        {
            let rect = Rect::from_min_size(
                Pos2::new(corner.x, top + row as f32 * 62.0),
                Vec2::new(600.0, 54.0),
            );
            let chosen = view.selected.as_ref() == Some(&entry.id);
            if widgets::button(ui, rect, "", 18.0, chosen, &mut sounds.0) {
                view.selected = Some(entry.id.clone());
                view.renaming = None;
                view.sure = None;
            }
            let current = saves.current.as_ref() == Some(&entry.id);
            text(
                ui,
                rect.min + Vec2::new(40.0, 17.0),
                19.0,
                if current {
                    palette::SULFUR
                } else {
                    palette::BONE
                },
                &entry.slot.name,
            );
            text(
                ui,
                rect.min + Vec2::new(40.0, 39.0),
                12.0,
                palette::PARCHMENT,
                &summary(entry),
            );
        }

        let side = Pos2::new(corner.x + 630.0, top);
        let size = Vec2::new(254.0, 44.0);
        let place = |i: usize| Rect::from_min_size(side + Vec2::Y * (i as f32 * 54.0), size);
        let selected = view.selected.clone().filter(|id| saves.entry(id).is_some());
        if let Some(id) = selected {
            let current = saves.current.as_ref() == Some(&id);
            if widgets::button(ui, place(0), "LOAD", 20.0, true, &mut sounds.0)
                && let Some(profile) = saves.open(&id)
            {
                *campaign = Campaign::new(profile);
                intents.write(Intent::Loaded);
            }
            let mut next = 1;
            if playing {
                let label = if view.sure == Some(Action::Overwrite) {
                    "SURE? OVERWRITE"
                } else {
                    "SAVE HERE"
                };
                if widgets::button(ui, place(next), label, 18.0, false, &mut sounds.0) {
                    if current || view.sure == Some(Action::Overwrite) {
                        saves.write_to(&store, Some(&id), &campaign.profile);
                        view.sure = None;
                    } else {
                        view.sure = Some(Action::Overwrite);
                    }
                }
                next += 1;
            }
            if let Some(name) = &mut view.renaming {
                let edit = egui::TextEdit::singleline(name)
                    .char_limit(NAME_LENGTH)
                    .font(egui::TextStyle::Heading);
                let response = ui.put(place(next), edit);
                response.request_focus();
                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    saves.rename(&store, &id, name);
                    view.renaming = None;
                }
            } else if widgets::button(ui, place(next), "RENAME", 18.0, false, &mut sounds.0) {
                view.renaming = saves.entry(&id).map(|e| e.slot.name.clone());
            }
            next += 1;
            if widgets::button(ui, place(next), "COPY", 18.0, false, &mut sounds.0) {
                saves.copy(&store, &id);
            }
            next += 1;
            // The game under way cannot be deleted from inside itself.
            if !(current && under_way) {
                let label = if view.sure == Some(Action::Delete) {
                    "SURE? DELETE"
                } else {
                    "DELETE"
                };
                if widgets::button(ui, place(next), label, 18.0, false, &mut sounds.0) {
                    if view.sure == Some(Action::Delete) {
                        saves.delete(&store, &id);
                        view.selected = None;
                        view.sure = None;
                        if current {
                            let newest = saves.list.first().map(|e| e.id.clone());
                            let profile = newest
                                .and_then(|id| saves.open(&id))
                                .unwrap_or_else(|| saves.begin());
                            *campaign = Campaign::new(profile);
                        }
                    } else {
                        view.sure = Some(Action::Delete);
                    }
                }
            }
        }

        let foot = panel.bottom() - 70.0;
        let small = Vec2::new(60.0, 44.0);
        if pages > 1 {
            let back = Rect::from_min_size(Pos2::new(corner.x, foot), small);
            if widgets::button(ui, back, "<", 20.0, false, &mut sounds.0) {
                view.page = view.page.saturating_sub(1);
            }
            let on = back.translate(Vec2::X * 70.0);
            if widgets::button(ui, on, ">", 20.0, false, &mut sounds.0) {
                view.page = (view.page + 1).min(pages - 1);
            }
        }
        if playing {
            let rect = Rect::from_min_size(Pos2::new(corner.x + 180.0, foot), size);
            if widgets::button(ui, rect, "SAVE AS NEW", 18.0, false, &mut sounds.0) {
                saves.write_to(&store, None, &campaign.profile);
                view.page = 0;
            }
        }
        let rect = Rect::from_min_size(Pos2::new(corner.x + 630.0, foot), size);
        if widgets::button(ui, rect, "BACK", 20.0, false, &mut sounds.0) {
            intents.write(Intent::Back);
        }
        if saves.failed {
            let at = Pos2::new(corner.x, foot + 56.0);
            let notice = "SAVE FAILED - PROGRESS IS NOT BEING KEPT";
            text(ui, at, 14.0, palette::SULFUR, notice);
        }
    });
    // Escape cancels the name being typed rather than leaving the screen.
    capturing.0 = view.renaming.is_some();
    Ok(())
}
