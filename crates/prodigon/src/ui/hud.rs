//! Corner blocks and reticle; the centre of the screen stays clear.

use bevy::prelude::*;
use bevy_egui::{
    EguiContexts, EguiPrimaryContextPass,
    egui::{Align2, Color32, Order, Painter, Pos2, Rect, Stroke, Vec2},
};
use prodigon_sim::{
    Stats,
    arena::Arena,
    director::{Director, terminal_in_reach},
    enemy::{Body, Enemy},
    events::SimEvent,
    player::Player,
    tuning::{grenade, player as pt},
    weapons::{Arsenal, Weapon},
};

use super::{UiSet, showing, widgets};
use crate::{
    controls::Action,
    flow::{Screen, SettingsOrigin},
    palette,
    settings::Settings,
};

/// Seconds left on each feedback flash.
#[derive(Resource, Default)]
struct Feedback {
    plating: f32,
    health: f32,
    heal: f32,
    healed: f32,
    ready: f32,
    /// Seconds left on the sector banner.
    banner: f32,
    telemetry: bool,
}

/// Draws the in-game HUD.
pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Feedback>()
            .add_systems(Update, feedback)
            .add_systems(EguiPrimaryContextPass, hud.in_set(UiSet::Screens));
    }
}

/// Tracks damage and heal flashes and the telemetry toggle.
fn feedback(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<Screen>>,
    mut events: MessageReader<SimEvent>,
    mut feedback: ResMut<Feedback>,
) {
    if keys.just_pressed(KeyCode::Tab) && *state.get() == Screen::InGame {
        feedback.telemetry = !feedback.telemetry;
    }
    if matches!(state.get(), Screen::MainMenu | Screen::Intro) {
        let telemetry = feedback.telemetry;
        *feedback = Feedback {
            telemetry,
            banner: 3.0,
            ..default()
        };
        events.clear();
        return;
    }
    let dt = if *state.get() == Screen::InGame {
        time.delta_secs()
    } else {
        0.0
    };
    let f = &mut *feedback;
    for timer in [
        &mut f.plating,
        &mut f.health,
        &mut f.heal,
        &mut f.ready,
        &mut f.banner,
    ] {
        *timer = (*timer - dt).max(0.0);
    }
    for event in events.read() {
        match *event {
            SimEvent::PlatingHit => f.plating = 0.25,
            SimEvent::HealthHit => f.health = 0.4,
            SimEvent::Healed { amount, .. } if amount > 0.0 => {
                f.heal = 0.8;
                f.healed = amount;
            }
            SimEvent::PlatingRegenComplete => f.ready = 0.5,
            SimEvent::SectorStarted { .. } => f.banner = 3.0,
            _ => {}
        }
    }
}

/// Draws the HUD while a run is on screen.
fn hud(
    mut contexts: EguiContexts,
    state: Res<State<Screen>>,
    origin: Res<SettingsOrigin>,
    player: Res<Player>,
    director: Res<Director>,
    arena: Res<Arena>,
    settings: Res<Settings>,
    stats: Res<Stats>,
    feedback: Res<Feedback>,
    enemies: Query<(&Enemy, &Body)>,
) -> Result {
    let screen = *state.get();
    let visible = [Screen::InGame, Screen::Paused]
        .into_iter()
        .any(|s| showing(screen, &origin, s));
    if !visible {
        return Ok(());
    }
    let ctx = contexts.ctx_mut()?;
    widgets::screen(ctx, "hud", Order::Background, |ui, full| {
        let painter = ui.painter();
        damage_edges(painter, full, &feedback);
        corners(painter, full, &director, &arena);
        survivability(painter, full, &player, &feedback);
        arsenal(painter, full, &player.arsenal);
        reticle(painter, full.center(), &player.arsenal);
        objective(
            painter, full, &director, &arena, &player, &settings, &feedback,
        );
        if feedback.telemetry {
            telemetry(painter, full, &director, &player, &stats, &enemies);
        }
    });
    Ok(())
}

/// Copper sparks for plating, heavy red for health.
fn damage_edges(painter: &Painter, full: Rect, feedback: &Feedback) {
    for (timer, total, tint, depth) in [
        (feedback.plating, 0.25, palette::COPPER, 36.0),
        (feedback.health, 0.4, palette::BLOOD, 90.0),
    ] {
        if timer <= 0.0 {
            continue;
        }
        let strength = timer / total;
        for i in 0..6 {
            let inset = i as f32 * depth / 6.0;
            painter.rect_stroke(
                full.shrink(inset + depth / 12.0),
                0.0,
                Stroke::new(
                    depth / 6.0,
                    widgets::faded(tint, strength * (0.55 - i as f32 * 0.085)),
                ),
                bevy_egui::egui::StrokeKind::Middle,
            );
        }
    }
}

/// The sector indicator and mutator tag.
fn corners(painter: &Painter, full: Rect, director: &Director, arena: &Arena) {
    let chalk = widgets::color(palette::BONE);
    let left = full.min + Vec2::new(24.0, 20.0);
    widgets::text(
        painter,
        left,
        Align2::LEFT_TOP,
        20.0,
        chalk,
        format!("[SECTOR: {:02}]", director.sector),
    );
    widgets::text(
        painter,
        left + Vec2::new(0.0, 28.0),
        Align2::LEFT_TOP,
        13.0,
        widgets::color(palette::SLATE),
        arena.name,
    );
    if let Some(mutator) = director.mutator {
        widgets::text(
            painter,
            Pos2::new(full.right() - 24.0, full.top() + 20.0),
            Align2::RIGHT_TOP,
            18.0,
            widgets::color(palette::SULFUR),
            format!("[MUTATOR: {}]", mutator.name()),
        );
    }
}

/// Plating directly above health. Plating is deliberately never numbered.
fn survivability(painter: &Painter, full: Rect, player: &Player, feedback: &Feedback) {
    let block = Rect::from_min_size(
        Pos2::new(full.left() + 24.0, full.bottom() - 112.0),
        Vec2::new(320.0, 90.0),
    );
    widgets::panel(painter, block, 0.82);
    let vitals = player.vitals;
    let copper = if feedback.ready > 0.0 || vitals.regenerating {
        widgets::color(palette::BONE)
    } else {
        widgets::color(palette::COPPER)
    };
    let left = block.left() + 24.0;
    widgets::text(
        painter,
        Pos2::new(left, block.top() + 18.0),
        Align2::LEFT_CENTER,
        14.0,
        widgets::color(palette::COPPER),
        "[===] PLATING",
    );
    widgets::gauge(
        painter,
        Rect::from_min_size(Pos2::new(left, block.top() + 30.0), Vec2::new(212.0, 9.0)),
        10,
        vitals.plating / pt::PLATING,
        copper,
    );
    let health = if feedback.heal > 0.55 {
        widgets::color(palette::SULFUR)
    } else if vitals.health <= pt::HEALTH * 0.3 {
        widgets::color(palette::BLOOD)
    } else {
        widgets::color(palette::SLATE_LIGHT)
    };
    let bar = Rect::from_min_size(Pos2::new(left, block.top() + 48.0), Vec2::new(212.0, 24.0));
    widgets::gauge(painter, bar, 20, vitals.health / pt::HEALTH, health);
    widgets::text(
        painter,
        Pos2::new(block.right() - 20.0, bar.center().y),
        Align2::RIGHT_CENTER,
        26.0,
        health,
        format!("{:.0}", vitals.health.ceil()),
    );
    if feedback.heal > 0.0 {
        widgets::text(
            painter,
            Pos2::new(
                block.right() - 20.0,
                block.top() - 8.0 - (0.8 - feedback.heal) * 20.0,
            ),
            Align2::RIGHT_BOTTOM,
            22.0,
            widgets::faded(palette::SULFUR, feedback.heal * 2.0),
            format!("+{:.0}", feedback.healed),
        );
    }
}

/// The weapon slots and grenade status.
fn arsenal(painter: &Painter, full: Rect, arsenal: &Arsenal) {
    let block = Rect::from_min_size(
        Pos2::new(full.right() - 344.0, full.bottom() - 112.0),
        Vec2::new(320.0, 90.0),
    );
    widgets::panel(painter, block, 0.82);
    for (i, weapon) in Weapon::ALL.into_iter().enumerate() {
        let active = arsenal.weapon == weapon;
        let slot = Rect::from_min_size(
            block.min + Vec2::new(22.0 + i as f32 * 94.0, 14.0),
            Vec2::new(88.0, 38.0),
        );
        painter.rect_filled(slot, 0.0, widgets::color(palette::BLACK));
        let edge = widgets::color(if active {
            palette::SULFUR
        } else {
            palette::SLATE_DARK
        });
        widgets::bevel(painter, slot, edge, edge, 2.0);
        let ink = widgets::color(if active {
            palette::BONE
        } else {
            palette::SLATE
        });
        widgets::text(
            painter,
            slot.center_top() + Vec2::Y * 11.0,
            Align2::CENTER_CENTER,
            14.0,
            ink,
            format!("[{}]{}", i + 1, if active { "*" } else { "" }),
        );
        widgets::text(
            painter,
            slot.center_top() + Vec2::Y * 27.0,
            Align2::CENTER_CENTER,
            11.0,
            ink,
            weapon.spec().name,
        );
        // Recovery of the weapon, shown as a shrinking strip.
        let remaining = (arsenal.cooldowns[i] / weapon.spec().cooldown).clamp(0.0, 1.0);
        if remaining > 0.0 && weapon.spec().cooldown > 0.4 {
            painter.rect_filled(
                Rect::from_min_size(slot.left_bottom(), Vec2::new(slot.width() * remaining, 3.0)),
                0.0,
                widgets::color(palette::OCHRE),
            );
        }
    }
    let (status, tint) = if arsenal.grenade <= 0.0 {
        ("[READY]".to_string(), palette::SULFUR)
    } else {
        let left = arsenal.grenade.min(grenade::COOLDOWN);
        (format!("[{left:.1}s]"), palette::SLATE)
    };
    widgets::text(
        painter,
        Pos2::new(block.center().x, block.top() + 72.0),
        Align2::CENTER_CENTER,
        15.0,
        widgets::color(tint),
        format!("GRENADE: {status}"),
    );
}

/// Opens up and turns sulfur when an execution is within gun-bash reach.
fn reticle(painter: &Painter, center: Pos2, arsenal: &Arsenal) {
    let (gap, tint) = if arsenal.execution_in_reach {
        (9.0, palette::SULFUR)
    } else {
        (4.0, palette::BONE)
    };
    for dir in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
        let line = [center + dir * gap, center + dir * (gap + 6.0)];
        painter.line_segment(line, Stroke::new(4.0, Color32::from_black_alpha(160)));
        painter.line_segment(line, Stroke::new(2.0, widgets::color(tint)));
    }
    painter.circle_filled(center, 1.2, widgets::color(tint));
}

/// Tells the player what is happening and what to do next.
fn objective(
    painter: &Painter,
    full: Rect,
    director: &Director,
    arena: &Arena,
    player: &Player,
    settings: &Settings,
    feedback: &Feedback,
) {
    let at = Pos2::new(full.center().x, full.top() + 76.0);
    if director.cleared {
        widgets::text(
            painter,
            at,
            Align2::CENTER_CENTER,
            17.0,
            widgets::color(palette::SULFUR),
            "CORE RELAY LIVE - REACH THE TERMINAL",
        );
        if terminal_in_reach(arena, player) {
            let key = settings.bindings.label(Action::Interact);
            widgets::text(
                painter,
                full.center() + Vec2::new(0.0, 80.0),
                Align2::CENTER_CENTER,
                20.0,
                widgets::color(palette::BONE),
                format!("[{key}] OVERRIDE"),
            );
        }
    } else if feedback.banner > 0.0 {
        widgets::text(
            painter,
            at,
            Align2::CENTER_CENTER,
            22.0,
            widgets::faded(palette::BONE, feedback.banner),
            format!("SECTOR {:02} // {}", director.sector, arena.name),
        );
    }
}

/// Debug overlay of the director and every state machine.
fn telemetry(
    painter: &Painter,
    full: Rect,
    director: &Director,
    player: &Player,
    stats: &Stats,
    enemies: &Query<(&Enemy, &Body)>,
) {
    let mut lines = vec![
        format!(
            "GATES {} {}  QUEUE {}  KILLS {}",
            u8::from(director.gate_open(0)),
            u8::from(director.gate_open(1)),
            director.pending(),
            stats.kills
        ),
        format!(
            "REGEN {:.1}s  POS {:.1} {:.1}",
            player.vitals.undamaged, player.pos.x, player.pos.z
        ),
    ];
    lines.extend(enemies.iter().take(14).map(|(enemy, body)| {
        format!(
            "{:<8}{:<10}{:>4.0}hp {:>4.1}m",
            enemy.role.name(),
            format!("{:?}", enemy.state).to_uppercase(),
            enemy.health,
            body.pos.distance(player.pos)
        )
    }));
    let block = Rect::from_min_size(
        Pos2::new(full.right() - 376.0, full.top() + 56.0),
        Vec2::new(352.0, 24.0 + lines.len() as f32 * 18.0),
    );
    widgets::panel(painter, block, 0.8);
    for (i, line) in lines.iter().enumerate() {
        widgets::text(
            painter,
            block.min + Vec2::new(20.0, 16.0 + i as f32 * 18.0),
            Align2::LEFT_CENTER,
            13.0,
            widgets::color(palette::SLATE_LIGHT),
            line,
        );
    }
}
