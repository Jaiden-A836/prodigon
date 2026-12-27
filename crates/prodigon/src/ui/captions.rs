//! What people say, one short line at a time at the bottom of the view.

use bevy::prelude::*;
use bevy_egui::{
    EguiContexts, EguiPrimaryContextPass,
    egui::{Align2, Order, Pos2, Vec2},
};
use prodigon_sim::{events::SimEvent, story::Speaker};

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
fn hear(time: Res<Time>, mut events: MessageReader<SimEvent>, mut caption: ResMut<Caption>) {
    if let Some((_, _, left)) = &mut caption.0 {
        *left -= time.delta_secs();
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

/// Breaks a line into rows that fit.
fn rows(line: &str) -> Vec<String> {
    let mut rows = vec![String::new()];
    for word in line.split_whitespace() {
        let row = rows.last_mut().expect("there is always a row");
        if !row.is_empty() && row.len() + 1 + word.len() > ROW {
            rows.push(word.to_uppercase());
        } else {
            if !row.is_empty() {
                row.push(' ');
            }
            row.push_str(&word.to_uppercase());
        }
    }
    rows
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
        for row in rows(line) {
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
        let wrapped = rows(line);
        assert!(wrapped.len() == 2 && wrapped.iter().all(|r| r.len() <= ROW));
        assert_eq!(wrapped.join(" "), line.to_uppercase());
    }
}
