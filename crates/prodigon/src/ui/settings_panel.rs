//! The one Settings panel, opened from the main menu or the pause menu.

use bevy::prelude::*;
use bevy_egui::{
    EguiContexts, EguiPrimaryContextPass,
    egui::{self, Align2, Order, Pos2, Rect, Ui, Vec2},
};

use super::{UiSet, UiSounds, widgets};
use crate::{
    audio::Sfx,
    controls::{Action, Binding, Bindings},
    flow::{Capturing, Intent, Screen},
    palette,
    settings::{DisplayMode, RESOLUTIONS, SETTINGS_FILE, Settings, Store},
};

/// The settings categories.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Audio,
    Quality,
    Controls,
}

/// Edits held until Apply; Back discards them.
#[derive(Resource, Default)]
pub struct Draft {
    pub settings: Settings,
    pub tab: Tab,
    waiting: Option<Action>,
    /// Whether the pointer rests on the field that is waiting for a binding.
    over_field: bool,
}

/// The settings panel shared by the main and pause menus.
pub struct SettingsPanelPlugin;

impl Plugin for SettingsPanelPlugin {
    /// Registers the panel and key rebinding.
    fn build(&self, app: &mut App) {
        app.init_resource::<Draft>()
            .add_systems(OnEnter(Screen::Settings), open)
            .add_systems(OnExit(Screen::Settings), close)
            .add_systems(
                EguiPrimaryContextPass,
                (capture_binding, panel)
                    .chain()
                    .in_set(UiSet::Screens)
                    .run_if(in_state(Screen::Settings)),
            );
    }
}

fn open(settings: Res<Settings>, mut draft: ResMut<Draft>) {
    draft.settings = settings.clone();
    draft.waiting = None;
}

fn close(mut draft: ResMut<Draft>, mut capturing: ResMut<Capturing>) {
    draft.waiting = None;
    capturing.0 = false;
}

/// Takes the next key or mouse button for the action being rebound.
fn capture_binding(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut draft: ResMut<Draft>,
    mut capturing: ResMut<Capturing>,
) {
    capturing.0 = draft.waiting.is_some();
    let Some(action) = draft.waiting else {
        return;
    };
    if keys.just_pressed(KeyCode::Escape) {
        draft.waiting = None;
        return;
    }
    // A click anywhere else gives up, so it cannot be bound by mistake.
    if mouse.get_just_pressed().next().is_some() && !draft.over_field {
        draft.waiting = None;
        return;
    }
    let pressed = keys
        .get_just_pressed()
        .find(|k| **k != KeyCode::Tab)
        .map(|&k| Binding::Key(k))
        .or_else(|| mouse.get_just_pressed().next().map(|&b| Binding::Mouse(b)));
    if let Some(binding) = pressed {
        draft.settings.bindings.set(action, binding);
        draft.waiting = None;
    }
}

const PANEL: Vec2 = Vec2::new(760.0, 480.0);
const ROW: f32 = 50.0;

/// Draws the settings panel and applies or discards edits.
fn panel(
    mut contexts: EguiContexts,
    mut draft: ResMut<Draft>,
    mut settings: ResMut<Settings>,
    store: Res<Store>,
    mut sounds: ResMut<UiSounds>,
    mut intents: MessageWriter<Intent>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let draft = &mut *draft;
    let sounds = &mut sounds.0;
    widgets::screen(ctx, "settings", Order::Foreground, |ui, full| {
        let panel = Rect::from_center_size(full.center(), PANEL);
        widgets::panel(ui.painter(), panel, 0.96);
        let inner = panel.shrink(28.0);

        let tabs = [
            ("AUDIO", Tab::Audio),
            ("QUALITY", Tab::Quality),
            ("CONTROLS", Tab::Controls),
        ];
        let width = (inner.width() - 16.0) / 3.0;
        for (i, (label, tab)) in tabs.into_iter().enumerate() {
            let rect = Rect::from_min_size(
                inner.min + Vec2::new(i as f32 * (width + 8.0), 0.0),
                Vec2::new(width, 40.0),
            );
            if widgets::button(ui, rect, label, 18.0, draft.tab == tab, sounds) {
                draft.tab = tab;
                draft.waiting = None;
            }
        }
        widgets::rule(
            ui.painter(),
            inner.min + Vec2::new(0.0, 54.0),
            inner.width(),
        );

        let body = Rect::from_min_max(inner.min + Vec2::new(12.0, 76.0), inner.max);
        match draft.tab {
            Tab::Audio => audio(ui, body, &mut draft.settings, sounds),
            Tab::Quality => quality(ui, body, &mut draft.settings, sounds),
            Tab::Controls => controls(ui, body, draft, sounds),
        }

        let foot = inner.bottom() - 44.0;
        widgets::rule(
            ui.painter(),
            Pos2::new(inner.left(), foot - 14.0),
            inner.width(),
        );
        let at = |x: f32| Rect::from_min_size(Pos2::new(x, foot), Vec2::new(200.0, 42.0));
        if widgets::button(ui, at(inner.left()), "BACK / ESC", 16.0, false, sounds) {
            intents.write(Intent::Back);
        }
        if draft.tab == Tab::Controls
            && widgets::button(
                ui,
                at(inner.center().x - 100.0),
                "RESET DEFAULTS",
                16.0,
                false,
                sounds,
            )
        {
            draft.settings.bindings = Bindings::default();
            draft.settings.sensitivity = Settings::default().sensitivity;
            draft.waiting = None;
        }
        if widgets::button(
            ui,
            at(inner.right() - 200.0),
            "APPLY / OK",
            16.0,
            false,
            sounds,
        ) {
            *settings = draft.settings.clone();
            store.save(SETTINGS_FILE, &*settings);
            intents.write(Intent::Back);
        }
    });
    Ok(())
}

fn label(ui: &Ui, at: Pos2, content: &str) {
    widgets::text(
        ui.painter(),
        at,
        Align2::LEFT_CENTER,
        18.0,
        widgets::color(palette::PARCHMENT),
        content,
    );
}

fn row(body: Rect, index: usize) -> Pos2 {
    body.min + Vec2::new(0.0, 14.0 + index as f32 * ROW)
}

/// A labelled slider row.
fn gauge_row(
    ui: &mut Ui,
    body: Rect,
    index: usize,
    name: &str,
    value: &mut f32,
    (min, max): (f32, f32),
    readout: impl Fn(f32) -> String,
) {
    let at = row(body, index);
    label(ui, at, name);
    let track = Rect::from_min_size(at + Vec2::new(250.0, -9.0), Vec2::new(300.0, 18.0));
    widgets::slider(ui, track, value, min, max);
    label(ui, at + Vec2::new(576.0, 0.0), &readout(*value));
}

fn value_rect(body: Rect, index: usize, width: f32) -> Rect {
    Rect::from_min_size(
        row(body, index) + Vec2::new(250.0, -17.0),
        Vec2::new(width, 34.0),
    )
}

/// A labelled on/off row.
fn toggle_row(
    ui: &mut Ui,
    body: Rect,
    index: usize,
    name: &str,
    value: &mut bool,
    sounds: &mut Vec<Sfx>,
) {
    label(ui, row(body, index), name);
    let state = if *value { "[ ON  ]" } else { "[ OFF ]" };
    if widgets::button(
        ui,
        value_rect(body, index, 130.0),
        state,
        17.0,
        false,
        sounds,
    ) {
        *value = !*value;
    }
}

/// `< VALUE >`: returns -1, 0 or 1.
fn selector_row(
    ui: &mut Ui,
    body: Rect,
    index: usize,
    name: &str,
    value: &str,
    sounds: &mut Vec<Sfx>,
) -> isize {
    label(ui, row(body, index), name);
    let area = value_rect(body, index, 300.0);
    let side = Vec2::new(40.0, area.height());
    let mut step = 0;
    if widgets::button(
        ui,
        Rect::from_min_size(area.min, side),
        "<",
        18.0,
        false,
        sounds,
    ) {
        step = -1;
    }
    let right = Rect::from_min_size(Pos2::new(area.right() - side.x, area.top()), side);
    if widgets::button(ui, right, ">", 18.0, false, sounds) {
        step = 1;
    }
    widgets::text(
        ui.painter(),
        area.center(),
        Align2::CENTER_CENTER,
        17.0,
        widgets::color(palette::BONE),
        value,
    );
    step
}

fn cycle<T: Copy + PartialEq>(all: &[T], current: T, step: isize) -> T {
    let index = all.iter().position(|&v| v == current).unwrap_or(0) as isize;
    all[(index + step).rem_euclid(all.len() as isize) as usize]
}

fn percent(v: f32) -> String {
    format!("{:>3.0}%", v * 100.0)
}

/// The volume and mute controls.
fn audio(ui: &mut Ui, body: Rect, s: &mut Settings, sounds: &mut Vec<Sfx>) {
    gauge_row(
        ui,
        body,
        0,
        "MASTER VOLUME",
        &mut s.master,
        (0.0, 1.0),
        percent,
    );
    gauge_row(ui, body, 1, "SFX / COMBAT", &mut s.sfx, (0.0, 1.0), percent);
    gauge_row(ui, body, 2, "MUSIC", &mut s.music, (0.0, 1.0), percent);
    toggle_row(ui, body, 4, "MUTE AUDIO", &mut s.mute, sounds);
}

/// The display and rendering controls.
fn quality(ui: &mut Ui, body: Rect, s: &mut Settings, sounds: &mut Vec<Sfx>) {
    let step = selector_row(ui, body, 0, "DISPLAY MODE", s.display.name(), sounds);
    s.display = cycle(&DisplayMode::ALL, s.display, step);
    let (w, h) = s.resolution;
    let step = selector_row(ui, body, 1, "RESOLUTION", &format!("{w} x {h}"), sounds);
    if step != 0 {
        s.resolution = cycle(&RESOLUTIONS, s.resolution, step);
    }
    gauge_row(
        ui,
        body,
        2,
        "FIELD OF VIEW",
        &mut s.fov,
        (60.0, 120.0),
        |v| format!("{v:.0}"),
    );
    toggle_row(ui, body, 3, "V-SYNC", &mut s.vsync, sounds);
    toggle_row(ui, body, 4, "VERTEX JITTER", &mut s.jitter, sounds);
}

/// The sensitivity slider and key bindings.
fn controls(ui: &mut Ui, body: Rect, draft: &mut Draft, sounds: &mut Vec<Sfx>) {
    use Action::*;
    gauge_row(
        ui,
        body,
        0,
        "MOUSE SENS",
        &mut draft.settings.sensitivity,
        (0.1, 4.0),
        |v| format!("{v:.2}"),
    );
    let left: [(&str, &[Action]); 6] = [
        ("MOVE FWD", &[Forward]),
        ("MOVE BACK", &[Back]),
        ("STRAFE L/R", &[StrafeLeft, StrafeRight]),
        ("SPRINT", &[Sprint]),
        ("JUMP", &[Jump]),
        ("CROUCH", &[Crouch]),
    ];
    let right: [(&str, &[Action]); 7] = [
        ("PRIMARY FIRE", &[Fire]),
        ("SECONDARY", &[Secondary]),
        ("GUN-BASH", &[Melee]),
        ("GRENADE", &[Grenade]),
        ("DASH / GRAPPLE", &[Dash, Hook]),
        ("INTERACT", &[Interact]),
        ("WEAPONS", &[Weapon1, Weapon2, Weapon3, Weapon4]),
    ];
    for (column, rows) in [&left[..], &right[..]].into_iter().enumerate() {
        for (i, &(name, actions)) in rows.iter().enumerate() {
            let at = body.min + Vec2::new(column as f32 * 356.0, 66.0 + i as f32 * 34.0);
            label(ui, at, name);
            // Four fields need the room a short name leaves.
            let (start, span) = if actions.len() > 2 {
                (90.0, 238.0)
            } else {
                (160.0, 168.0)
            };
            let width = if actions.len() > 1 {
                span / actions.len() as f32 - 4.0
            } else {
                96.0
            };
            for (n, &action) in actions.iter().enumerate() {
                let rect = Rect::from_min_size(
                    at + Vec2::new(start + n as f32 * (width + 4.0), -15.0),
                    Vec2::new(width, 30.0),
                );
                let waiting = draft.waiting == Some(action);
                if waiting {
                    draft.over_field = ui.rect_contains_pointer(rect);
                }
                let text = if waiting {
                    "...".to_string()
                } else {
                    draft.settings.bindings.label(action)
                };
                let id_label = format!("{text}##{action:?}");
                if key_button(ui, rect, &id_label, waiting, sounds) {
                    draft.waiting = Some(action);
                }
            }
        }
    }
}

/// A keybind field. The text after `##` only distinguishes equal labels.
fn key_button(ui: &mut Ui, rect: Rect, label: &str, waiting: bool, sounds: &mut Vec<Sfx>) -> bool {
    let shown = label.split("##").next().unwrap_or(label);
    let response = ui.interact(rect, egui::Id::new(label), egui::Sense::click());
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, widgets::color(palette::BLACK));
    let edge = if waiting || response.hovered() {
        palette::SULFUR
    } else {
        palette::STONE_DARK
    };
    widgets::bevel(
        painter,
        rect,
        widgets::color(edge),
        widgets::color(edge),
        2.0,
    );
    // Arrow keys go by their direction, and the rest is shrunk or cut to fit.
    let shown = shown.strip_prefix("ARROW").unwrap_or(shown);
    let room = rect.width() - 4.0;
    let size = (room / (shown.len() as f32 * 0.6)).clamp(12.0, 16.0);
    // No letter is narrower than eight screen pixels.
    let narrowest = 8.0 / painter.ctx().pixels_per_point();
    let shown = widgets::clip(shown, (room / narrowest.max(size * 0.6)) as usize);
    widgets::text(
        painter,
        rect.center(),
        Align2::CENTER_CENTER,
        size,
        widgets::color(palette::BONE),
        shown,
    );
    if response.clicked() {
        sounds.push(Sfx::Click);
    }
    response.clicked()
}
