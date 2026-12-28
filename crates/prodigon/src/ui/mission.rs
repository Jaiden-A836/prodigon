//! What the HUD adds in the base and on a mission: the objective, the way to
//! it, a map, the boss's health and what the interact key would do.

use bevy::prelude::*;
use bevy_egui::{
    EguiContexts, EguiPrimaryContextPass,
    egui::{Align2, Order, Painter, Pos2, Rect, Shape, Stroke, Vec2},
};
use prodigon_sim::{
    arena::{Arena, RoomKind, tiles::TILE},
    base::{self, Base, Station},
    campaign::Upgrade,
    enemy::Enemy,
    events::SimEvent,
    garrison::{TALK_REACH, Vanguard},
    mission::{Mission, Objective, elite_name},
    player::Player,
    side,
};

use super::{UiSet, showing, widgets};
use crate::{
    campaign::Campaign,
    controls::Action,
    flow::{Screen, SettingsOrigin},
    palette,
    settings::Settings,
};

/// Width of the map plate.
const MAP: f32 = 200.0;
/// Metres shown from the player to the edge of the map.
const SIGHT: f32 = 26.0;
/// Width of the compass band.
const BAND: f32 = 420.0;
/// How far below the heading the optional work starts, clear of the compass
/// and what is under it.
const LIST: f32 = 104.0;
/// Height of one line of the optional work.
const LINE: f32 = 16.0;

/// The way to a station: its name and how far, set along the top of the view
/// toward where it lies, with an arrow to turn by when it is out of sight.
fn signpost(painter: &Painter, full: Rect, player: &Player, station: Station) {
    let to = (station.pos() - player.pos).xz();
    let (sin, cos) = player.yaw.sin_cos();
    let bearing = to
        .dot(bevy::math::Vec2::new(cos, -sin))
        .atan2(to.dot(bevy::math::Vec2::new(-sin, -cos)));
    let across = (bearing / 0.8).clamp(-1.0, 1.0);
    let at = Pos2::new(
        full.center().x + across * full.width() * 0.3,
        full.top() + 58.0,
    );
    let mark = if across <= -1.0 {
        format!("<  {}  {:.0}M", station.name(), to.length())
    } else if across >= 1.0 {
        format!("{}  {:.0}M  >", station.name(), to.length())
    } else {
        format!("v  {}  {:.0}M  v", station.name(), to.length())
    };
    text(painter, at, 15.0, palette::SULFUR, mark);
}

fn text(painter: &Painter, at: Pos2, size: f32, tint: palette::Rgb, content: impl ToString) {
    widgets::text(
        painter,
        at,
        Align2::CENTER_CENTER,
        size,
        widgets::color(tint),
        content,
    );
}

/// The nearest thing left to do, and how far to the side of the view it is.
fn waypoint(player: &Player, targets: &[Vec3]) -> Option<(f32, f32)> {
    let to = targets
        .iter()
        .map(|&t| (t - player.pos).xz())
        .min_by(|a, b| a.length().total_cmp(&b.length()))?;
    let ahead = (Quat::from_rotation_y(player.yaw) * Vec3::NEG_Z).xz();
    // Positive is to the right.
    Some((ahead.angle_to(to), to.length()))
}

/// A brass band of headings that turns with the view, with the objective set
/// in it.
fn compass(painter: &Painter, full: Rect, player: &Player, targets: &[Vec3]) {
    let centre = Pos2::new(full.center().x, full.top() + 56.0);
    let plate = Rect::from_center_size(centre, Vec2::new(BAND + 28.0, 34.0));
    widgets::panel(painter, plate, 0.9);
    // Degrees clockwise from north, which is toward -Z.
    let heading = (-player.yaw).to_degrees().rem_euclid(360.0);
    let across = |bearing: f32| (bearing - heading + 540.0).rem_euclid(360.0) - 180.0;
    for step in 0..24 {
        let bearing = step as f32 * 15.0;
        let off = across(bearing);
        if off.abs() > 90.0 {
            continue;
        }
        let at = centre + Vec2::X * (off / 90.0 * BAND / 2.0);
        match step {
            0 => text(painter, at, 16.0, palette::GOLD, "N"),
            6 => text(painter, at, 16.0, palette::BRONZE, "E"),
            12 => text(painter, at, 16.0, palette::BRONZE, "S"),
            18 => text(painter, at, 16.0, palette::BRONZE, "W"),
            _ => {
                let tall = if step % 3 == 0 { 7.0 } else { 3.0 };
                let tick = Rect::from_center_size(at, Vec2::new(2.0, tall));
                painter.rect_filled(tick, 0.0, widgets::color(palette::BRONZE));
            }
        }
    }
    let notch = Rect::from_center_size(centre - Vec2::Y * 13.0, Vec2::new(3.0, 6.0));
    painter.rect_filled(notch, 0.0, widgets::color(palette::BONE));
    let Some((angle, distance)) = waypoint(player, targets) else {
        return;
    };
    let along = (angle / std::f32::consts::FRAC_PI_2).clamp(-1.0, 1.0);
    let mark = centre + Vec2::new(along * BAND / 2.0, 15.0);
    diamond(painter, mark, 8.0, palette::GOLD);
    text(
        painter,
        mark + Vec2::Y * 16.0,
        12.0,
        palette::GOLD,
        format!("{distance:.0}M"),
    );
}

/// The objective's mark, on the compass and on the map.
fn diamond(painter: &Painter, at: Pos2, size: f32, tint: palette::Rgb) {
    let points = vec![
        at - Vec2::Y * size,
        at + Vec2::X * size * 0.75,
        at + Vec2::Y * size,
        at - Vec2::X * size * 0.75,
    ];
    painter.add(Shape::convex_polygon(
        points,
        widgets::color(tint),
        Stroke::new(1.0, widgets::color(palette::BLACK)),
    ));
}

/// The floor about the player, drawn as it lies and turned to the view. Rooms
/// not yet found stay dark.
fn map(
    painter: &Painter,
    full: Rect,
    mission: &Mission,
    arena: &Arena,
    player: &Player,
    keen: bool,
) {
    let corner = Pos2::new(full.right() - MAP - 20.0, full.top() + 104.0);
    let plate = Rect::from_min_size(corner, Vec2::splat(MAP));
    widgets::panel(painter, plate, 0.92);
    let face = plate.shrink(12.0);
    painter.rect_filled(face, 0.0, widgets::color(palette::BLACK));
    let pen = painter.with_clip_rect(face);
    let scale = face.width() / (SIGHT * 2.0);
    // Turned so that ahead is up.
    let turn = bevy::math::Vec2::from_angle(player.yaw);
    let spot = |p: bevy::math::Vec2| {
        let at = turn.rotate(p - player.pos.xz()) * scale;
        face.center() + Vec2::new(at.x, at.y)
    };
    let entered = |i: usize| mission.rooms_entered.get(i).copied().unwrap_or(false);
    let shown = |at: bevy::math::Vec2| {
        let at = Vec3::new(at.x, 0.0, at.y);
        match arena.rooms.iter().position(|r| r.contains(at, 0.0)) {
            Some(i) => {
                entered(i)
                    || arena.rooms[i].neighbours.iter().any(|&n| entered(n))
                    || (keen && arena.rooms[i].kind == RoomKind::Treasure)
            }
            // Passages show as they are neared.
            None => at.xz().distance(player.pos.xz()) < SIGHT * 0.7,
        }
    };
    let origin = arena.min - bevy::math::Vec2::splat(TILE);
    let tile = |x: usize, y: usize| arena.map.get(y).and_then(|row| row.get(x)).copied();
    let floor = |x: usize, y: usize| tile(x, y).is_some_and(|t| !t.full());
    let rows = arena.map.len();
    let columns = arena.map.first().map_or(0, |row| row.len());
    let range = |centre: f32, start: f32, count: usize| {
        let low = ((centre - SIGHT * 1.5 - start) / TILE).max(0.0) as usize;
        let high = ((centre + SIGHT * 1.5 - start) / TILE).max(0.0) as usize;
        low..(high + 1).min(count)
    };
    for y in range(player.pos.z, origin.y, rows) {
        for x in range(player.pos.x, origin.x, columns) {
            let low = origin + bevy::math::Vec2::new(x as f32, y as f32) * TILE;
            let middle = low + bevy::math::Vec2::splat(TILE / 2.0);
            if !floor(x, y) || !shown(middle) {
                continue;
            }
            let Some(here) = tile(x, y) else { continue };
            // Higher ground shows lighter than what is underfoot, lower darker.
            let tint = if here.slag {
                palette::RUST
            } else if !here.open() || here.floor < player.pos.y - 1.0 {
                palette::STONE_DARK
            } else if here.floor > player.pos.y + 1.0 {
                palette::STONE_LIGHT
            } else {
                palette::STONE
            };
            let ends = [
                low,
                low + bevy::math::Vec2::X * TILE,
                low + bevy::math::Vec2::splat(TILE),
                low + bevy::math::Vec2::Y * TILE,
            ];
            pen.add(Shape::convex_polygon(
                ends.map(spot).to_vec(),
                widgets::color(tint),
                Stroke::new(1.0, widgets::color(tint)),
            ));
            // A lit line wherever the floor meets a wall.
            let edges = [
                (y == 0 || !floor(x, y - 1), ends[0], ends[1]),
                (!floor(x + 1, y), ends[1], ends[2]),
                (!floor(x, y + 1), ends[2], ends[3]),
                (x == 0 || !floor(x - 1, y), ends[3], ends[0]),
            ];
            for (wall, from, to) in edges {
                if wall {
                    let line = [spot(from), spot(to)];
                    pen.line_segment(line, Stroke::new(2.0, widgets::color(palette::BRONZE)));
                }
            }
        }
    }
    for door in arena
        .doors
        .iter()
        .filter(|d| d.solid() && d.closet.is_none())
    {
        let (low, high) = (door.block.min.xz(), door.block.max.xz());
        if !shown((low + high) / 2.0) {
            continue;
        }
        let wide = high.x - low.x > high.y - low.y;
        let middle = (low + high) / 2.0;
        let half = if wide {
            bevy::math::Vec2::X * (high.x - low.x) / 2.0
        } else {
            bevy::math::Vec2::Y * (high.y - low.y) / 2.0
        };
        let tint = if door.keyed {
            palette::SULFUR
        } else if door.locked {
            palette::BLOOD
        } else {
            palette::BONE
        };
        let line = [spot(middle - half), spot(middle + half)];
        pen.line_segment(line, Stroke::new(3.0, widgets::color(tint)));
    }
    // An objective off the map waits at its rim.
    let rim = face.shrink(8.0);
    for target in mission.targets(arena) {
        diamond(&pen, rim.clamp(spot(target.xz())), 6.0, palette::GOLD);
    }
    let me = face.center();
    pen.add(Shape::convex_polygon(
        vec![
            me - Vec2::Y * 8.0,
            me + Vec2::new(5.0, 6.0),
            me + Vec2::new(-5.0, 6.0),
        ],
        widgets::color(palette::BONE),
        Stroke::new(1.0, widgets::color(palette::BLACK)),
    ));
}

fn boss_bar(painter: &Painter, full: Rect, sides: usize, enemies: &Query<&Enemy>) {
    let Some(boss) = enemies
        .iter()
        .find(|e| e.species.is_boss() && !e.dead && e.nap.is_none())
    else {
        return;
    };
    let below = 26.0 + LIST + sides as f32 * LINE + 8.0;
    let centre = Pos2::new(full.center().x, full.top() + below);
    let bar = Rect::from_center_size(centre, Vec2::new(520.0, 16.0));
    widgets::gauge(
        painter,
        bar,
        30,
        boss.health / boss.max_health.max(1.0),
        widgets::color(palette::BLOOD),
    );
    text(
        painter,
        centre + Vec2::Y * 20.0,
        16.0,
        palette::BONE,
        boss.species.spec().name,
    );
}

/// Seconds a notice stays up.
const NOTICE: f32 = 3.5;

/// The short lines that report what just happened, and what was carried when
/// they were last written.
#[derive(Default)]
struct Notices {
    /// The load the lines belong to.
    arena: Option<u64>,
    lines: Vec<(String, f32)>,
    carried: Vec<String>,
}

impl Notices {
    fn update(&mut self, dt: f32, player: &Player, events: impl Iterator<Item = SimEvent>) {
        for line in &mut self.lines {
            line.1 -= dt;
        }
        self.lines.retain(|line| line.1 > 0.0);
        let carried: Vec<String> = player
            .arsenal
            .guns
            .iter()
            .flatten()
            .map(|g| g.name())
            .collect();
        for event in events {
            let text = match event {
                SimEvent::IronFound { amount } => format!("{amount} IRON"),
                SimEvent::KeyTaken => "YOU GOT THE IRON KEY".into(),
                SimEvent::RoomSealed => "THE DOORS SLAM SHUT".into(),
                SimEvent::RoomCleared => "THE ROOM IS CLEAR".into(),
                SimEvent::ObjectiveStep => "OBJECTIVE ADVANCED".into(),
                SimEvent::SideDone { kind } => format!("DONE: {}", kind.brief()),
                SimEvent::Surprised { kind } => kind.news().into(),
                SimEvent::StageCleared => "CHECKPOINT - ON TO THE NEXT".into(),
                SimEvent::Recalled => "YOUR SUIT PULLED YOU BACK. IT CANNOT AGAIN".into(),
                SimEvent::ObjectiveComplete => "THE WAY OUT IS OPEN".into(),
                SimEvent::Raised { .. } => "SOMETHING GETS BACK UP".into(),
                _ => continue,
            };
            // Said again, a line stays up longer instead of stacking.
            match self.lines.iter_mut().find(|line| line.0 == text) {
                Some(line) => line.1 = NOTICE,
                None => self.lines.push((text, NOTICE)),
            }
        }
        self.carried = carried;
        let extra = self.lines.len().saturating_sub(4);
        self.lines.drain(..extra);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw(
    vanguards: Query<&Vanguard>,
    mut contexts: EguiContexts,
    state: Res<State<Screen>>,
    origin: Res<SettingsOrigin>,
    player: Res<Player>,
    arena: Res<Arena>,
    settings: Res<Settings>,
    campaign: Res<Campaign>,
    base: Option<Res<Base>>,
    mission: Option<Res<Mission>>,
    enemies: Query<&Enemy>,
    time: Res<Time>,
    mut events: MessageReader<SimEvent>,
    mut notices: Local<Notices>,
) -> Result {
    let screen = *state.get();
    if notices.arena.replace(arena.id) != Some(arena.id) {
        notices.lines.clear();
    }
    let dt = if screen == Screen::InGame {
        time.delta_secs()
    } else {
        0.0
    };
    notices.update(dt, &player, events.read().copied());
    if matches!(screen, Screen::MainMenu | Screen::Intro | Screen::GameOver) {
        notices.lines.clear();
    }
    let visible = [Screen::InGame, Screen::Paused]
        .into_iter()
        .any(|s| showing(screen, &origin, s));
    if !visible || (base.is_none() && mission.is_none()) {
        return Ok(());
    }
    let key = settings.bindings.label(Action::Interact);
    let ctx = contexts.ctx_mut()?;
    widgets::screen(ctx, "mission", Order::Middle, |ui, full| {
        let painter = ui.painter();
        let head = Pos2::new(full.center().x, full.top() + 26.0);
        let mut prompt = None;
        if base.is_some() {
            let goal = match campaign.picked() {
                Some(offer) => format!(
                    "NEXT: {} - {}",
                    offer.config.region.name(),
                    offer.config.title()
                ),
                None => String::new(),
            };
            let arriving = base.as_ref().is_some_and(|base| base.arrival.is_some());
            if !arriving {
                text(painter, head, 15.0, palette::BRONZE, goal);
                // Where to go next, so that a newcomer is never at a loss.
                let next = if base.as_ref().is_some_and(|b| b.gate_open) {
                    Station::Gate
                } else {
                    Station::Table
                };
                if base::in_reach(player.pos) != Some(next) {
                    signpost(painter, full, &player, next);
                }
                if let Some(station) = base::in_reach(player.pos) {
                    prompt = Some(format!("[{key}] {}", station.name()));
                } else if let Some(vanguard) = vanguards
                    .iter()
                    .find(|v| v.pos.xz().distance(player.pos.xz()) < TALK_REACH)
                {
                    prompt = Some(format!("[{key}] {}", vanguard.speaker.name()));
                }
            }
        } else if let Some(mission) = &mission {
            let objective = mission.config.objective;
            let line = if mission.complete {
                "DONE - GET TO THE GATE".to_string()
            } else {
                let label = mission.step().map_or(objective.brief(), |s| s.label);
                let part = format!("{label}  {}/{}", mission.done, mission.need());
                if mission.plan.len() > 1 {
                    format!("{}.  {part}", mission.stage + 1)
                } else {
                    part
                }
            };
            text(painter, head, 18.0, palette::SULFUR, line);
            // The optional work, under the compass.
            for (row, side) in mission.sides.iter().enumerate() {
                let at_end = side.kind.at_the_end();
                let met = side.met(mission, &player);
                let done = !at_end && met;
                let failed = at_end && !met;
                let tint = if failed {
                    palette::BLOOD
                } else if done {
                    palette::BRONZE
                } else {
                    palette::PARCHMENT
                };
                let mark = if done { "+" } else { "-" };
                let count = side.kind.need();
                let part = if failed {
                    "  FAILED".to_string()
                } else if side.kind == side::SideKind::Swift {
                    let left = (side::PAR - mission.seconds).ceil() as u32;
                    format!("  {}:{:02}", left / 60, left % 60)
                } else if count > 1 && !done {
                    format!("  {}/{count}", side.got)
                } else {
                    String::new()
                };
                let at = head + Vec2::Y * (LIST + row as f32 * LINE);
                let line = format!("{mark} {}{part}", side.kind.brief());
                text(painter, at, 11.0, tint, line);
            }
            compass(painter, full, &player, &mission.targets(&arena));
            let keen = campaign.profile.owned(Upgrade::Cartography) > 0;
            map(painter, full, mission, &arena, &player, keen);
            if let Some(label) = mission.use_label(&arena, &player) {
                prompt = Some(format!("[{key}] {label}"));
            }
            let bar = Rect::from_center_size(head + Vec2::Y * 82.0, Vec2::new(320.0, 10.0));
            if let Some(drill) = mission.drill.filter(|d| d.running && d.progress < 1.0) {
                let tint = widgets::color(palette::SULFUR);
                widgets::gauge(painter, bar, 20, drill.progress, tint);
            }
            if let Some(left) = mission.countdown {
                let at = head + Vec2::Y * 82.0;
                let clock = format!("CHARGES BLOW IN {:.0}", left.ceil());
                text(painter, at, 22.0, palette::BLOOD, clock);
            }
            // Named only while the hunt is the step in hand and it lives.
            let hunting =
                !mission.complete && objective == Objective::Hunt && mission.done < mission.need();
            if let Some(quarry) = mission.quarry.filter(|_| hunting) {
                let name = elite_name(quarry.species, quarry.traits);
                text(painter, head + Vec2::Y * 82.0, 14.0, palette::BONE, name);
            }
        }
        for (i, (line, left)) in notices.lines.iter().enumerate() {
            let at = full.min + Vec2::new(16.0, 84.0 + i as f32 * 20.0);
            let tint = widgets::faded(palette::PARCHMENT, *left);
            widgets::text(painter, at, Align2::LEFT_TOP, 15.0, tint, line);
        }
        let sides = mission.as_ref().map_or(0, |m| m.sides.len());
        boss_bar(painter, full, sides, &enemies);
        if let Some(line) = prompt {
            let at = full.center() + Vec2::new(0.0, 80.0);
            text(painter, at, 20.0, palette::BONE, line);
        }
    });
    Ok(())
}

/// Draws the base and mission readouts.
pub struct MissionHudPlugin;

impl Plugin for MissionHudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(EguiPrimaryContextPass, draw.in_set(UiSet::Screens));
    }
}
