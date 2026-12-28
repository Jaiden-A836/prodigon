//! What people say, one short line at a time at the bottom of the view.

use bevy::prelude::*;
use bevy_egui::{
    EguiContexts, EguiPrimaryContextPass,
    egui::{Align2, Order, Pos2, Vec2},
};
use prodigon_sim::{arena::Arena, events::SimEvent, story::Speaker};

use super::{UiSet, widgets};
use crate::{flow::Screen, palette};

/// Seconds a line stays up.
const HOLD: f32 = 5.0;
/// Letters to a row before it wraps.
const ROW: usize = 52;

/// The line on screen and how long it has left.
#[derive(Resource, Default)]
struct Caption(Option<(Speaker, &'static str, f32)>);

/// Shows spoken lines.
pub struct CaptionPlugin;

impl Plugin for CaptionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Caption>()
            .add_systems(Update, hear)
            .add_systems(
                EguiPrimaryContextPass,
                draw.in_set(UiSet::Screens).run_if(in_state(Screen::InGame)),
            );
    }
}

/// Takes up whatever was last said and lets it fade.
fn hear(
    time: Res<Time>,
    state: Res<State<Screen>>,
    arena: Res<Arena>,
    mut events: MessageReader<SimEvent>,
    mut caption: ResMut<Caption>,
    mut level: Local<Option<u64>>,
) {
    // Nothing said carries over into another run.
    if level.replace(arena.id) != Some(arena.id) {
        caption.0 = None;
    }
    if matches!(
        state.get(),
        Screen::MainMenu | Screen::Intro | Screen::GameOver
    ) {
        caption.0 = None;
        events.clear();
        return;
    }
    if let Some((_, _, left)) = &mut caption.0 {
        if *state.get() == Screen::InGame {
            *left -= time.delta_secs();
        }
        if *left <= 0.0 {
            caption.0 = None;
        }
    }
    for event in events.read() {
        if let SimEvent::Said { who, line } = *event {
            caption.0 = Some((who, line, HOLD));
        }
    }
}

/// Puts the current spoken line on screen.
fn draw(mut contexts: EguiContexts, caption: Res<Caption>) -> Result {
    let Some((who, line, _)) = caption.0 else {
        return Ok(());
    };
    let ctx = contexts.ctx_mut()?;
    widgets::screen(ctx, "captions", Order::Foreground, |ui, full| {
        let painter = ui.painter();
        let mut at = Pos2::new(full.center().x, full.bottom() - 190.0);
        widgets::text(
            painter,
            at,
            Align2::CENTER_CENTER,
            14.0,
            widgets::color(palette::SULFUR),
            who.name(),
        );
        for row in widgets::wrap(&line.to_uppercase(), ROW) {
            at += Vec2::Y * 22.0;
            widgets::text(
                painter,
                at,
                Align2::CENTER_CENTER,
                18.0,
                widgets::color(palette::BONE),
                &row,
            );
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_lines_wrap_without_losing_words() {
        let line = "Prodigon rebuilds every body it reaches. We stand on its lid, and we stay.";
        let line = line.to_uppercase();
        let wrapped = widgets::wrap(&line, ROW);
        assert!(wrapped.len() == 2 && wrapped.iter().all(|r| r.len() <= ROW));
        assert_eq!(wrapped.join(" "), line);
    }
}
