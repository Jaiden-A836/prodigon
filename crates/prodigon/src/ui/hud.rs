//! Status bar, reticle and messages; the centre of the screen stays clear.

use bevy::prelude::*;
use bevy_egui::{
    EguiContexts, EguiPrimaryContextPass,
    egui::{Align2, Color32, Order, Painter, Pos2, Rect, Shape, Stroke, Vec2},
};
use prodigon_sim::{
    Stats,
    arena::Arena,
    base::Base,
    director::{Director, terminal_in_reach},
    enemy::{Body, Enemy},
    events::SimEvent,
    mission::Mission,
    player::Player,
    tuning::player as pt,
    weapons::{Arsenal, CRUCIBLE_CHARGE, Frame},
};

use super::{UiSet, face, showing, widgets};
use crate::{
    controls::Action,
    flow::{Screen, SettingsOrigin},
    palette,
    render::fx::Feel,
    settings::Settings,
};

/// Height of the status bar.
const BAR: f32 = 88.0;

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
    arena: Res<Arena>,
    mut level: Local<Option<u64>>,
) {
    if keys.just_pressed(KeyCode::Tab) && *state.get() == Screen::InGame {
        feedback.telemetry = !feedback.telemetry;
    }
    // A new arena means a new run or sector: nothing carries over.
    // Doors and lifts change the arena too; only a new load has a new id.
    if level.replace(arena.id) != Some(arena.id) {
        let telemetry = feedback.telemetry;
        *feedback = Feedback {
            telemetry,
            banner: 3.0,
            ..default()
        };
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
                // Heals that land together add up.
                if f.heal <= 0.0 {
                    f.healed = 0.0;
                }
                f.heal = 0.8;
                f.healed += amount;
            }
            SimEvent::PlatingRegenComplete => f.ready = 0.5,
            SimEvent::SectorStarted { .. } => f.banner = 3.0,
            _ => {}
        }
    }
}

/// Draws the HUD while a run is on screen.
#[allow(clippy::too_many_arguments)]
fn hud(
    mut contexts: EguiContexts,
    time: Res<Time>,
    state: Res<State<Screen>>,
    origin: Res<SettingsOrigin>,
    player: Res<Player>,
    director: Res<Director>,
    arena: Res<Arena>,
    settings: Res<Settings>,
    stats: Res<Stats>,
    feel: Res<Feel>,
    feedback: Res<Feedback>,
    enemies: Query<(&Enemy, &Body)>,
    base: Option<Res<Base>>,
    mission: Option<Res<Mission>>,
    campaign: Res<crate::campaign::Campaign>,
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
        washes(painter, full, &feel);
        if arena.water_depth(player.eye()) > 0.0 {
            painter.rect_filled(full, 0.0, widgets::faded([18, 74, 82], 0.55));
        }
        damage_edges(painter, full, &feedback);
        // The base and missions have their own headings.
        let arena_run = base.is_none() && mission.is_none();
        if base.is_none() {
            corners(painter, full, &director, &arena, &stats, arena_run);
        }
        let bar = Rect::from_min_max(Pos2::new(full.left(), full.bottom() - BAR), full.max);
        plate(painter, bar);
        survivability(painter, bar, &player, &feedback);
        portrait(painter, bar, time.elapsed_secs(), &player, &feel, &feedback);
        arsenal(painter, bar, &player.arsenal);
        reticle(painter, full.center(), &player.arsenal);
        hit_marks(painter, full.center(), &feel);
        if let Some((who, words, _)) = campaign.radio.filter(|_| base.is_none()) {
            // Spoken lines are set in capitals, the same as the captions.
            let words = words.to_uppercase();
            for (line, y, size, colour) in [
                // Below the optional work and a boss's health.
                (who.name(), 230.0, 14.0, palette::SULFUR),
                (words.as_str(), 252.0, 17.0, palette::BONE),
            ] {
                widgets::text(
                    painter,
                    Pos2::new(full.center().x, full.top() + y),
                    Align2::CENTER_CENTER,
                    size,
                    widgets::color(colour),
                    line,
                );
            }
        }
        if let Some((relic, left)) = player.relic {
            widgets::text(
                painter,
                Pos2::new(full.center().x, bar.top() - 26.0),
                Align2::CENTER_CENTER,
                21.0,
                widgets::color(palette::GOLD),
                format!("{} {}", relic.name(), left.ceil()),
            );
        }
        if arena_run {
            objective(
                painter, full, &director, &arena, &player, &settings, &feedback,
            );
        }
        if feedback.telemetry {
            telemetry(painter, full, &director, &player, &stats, &enemies);
        }
    });
    Ok(())
}

/// Red for pain and amber for pickups, over the whole view.
fn washes(painter: &Painter, full: Rect, feel: &Feel) {
    for (strength, tint, most) in [
        (feel.red, palette::BLOOD, 0.45),
        (feel.gold, palette::SULFUR, 0.2),
    ] {
        if strength > 0.01 {
            painter.rect_filled(full, 0.0, widgets::faded(tint, strength.min(1.0) * most));
        }
    }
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

/// The sector, its mutator and the score.
fn corners(
    painter: &Painter,
    full: Rect,
    director: &Director,
    arena: &Arena,
    stats: &Stats,
    numbered: bool,
) {
    let chalk = widgets::color(palette::BONE);
    // A stone tag behind each corner's readout.
    let tag = Vec2::new(212.0, 62.0);
    let inset = Vec2::new(10.0, 8.0);
    widgets::panel(painter, Rect::from_min_size(full.min + inset, tag), 0.92);
    let far = Pos2::new(full.right() - inset.x - tag.x, full.top() + inset.y);
    widgets::panel(painter, Rect::from_min_size(far, tag), 0.92);
    let left = full.min + Vec2::new(32.0, 20.0);
    widgets::text(
        painter,
        left,
        Align2::LEFT_TOP,
        20.0,
        chalk,
        if numbered {
            format!("SECTOR {:02}", director.sector)
        } else {
            "MISSION".to_string()
        },
    );
    widgets::text(
        painter,
        left + Vec2::new(0.0, 28.0),
        Align2::LEFT_TOP,
        13.0,
        widgets::color(palette::PARCHMENT),
        arena.name,
    );
    let right = Pos2::new(full.right() - 32.0, full.top() + 18.0);
    widgets::text(
        painter,
        right,
        Align2::RIGHT_TOP,
        13.0,
        widgets::color(palette::PARCHMENT),
        format!("KILLS {}", stats.kills),
    );
    if let Some(mutator) = director.mutator {
        widgets::text(
            painter,
            right + Vec2::new(0.0, 30.0),
            Align2::RIGHT_TOP,
            14.0,
            widgets::color(palette::SULFUR),
            format!("MUTATOR: {}", mutator.name()),
        );
    }
}

/// The pitted iron strip the readouts are bolted to.
fn plate(painter: &Painter, bar: Rect) {
    painter.rect_filled(bar, 0.0, widgets::color([46, 34, 27]));
    let mut seed = 0x2545_f491u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed % 10_000) as f32 / 10_000.0
    };
    for _ in 0..(bar.width() / 3.0) as u32 {
        let min = Pos2::new(
            bar.left() + next() * bar.width(),
            bar.top() + next() * (bar.height() - 4.0),
        );
        let size = Vec2::new(4.0 + (next() * 3.0).floor() * 4.0, 4.0);
        let tint = if next() < 0.5 {
            [62, 46, 34]
        } else {
            [32, 24, 20]
        };
        painter.rect_filled(Rect::from_min_size(min, size), 0.0, widgets::color(tint));
    }
    painter.rect_filled(
        Rect::from_min_size(bar.min, Vec2::new(bar.width(), 4.0)),
        0.0,
        widgets::color([122, 88, 58]),
    );
    painter.rect_filled(
        Rect::from_min_size(bar.min + Vec2::Y * 4.0, Vec2::new(bar.width(), 3.0)),
        0.0,
        widgets::color(palette::BLACK),
    );
}

/// A recessed iron block with a rivet in each corner, holding one readout.
fn block(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 0.0, widgets::color(palette::IRON));
    widgets::bevel(
        painter,
        rect,
        widgets::color(palette::BLACK),
        widgets::color([122, 88, 58]),
        3.0,
    );
    let inner = rect.shrink(6.0);
    for corner in [
        inner.left_top(),
        inner.right_top(),
        inner.left_bottom(),
        inner.right_bottom(),
    ] {
        painter.rect_filled(
            Rect::from_center_size(corner, Vec2::splat(5.0)),
            0.0,
            widgets::color(palette::SLATE_DARK),
        );
        painter.rect_filled(
            Rect::from_min_size(corner - Vec2::splat(2.0), Vec2::splat(2.0)),
            0.0,
            widgets::color(palette::SLATE_LIGHT),
        );
    }
}

/// A weapon's silhouette; `+` takes the trim colour.
pub(super) fn icon(frame: Frame) -> [&'static str; 6] {
    match frame {
        Frame::Stub => [
            "................",
            "....+...........",
            "..##########....",
            ".#########......",
            ".##+.#..........",
            "###.............",
        ],
        Frame::Riveter => [
            "....++++........",
            "....++++........",
            ".##############.",
            "##############..",
            ".###..##........",
            "###.............",
        ],
        Frame::Boiler => [
            "................",
            "################",
            "############....",
            "######++++++....",
            "###...++++......",
            "##..............",
        ],
        Frame::Lance => [
            "................",
            "...+..+..+..+...",
            "################",
            "##++#++#++#++#..",
            "####..##........",
            "###.............",
        ],
        Frame::Spiker => [
            "................",
            "..######++++++++",
            "########........",
            "..######++++++++",
            "###.##..........",
            "##..............",
        ],
        Frame::Mortar => [
            "..........####..",
            "........######++",
            "....##########++",
            "..##########++++",
            "###...######....",
            "##..............",
        ],
        Frame::Ripsaw => [
            "..........+..+..",
            "...........####.",
            "##########+####+",
            "############.##.",
            "###.##.....+..+.",
            "##..............",
        ],
        Frame::ArcCoil => [
            ".......+.....+..",
            "...#.#.#.#..+...",
            "###########+++++",
            "###########...+.",
            "###.##.#.#...+..",
            "##..............",
        ],
        Frame::Harpoon => [
            ".............+..",
            "#+#+#+#+#+#++++.",
            "############+++.",
            "#####........+..",
            "###+##..........",
            "##.++...........",
        ],
        Frame::Ram => [
            "...........####.",
            "..########.####.",
            "##########+####+",
            "..########.####.",
            "###.##.....####.",
            "##..............",
        ],
        Frame::Furnace => [
            ".............+..",
            "..............++",
            "##########++++++",
            "############..++",
            "###++++##....+..",
            "##.++++.........",
        ],
        Frame::Lodestone => [
            "..........++++..",
            ".......#######..",
            "########+.......",
            "########+.......",
            "###....#######..",
            "##........++++..",
        ],
        Frame::Limpet => [
            "....++..++......",
            "....##..##......",
            "..##########....",
            "############+...",
            "###.##..........",
            "##..............",
        ],
        Frame::Toll => [
            ".............##.",
            "..........#####.",
            "######++#######.",
            "######++#######.",
            "###.##....#####.",
            "##...........##.",
        ],
        Frame::Choir => [
            "......#########.",
            "......#.+..+..#.",
            "#######.++.++.#.",
            "#######.......#.",
            "###.##.#######..",
            "##..............",
        ],
        Frame::Twinspit => [
            "..##########+...",
            "..##............",
            "############+...",
            "######..........",
            "###.##..........",
            "##..............",
        ],
        Frame::Flare => [
            "................",
            "....#######++...",
            "...########++...",
            "######..........",
            "###.##..........",
            "##..............",
        ],
        Frame::Coachlock => [
            "..#...#...#.....",
            "################",
            "################",
            "######..........",
            "###.###.........",
            "##..............",
        ],
        Frame::Punch => [
            "......########..",
            "......#.....+...",
            "########....+...",
            "########+++++...",
            "###.##..........",
            "##..............",
        ],
        Frame::Thresher => [
            "....##+++++++++.",
            "#########.......",
            "########+++++++.",
            "#########.......",
            "###.##+++++++++.",
            "##....++........",
        ],
        Frame::Drill => [
            "......##........",
            "########++......",
            "##########++++..",
            "########++......",
            "###.####........",
            "##..............",
        ],
        Frame::Doorknocker => [
            ".......##.......",
            "##############..",
            "##############++",
            "##############++",
            "###.##..........",
            "##..............",
        ],
        Frame::Fan => [
            "..........###++.",
            "..........###++.",
            "#############++.",
            "#############++.",
            "###.##....###++.",
            "##........###++.",
        ],
        Frame::Bellows => [
            ".#.#.#..........",
            ".#####.....++...",
            "###########++...",
            "########...++...",
            "###.##..........",
            "##..............",
        ],
        Frame::Hopper => [
            "...#+#+#........",
            "...######.......",
            "############+...",
            "##########......",
            "###.##..........",
            "##..............",
        ],
        Frame::Longnail => [
            "....#...#...#...",
            "################",
            "######++++++++++",
            "################",
            "###.##..........",
            "##..............",
        ],
        Frame::Arbalest => [
            ".........##.....",
            "...........##...",
            "#########++++###",
            "########...##...",
            "###.##...##.....",
            "##..............",
        ],
        Frame::Prism => [
            "...........+....",
            "......####+++...",
            "#########+++++..",
            "#########.+++...",
            "###.##.....+....",
            "##..............",
        ],
        Frame::Stovepipe => [
            "..#############.",
            "..#############+",
            "..#############+",
            "#####.##........",
            "###.##..........",
            "##..............",
        ],
        Frame::Anvil => [
            "....############",
            "......########..",
            "########..##....",
            "##############..",
            "###.##..........",
            "##..............",
        ],
        Frame::Crucible => [
            "..........####..",
            "........#+++++#.",
            "#########+++++++",
            "#########+++++++",
            "###.##..#+++++#.",
            "##........####..",
        ],
    }
}

/// A shield for plating or a cross for health.
fn emblem(painter: &Painter, centre: Pos2, shield: bool, tint: Color32) {
    if shield {
        let points = [
            (-8.0, -9.0),
            (8.0, -9.0),
            (8.0, 1.0),
            (0.0, 10.0),
            (-8.0, 1.0),
        ];
        painter.add(Shape::convex_polygon(
            points.map(|(x, y)| centre + Vec2::new(x, y)).to_vec(),
            tint,
            Stroke::new(2.0, widgets::color(palette::BLACK)),
        ));
    } else {
        for size in [Vec2::new(18.0, 6.0), Vec2::new(6.0, 18.0)] {
            painter.rect_filled(Rect::from_center_size(centre, size), 0.0, tint);
        }
    }
}

/// Plating directly above health. Plating is deliberately never numbered.
fn survivability(painter: &Painter, bar: Rect, player: &Player, feedback: &Feedback) {
    let vitals = player.vitals;
    let copper = if feedback.ready > 0.0 || vitals.regenerating {
        widgets::color(palette::BONE)
    } else {
        widgets::color(palette::COPPER)
    };
    let health = if feedback.heal > 0.55 {
        widgets::color(palette::SULFUR)
    } else if vitals.health <= pt::HEALTH * 0.3 {
        widgets::color(palette::BLOOD)
    } else {
        widgets::color([214, 152, 72])
    };
    let middle = bar.center().x;
    let gauges = middle - 420.0;
    block(
        painter,
        Rect::from_min_max(
            Pos2::new(gauges - 28.0, bar.top() + 12.0),
            Pos2::new(middle - 48.0, bar.bottom() - 6.0),
        ),
    );
    for (label, y, tint) in [("PLATING", 16.0, copper), ("HEALTH", 45.0, health)] {
        widgets::text(
            painter,
            Pos2::new(gauges + 20.0, bar.top() + y),
            Align2::LEFT_TOP,
            13.0,
            tint,
            label,
        );
    }
    emblem(painter, Pos2::new(gauges, bar.top() + 32.0), true, copper);
    emblem(painter, Pos2::new(gauges, bar.top() + 66.0), false, health);
    widgets::gauge(
        painter,
        Rect::from_min_size(
            Pos2::new(gauges + 20.0, bar.top() + 30.0),
            Vec2::new(200.0, 11.0),
        ),
        10,
        vitals.plating / player.vitals.capacity,
        copper,
    );
    widgets::gauge(
        painter,
        Rect::from_min_size(
            Pos2::new(gauges + 20.0, bar.top() + 57.0),
            Vec2::new(200.0, 19.0),
        ),
        20,
        vitals.health / pt::HEALTH,
        health,
    );
    let number = Pos2::new(middle - 58.0, bar.center().y + 8.0);
    widgets::text(
        painter,
        number,
        Align2::RIGHT_CENTER,
        56.0,
        health,
        format!("{:.0}", vitals.health.ceil()),
    );
    if feedback.heal > 0.0 && feedback.healed >= 0.5 {
        widgets::text(
            painter,
            number - Vec2::Y * (52.0 + (0.8 - feedback.heal) * 20.0),
            Align2::RIGHT_CENTER,
            22.0,
            widgets::faded(palette::SULFUR, feedback.heal * 2.0),
            format!("+{:.0}", feedback.healed),
        );
    }
}

/// The face in the middle of the bar.
fn portrait(
    painter: &Painter,
    bar: Rect,
    time: f32,
    player: &Player,
    feel: &Feel,
    feedback: &Feedback,
) {
    let frame = Rect::from_center_size(bar.center() + Vec2::Y * 3.0, Vec2::splat(80.0));
    let fraction = player.vitals.health / pt::HEALTH;
    let mood = face::Mood {
        wounds: match fraction {
            f if f > 0.75 => 0,
            f if f > 0.5 => 1,
            f if f > 0.25 => 2,
            _ => 3,
        },
        hurt: feedback.health > 0.0 || feedback.plating > 0.1,
        grinning: feel.kill > 0.0,
        // The eyes wander while nothing is happening.
        gaze: [0, 0, -1, 0, 1, 0][(time / 0.9) as usize % 6],
    };
    face::draw(painter, frame.shrink(4.0), mood);
    widgets::bevel(
        painter,
        frame.shrink(2.0),
        widgets::color(palette::BLACK),
        widgets::color([122, 88, 58]),
        4.0,
    );
}

/// The weapon slots and grenade status.
fn arsenal(painter: &Painter, bar: Rect, arsenal: &Arsenal) {
    let start = Pos2::new(bar.center().x + 52.0, bar.top() + 18.0);
    for (i, gun) in arsenal.guns.iter().enumerate() {
        let active = arsenal.current == i;
        let slot = Rect::from_min_size(
            start + Vec2::new(i as f32 * 76.0, 0.0),
            Vec2::new(72.0, 56.0),
        );
        painter.rect_filled(slot, 0.0, widgets::color(palette::BLACK));
        let edge = widgets::color(if active {
            palette::SULFUR
        } else {
            palette::SLATE_DARK
        });
        widgets::bevel(painter, slot, edge, edge, 2.0);
        let tint = widgets::color(if active {
            palette::BONE
        } else {
            palette::SLATE
        });
        let trim = widgets::color(if active {
            palette::SULFUR
        } else {
            palette::SLATE_DARK
        });
        let number = if active {
            format!("{}*", i + 1)
        } else {
            format!("{}", i + 1)
        };
        widgets::text(
            painter,
            slot.left_top() + Vec2::new(7.0, 6.0),
            Align2::LEFT_TOP,
            14.0,
            tint,
            number,
        );
        // An empty slot shows only its number.
        let Some(gun) = gun else { continue };
        for (y, row) in (0u8..).zip(icon(gun.frame)) {
            for (x, letter) in (0u8..).zip(row.chars()) {
                if letter == '.' {
                    continue;
                }
                let at = slot.left_top()
                    + Vec2::new(22.0, 10.0)
                    + Vec2::new(f32::from(x), f32::from(y)) * 3.0;
                painter.rect_filled(
                    Rect::from_min_size(at, Vec2::splat(3.5)),
                    0.0,
                    if letter == '+' { trim } else { tint },
                );
            }
        }
        let charging = gun.frame == Frame::Crucible && arsenal.crucible < CRUCIBLE_CHARGE;
        let caption = if charging {
            format!("{} TO GO", CRUCIBLE_CHARGE - arsenal.crucible)
        } else if gun.frame == Frame::Hopper && arsenal.chunks > 0 {
            format!("{} LOADED", arsenal.chunks)
        } else {
            gun.frame.spec().name.to_string()
        };
        // Long names take two rows, to stay inside the slot.
        let rows = widgets::wrap(&caption, 9);
        let first = if rows.len() > 1 { 39.0 } else { 43.0 };
        for (line, row) in rows.iter().enumerate() {
            widgets::text(
                painter,
                slot.center_top() + Vec2::Y * (first + line as f32 * 10.0),
                Align2::CENTER_CENTER,
                8.0,
                tint,
                row,
            );
        }
        // Heat of the rotary pair, or the drive held in the Longnail.
        let build = match gun.frame {
            Frame::Thresher | Frame::Drill => arsenal.heat,
            Frame::Longnail if active => arsenal.pressure / 1.2,
            _ => 0.0,
        };
        if build > 0.0 {
            painter.rect_filled(
                Rect::from_min_size(slot.left_top(), Vec2::new(slot.width() * build, 3.0)),
                0.0,
                widgets::color(if build >= 1.0 {
                    palette::BLOOD
                } else {
                    palette::SULFUR
                }),
            );
        }
        // Recovery of the weapon, shown as a shrinking strip.
        let cooldown = gun.cooldown();
        let remaining = (arsenal.cooldowns[i] / cooldown).clamp(0.0, 1.0);
        if remaining > 0.0 && cooldown > 0.4 {
            painter.rect_filled(
                Rect::from_min_size(slot.left_bottom(), Vec2::new(slot.width() * remaining, 3.0)),
                0.0,
                widgets::color(palette::OCHRE),
            );
        }
    }
    let centre = Pos2::new(start.x + 358.0, bar.center().y + 3.0);
    block(
        painter,
        Rect::from_center_size(centre, Vec2::new(96.0, 68.0)),
    );
    let ready = arsenal.grenade <= 0.0 && arsenal.nade.is_some();
    let tint = widgets::color(if ready {
        palette::SULFUR
    } else {
        palette::SLATE
    });
    let rows = widgets::wrap(arsenal.nade.map_or("NO GRENADE", |n| n.name()), 11);
    let first = if rows.len() > 1 { -22.0 } else { -14.0 };
    for (line, row) in rows.iter().enumerate() {
        widgets::text(
            painter,
            centre + Vec2::Y * (first + line as f32 * 13.0),
            Align2::CENTER_CENTER,
            13.0,
            tint,
            row,
        );
    }
    let status = if arsenal.nade.is_none() {
        "-".to_string()
    } else if ready {
        "READY".to_string()
    } else {
        format!("{:.1}", arsenal.grenade)
    };
    widgets::text(
        painter,
        centre + Vec2::Y * 12.0,
        Align2::CENTER_CENTER,
        20.0,
        tint,
        status,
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

/// Diagonal ticks that confirm a hit, red and wider for a kill.
fn hit_marks(painter: &Painter, center: Pos2, feel: &Feel) {
    let (timer, tint, gap, width) = if feel.kill > 0.0 {
        (feel.kill, palette::BLOOD, 11.0, 4.0)
    } else {
        (feel.hit, palette::BONE, 8.0, 2.0)
    };
    if timer <= 0.0 {
        return;
    }
    let ink = widgets::faded(tint, timer * 10.0);
    for dir in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let dir = Vec2::new(dir.0, dir.1);
        painter.line_segment(
            [center + dir * gap, center + dir * (gap + 7.0)],
            Stroke::new(width, ink),
        );
    }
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
        // The left side, under the notices: the map has the right.
        Pos2::new(full.left() + 24.0, full.top() + 200.0),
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
