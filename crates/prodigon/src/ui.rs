//! The interface: one visual language of bolted iron, shared by every screen.

mod captions;
mod face;
mod hud;
mod intro;
mod logo;
mod menus;
mod mission;
mod saves;
pub mod settings_panel;
mod stations;
mod widgets;

use bevy::{prelude::*, window::PrimaryWindow};
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};

use crate::{
    audio::{Play, Sfx},
    flow::{Screen, SettingsOrigin},
    render::Scene,
};

/// The interface is laid out for this height and scaled to the window.
const DESIGN_HEIGHT: f32 = 720.0;
/// The widest panels need this much width, so narrow windows scale down more.
const DESIGN_WIDTH: f32 = 1280.0;

/// Sounds requested by widgets during the current pass.
#[derive(Resource, Default)]
pub struct UiSounds(pub Vec<Sfx>);

/// Draws the HUD, menus and overlays.
pub struct UiPlugin;

impl Plugin for UiPlugin {
    /// Registers every part of the interface.
    fn build(&self, app: &mut App) {
        app.init_resource::<UiSounds>()
            .add_plugins((
                hud::HudPlugin,
                menus::MenuPlugin,
                saves::SavesScreenPlugin,
                captions::CaptionPlugin,
                mission::MissionHudPlugin,
                stations::StationPlugin,
                settings_panel::SettingsPanelPlugin,
                intro::IntroUiPlugin,
            ))
            .add_systems(
                EguiPrimaryContextPass,
                (backdrop, scale).chain().in_set(UiSet::Backdrop),
            )
            .configure_sets(
                EguiPrimaryContextPass,
                (UiSet::Backdrop, UiSet::Screens).chain(),
            )
            .add_systems(Startup, logo::load_art_pending)
            .add_systems(Update, flush_sounds);
    }
}

/// The drawing order of interface layers.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub enum UiSet {
    Backdrop,
    Screens,
}

/// Paints the low resolution 3D image behind everything.
fn backdrop(mut contexts: EguiContexts, scene: Res<Scene>) -> Result {
    let ctx = contexts.ctx_mut()?;
    let full = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    ctx.layer_painter(egui::LayerId::background()).image(
        scene.egui,
        ctx.content_rect(),
        full,
        egui::Color32::WHITE,
    );
    Ok(())
}

fn scale(mut contexts: EguiContexts, windows: Query<&Window, With<PrimaryWindow>>) -> Result {
    if let Ok(window) = windows.single() {
        let size = Vec2::new(window.width(), window.height());
        contexts.ctx_mut()?.set_zoom_factor(zoom(size));
    }
    Ok(())
}

/// How much the interface is enlarged for a window of this size.
fn zoom(window: Vec2) -> f32 {
    (window.x / DESIGN_WIDTH)
        .min(window.y / DESIGN_HEIGHT)
        .max(0.5)
}

fn flush_sounds(mut sounds: ResMut<UiSounds>, mut play: MessageWriter<Play>) {
    for sfx in sounds.0.drain(..) {
        play.write(Play(sfx));
    }
}

/// Whether a screen or the screen under Settings is the given one.
fn showing(screen: Screen, origin: &SettingsOrigin, wanted: Screen) -> bool {
    screen == wanted || (screen == Screen::Settings && origin.0 == wanted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_windows_still_hold_the_design() {
        assert_eq!(zoom(Vec2::new(1920.0, 1080.0)), 1.5);
        assert_eq!(zoom(Vec2::new(1280.0, 960.0)), 1.0);
    }
}
