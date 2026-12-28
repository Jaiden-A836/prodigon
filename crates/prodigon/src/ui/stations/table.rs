//! The mission table: a painted war map with a pin for every mission on offer,
//! and the orders for the one that is picked.

use bevy_egui::egui::{
    Align2, Color32, CursorIcon, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
};
use prodigon_sim::situation::SITUATIONS;
use prodigon_sim::story::{self, Ending};
use prodigon_sim::turmoil::Wager;
use prodigon_sim::{
    campaign::Offer,
    mission::Objective,
    region::Region,
    world::{self, Area, Condition, Global, REGIONS, TO_ADVANCE},
};

use crate::{
    audio::synth::Sfx,
    campaign::Campaign,
    palette::{self, Rgb},
    ui::{UiSounds, hud, widgets},
};

/// The painted board.
const BOARD: Vec2 = Vec2::new(720.0, 530.0);
/// The sheet of orders beside it.
/// Space between two notes on the orders sheet.
const GAP: f32 = 3.0;
const SHEET: Vec2 = Vec2::new(410.0, 530.0);
const HIDE: Rgb = [92, 70, 48];
const INK: Rgb = [40, 28, 20];

fn tint(region: Region) -> Rgb {
    match region {
        Region::Foundry => [150, 82, 40],
        Region::Pumpworks => [86, 104, 62],
        Region::ColdStore => [92, 112, 132],
        Region::Undercroft => [108, 62, 66],
        Region::Cathedral => [140, 112, 54],
        Region::AshFields => [104, 96, 90],
        Region::Hospital => [110, 134, 122],
    }
}

fn line(painter: &Painter, from: Pos2, to: Pos2, width: f32, colour: Rgb) {
    painter.line_segment([from, to], Stroke::new(width, widgets::color(colour)));
}

fn block(painter: &Painter, at: Pos2, size: Vec2, colour: Rgb) {
    painter.rect_filled(Rect::from_min_size(at, size), 0.0, widgets::color(colour));
}

/// The landmark painted over a region.
fn landmark(painter: &Painter, region: Region, at: Pos2) {
    let ink = INK;
    match region {
        // Stacks and their smoke.
        Region::Foundry => {
            for (x, tall) in [(-70.0, 46.0), (-46.0, 62.0), (44.0, 52.0)] {
                block(
                    painter,
                    at + Vec2::new(x, -tall - 8.0),
                    Vec2::new(14.0, tall),
                    ink,
                );
                block(
                    painter,
                    at + Vec2::new(x + 4.0, -tall - 20.0),
                    Vec2::new(12.0, 8.0),
                    INK,
                );
                block(
                    painter,
                    at + Vec2::new(x + 12.0, -tall - 30.0),
                    Vec2::new(16.0, 8.0),
                    INK,
                );
            }
            block(
                painter,
                at + Vec2::new(-78.0, -10.0),
                Vec2::new(150.0, 8.0),
                ink,
            );
        }
        // Pipes over running water.
        Region::Pumpworks => {
            for row in 0..3 {
                for i in 0..12 {
                    let x = -80.0 + i as f32 * 14.0 + row as f32 * 5.0;
                    let y = 68.0 + row as f32 * 8.0 + if i % 2 == 0 { 0.0 } else { 4.0 };
                    block(painter, at + Vec2::new(x, y), Vec2::new(10.0, 3.0), ink);
                }
            }
            block(
                painter,
                at + Vec2::new(-72.0, -60.0),
                Vec2::new(10.0, 50.0),
                ink,
            );
            block(
                painter,
                at + Vec2::new(-72.0, -60.0),
                Vec2::new(144.0, 10.0),
                ink,
            );
            block(
                painter,
                at + Vec2::new(62.0, -60.0),
                Vec2::new(10.0, 50.0),
                ink,
            );
        }
        // A rail hung with hooks.
        Region::ColdStore => {
            block(
                painter,
                at + Vec2::new(-80.0, -62.0),
                Vec2::new(160.0, 6.0),
                ink,
            );
            for i in 0..5 {
                let top = at + Vec2::new(-68.0 + i as f32 * 34.0, -56.0);
                block(painter, top, Vec2::new(3.0, 20.0), ink);
                block(
                    painter,
                    top + Vec2::new(-4.0, 20.0),
                    Vec2::new(11.0, 18.0),
                    ink,
                );
            }
        }
        // Two spires and a round window.
        Region::Cathedral => {
            for x in [-56.0, 42.0] {
                block(
                    painter,
                    at + Vec2::new(x, -52.0),
                    Vec2::new(16.0, 44.0),
                    ink,
                );
                block(
                    painter,
                    at + Vec2::new(x + 4.0, -70.0),
                    Vec2::new(8.0, 18.0),
                    ink,
                );
                block(
                    painter,
                    at + Vec2::new(x + 6.0, -82.0),
                    Vec2::new(4.0, 12.0),
                    ink,
                );
            }
            diamond(painter, at + Vec2::new(0.0, -34.0), 16.0, HIDE, ink, 4.0);
        }
        // Dead trees on rolling mounds.
        Region::AshFields => {
            for x in [-60.0, -6.0, 48.0] {
                block(painter, at + Vec2::new(x, -48.0), Vec2::new(5.0, 40.0), ink);
                block(
                    painter,
                    at + Vec2::new(x - 10.0, -40.0),
                    Vec2::new(12.0, 4.0),
                    ink,
                );
                block(
                    painter,
                    at + Vec2::new(x + 4.0, -52.0),
                    Vec2::new(12.0, 4.0),
                    ink,
                );
                block(
                    painter,
                    at + Vec2::new(x - 14.0, -8.0),
                    Vec2::new(32.0, 6.0),
                    ink,
                );
            }
        }
        // A cross over a row of cots.
        Region::Hospital => {
            block(
                painter,
                at + Vec2::new(-6.0, -62.0),
                Vec2::new(12.0, 36.0),
                ink,
            );
            block(
                painter,
                at + Vec2::new(-18.0, -50.0),
                Vec2::new(36.0, 12.0),
                ink,
            );
            for x in [-70.0, -24.0, 24.0] {
                block(painter, at + Vec2::new(x, -14.0), Vec2::new(36.0, 6.0), ink);
                block(painter, at + Vec2::new(x, -8.0), Vec2::new(4.0, 8.0), ink);
                block(
                    painter,
                    at + Vec2::new(x + 32.0, -8.0),
                    Vec2::new(4.0, 8.0),
                    ink,
                );
            }
        }
        // A row of arches.
        Region::Undercroft => {
            for i in 0..4 {
                let foot = at + Vec2::new(-74.0 + i as f32 * 40.0, -12.0);
                block(
                    painter,
                    foot + Vec2::new(0.0, -40.0),
                    Vec2::new(8.0, 40.0),
                    ink,
                );
                block(
                    painter,
                    foot + Vec2::new(8.0, -50.0),
                    Vec2::new(8.0, 10.0),
                    ink,
                );
                block(
                    painter,
                    foot + Vec2::new(16.0, -56.0),
                    Vec2::new(12.0, 8.0),
                    ink,
                );
                block(
                    painter,
                    foot + Vec2::new(28.0, -50.0),
                    Vec2::new(8.0, 10.0),
                    ink,
                );
            }
        }
    }
}

/// The mark a mission is pinned with.
fn mark(objective: Objective) -> [&'static str; 7] {
    match objective {
        // A flame.
        Objective::Relight => [
            "...#...", "..##...", "..###..", ".##.##.", "##...##", "##...##", ".#####.",
        ],
        // A burst nest.
        Objective::Purge => [
            "#..#..#", ".#.#.#.", "..###..", "###.###", "..###..", ".#.#.#.", "#..#..#",
        ],
        // A carried core.
        Objective::Retrieve => [
            "..###..", ".#...#.", "#######", "##...##", "##.#.##", "##...##", "#######",
        ],
        // A sight.
        Objective::Hunt => [
            "..###..", ".#.#.#.", "#..#..#", "###.###", "#..#..#", ".#.#.#.", "..###..",
        ],
        // A lit charge.
        Objective::Sabotage => [
            ".....##", "....#..", "..###..", ".#####.", "#######", ".#####.", "..###..",
        ],
        // A shield.
        Objective::Hold => [
            "#######", "##...##", "##.#.##", "##...##", ".##.##.", "..###..", "...#...",
        ],
        // A skull.
        Objective::Boss => [
            ".#####.", "#######", "#..#..#", "#..#..#", "###.###", ".#####.", ".#.#.#.",
        ],
    }
}

/// Paints a seven by seven mark, or a skull, about its centre.
fn stamp(painter: &Painter, centre: Pos2, rows: [&str; 7], cell: f32, colour: Color32) {
    let corner = centre - Vec2::splat(3.5 * cell);
    for (y, row) in (0u8..).zip(rows) {
        for (x, pixel) in (0u8..).zip(row.bytes()) {
            if pixel == b'#' {
                let spot = corner + Vec2::new(f32::from(x), f32::from(y)) * cell;
                painter.rect_filled(Rect::from_min_size(spot, Vec2::splat(cell)), 0.0, colour);
            }
        }
    }
}

fn diamond(painter: &Painter, at: Pos2, size: f32, fill: Rgb, edge: Rgb, width: f32) {
    let points = vec![
        at - Vec2::Y * size,
        at + Vec2::X * size,
        at + Vec2::Y * size,
        at - Vec2::X * size,
    ];
    painter.add(Shape::convex_polygon(
        points,
        widgets::color(fill),
        Stroke::new(width, widgets::color(edge)),
    ));
}

/// The width of one region's strip of the board.
const STRIP: f32 = BOARD.x / REGIONS as f32;

/// Where an area is pinned, from the board's top left corner. The way in is at
/// the bottom and the ruler at the top.
fn site(region: usize, area: &Area) -> Vec2 {
    let aside = (f32::from(area.column) - f32::from(area.width - 1) / 2.0) * 104.0;
    Vec2::new(
        STRIP * (region as f32 + 0.5) + aside,
        BOARD.y - 82.0 - f32::from(area.layer) * 98.0,
    )
}

/// The painted board and its three trees. Returns the offer clicked.
fn board(ui: &mut Ui, at: Pos2, campaign: &Campaign) -> Option<usize> {
    let painter = ui.painter().clone();
    let face = Rect::from_min_size(at, BOARD);
    painter.rect_filled(face.expand(10.0), 0.0, widgets::color([46, 30, 20]));
    widgets::bevel(
        &painter,
        face.expand(10.0),
        widgets::color([132, 94, 60]),
        widgets::color(palette::BLACK),
        4.0,
    );
    painter.rect_filled(face, 0.0, widgets::color(HIDE));
    // Blotches and creases of old hide, the same every time.
    let mut seed = 0x2f41_u32;
    let mut roll = |range: f32| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        ((seed >> 16) & 0x7fff) as f32 / 32_767.0 * range
    };
    for i in 0..520 {
        let size = Vec2::new(4.0 + roll(14.0), 3.0 + roll(6.0));
        let spot = face.min + Vec2::new(roll(BOARD.x - size.x), roll(BOARD.y - size.y));
        let shade = if i % 2 == 0 {
            Color32::from_black_alpha(26)
        } else {
            Color32::from_white_alpha(9)
        };
        painter.rect_filled(Rect::from_min_size(spot, size), 0.0, shade);
    }

    let profile = &campaign.profile;
    let write = |spot: Pos2, size: f32, colour: Rgb, words: String| {
        widgets::text(
            &painter,
            spot,
            Align2::CENTER_CENTER,
            size,
            widgets::color(colour),
            words,
        );
    };
    let pulse = ((ui.input(|i| i.time) * 4.0).sin() * 0.5 + 0.5) as f32;
    let mut picked = None;
    for (r, plan) in profile.regions().iter().enumerate() {
        let middle = at.x + STRIP * (r as f32 + 0.5);
        let strip = Rect::from_min_size(
            at + Vec2::new(STRIP * r as f32 + 5.0, 34.0),
            Vec2::new(STRIP - 10.0, BOARD.y - 62.0),
        );
        painter.rect_filled(strip, 0.0, widgets::faded(tint(plan.place), 0.22));
        landmark(&painter, plan.place, Pos2::new(middle, at.y + 250.0));
        write(
            Pos2::new(middle, at.y + 48.0),
            14.0,
            palette::PARCHMENT,
            plan.name.clone(),
        );
        let state = if plan.condition == Condition::Quiet {
            plan.place.name().to_string()
        } else {
            format!("{} - {}", plan.place.name(), plan.condition.name())
        };
        write(Pos2::new(middle, at.y + 66.0), 14.0, palette::BONE, state);
        if let Some(event) = profile.events.iter().find(|e| usize::from(e.region) == r) {
            write(
                Pos2::new(middle, at.y + 86.0),
                14.0,
                [232, 110, 80],
                format!("{}  {}", event.kind.name(), event.left),
            );
        }

        for area in &plan.areas {
            for (from, before) in plan.areas.iter().enumerate() {
                if area.from & (1 << from) != 0 {
                    let walked = profile.cleared & world::bit(r, from) != 0;
                    line(
                        &painter,
                        at + site(r, before),
                        at + site(r, area),
                        4.0,
                        if walked { palette::GOLD } else { INK },
                    );
                }
            }
        }
        for (a, area) in plan.areas.iter().enumerate() {
            let pin = at + site(r, area);
            let done = profile.cleared & world::bit(r, a) != 0;
            let offer = campaign.offers.iter().position(|o| o.area == (r, a));
            let size = if area.ruler { 24.0 } else { 17.0 };
            let Some(i) = offer else {
                // Taken, or not yet reached.
                let fill = if done { palette::BRONZE } else { INK };
                diamond(&painter, pin, size - 3.0, fill, INK, 2.0);
                if area.ruler && !done {
                    stamp(
                        &painter,
                        pin,
                        mark(Objective::Boss),
                        3.0,
                        widgets::color(palette::STONE),
                    );
                }
                continue;
            };
            let offer = &campaign.offers[i];
            let hit = Rect::from_center_size(pin + Vec2::Y * 10.0, Vec2::new(100.0, 70.0));
            let id = ui.id().with(("pin", r, a));
            let response = ui.interact(hit, id, Sense::click());
            let hovered = response.hovered();
            if hovered {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if response.clicked() {
                picked = Some(i);
            }
            let chosen = campaign.chosen == i;
            if chosen {
                let ring = size + 8.0 + pulse * 5.0;
                diamond(&painter, pin, ring, HIDE, palette::SULFUR, 2.0);
            }
            let fill = if area.ruler {
                [128, 34, 26]
            } else {
                tint(plan.place)
            };
            let edge = if chosen || hovered {
                palette::SULFUR
            } else {
                palette::BONE
            };
            diamond(&painter, pin, size, fill, edge, 3.0);
            let cell = if area.ruler { 3.0 } else { 2.0 };
            stamp(
                &painter,
                pin,
                mark(offer.config.objective),
                cell,
                widgets::color(palette::BONE),
            );
            for pip in 0..offer.config.danger {
                let x = (pip as f32 - (offer.config.danger - 1) as f32 / 2.0) * 9.0;
                let dot = pin + Vec2::new(x - 3.0, size + 6.0);
                block(&painter, dot, Vec2::splat(6.0), palette::BLOOD);
            }
            if chosen || hovered {
                write(
                    pin + Vec2::new(0.0, size + 24.0),
                    14.0,
                    palette::SULFUR,
                    offer.config.title().to_string(),
                );
            }
        }
        if world::broken(plan, r, profile.cleared) {
            write(
                Pos2::new(middle, at.y + 250.0),
                30.0,
                palette::GOLD,
                "BROKEN".to_string(),
            );
        }
    }
    write(
        Pos2::new(face.center().x, at.y + 17.0),
        14.0,
        palette::SULFUR,
        format!(
            "{}  -  RULERS BROKEN {} OF {TO_ADVANCE}",
            story::title(profile.front),
            profile.broken()
        ),
    );
    let force: Vec<&str> = profile.globals.iter().map(|g| g.name()).collect();
    write(
        Pos2::new(face.center().x, face.bottom() - 14.0),
        14.0,
        palette::BONE,
        if force.is_empty() {
            "THE BASTION".to_string()
        } else {
            force.join("  *  ")
        },
    );
    picked
}

/// The three ways the war can turn, laid over the board. Returns the one taken.
fn crossroads(ui: &mut Ui, at: Pos2, choice: &[Global]) -> Option<Global> {
    let painter = ui.painter().clone();
    let face = Rect::from_min_size(at, BOARD);
    painter.rect_filled(face, 0.0, widgets::color([22, 16, 12]));
    let write = |spot: Pos2, size: f32, colour: Rgb, words: &str| {
        widgets::text(
            &painter,
            spot,
            Align2::CENTER_CENTER,
            size,
            widgets::color(colour),
            words,
        );
    };
    write(
        Pos2::new(face.center().x, at.y + 70.0),
        24.0,
        palette::PARCHMENT,
        "THE WAR MOVES ON",
    );
    write(
        Pos2::new(face.center().x, at.y + 104.0),
        14.0,
        palette::BONE,
        "CHOOSE WHAT COMES WITH IT. IT STAYS.",
    );
    let mut taken = None;
    for (i, &global) in choice.iter().enumerate() {
        let card = Rect::from_min_size(
            at + Vec2::new(18.0 + i as f32 * 232.0, 150.0),
            Vec2::new(220.0, 250.0),
        );
        let response = ui.interact(card, ui.id().with(("global", i)), Sense::click());
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if response.clicked() {
            taken = Some(global);
        }
        painter.rect_filled(card, 0.0, widgets::color([46, 30, 20]));
        let (light, dark) = if response.hovered() {
            (palette::SULFUR, palette::BRONZE)
        } else {
            (palette::STONE_LIGHT, palette::BLACK)
        };
        widgets::bevel(
            &painter,
            card,
            widgets::color(light),
            widgets::color(dark),
            4.0,
        );
        let middle = card.center().x;
        write(
            Pos2::new(middle, card.top() + 40.0),
            19.0,
            palette::SULFUR,
            global.name(),
        );
        for (words, y, colour) in [
            (global.bane(), 104.0, [214, 92, 70]),
            (global.boon(), 178.0, [150, 190, 110]),
        ] {
            // Two short lines read better than one long one.
            let split = words
                .char_indices()
                .filter(|&(_, c)| c == ' ')
                .min_by_key(|&(i, _)| i.abs_diff(words.len() / 2))
                .map_or(words.len(), |(i, _)| i);
            let (first, second) = words.split_at(split);
            write(Pos2::new(middle, card.top() + y), 14.0, colour, first);
            write(
                Pos2::new(middle, card.top() + y + 20.0),
                14.0,
                colour,
                second.trim_start(),
            );
        }
    }
    taken
}

/// Text broken into lines no wider than so many letters. Returns where the next
/// line would go.
fn wrapped(
    painter: &Painter,
    at: Pos2,
    size: f32,
    colour: Rgb,
    text: &str,
    letters: usize,
) -> Pos2 {
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let last = lines.last_mut().expect("one line");
        if !last.is_empty() && last.len() + 1 + word.len() > letters {
            lines.push(word.into());
        } else {
            if !last.is_empty() {
                last.push(' ');
            }
            last.push_str(word);
        }
    }
    let mut next = at;
    for line in lines {
        widgets::text(
            painter,
            next,
            Align2::LEFT_CENTER,
            size,
            widgets::color(colour),
            line,
        );
        next.y += size + 6.0;
    }
    next
}

/// The orders for the mission picked.
fn sheet(painter: &Painter, at: Pos2, offer: &Offer, name: &str, marked: bool) {
    let face = Rect::from_min_size(at, SHEET);
    painter.rect_filled(face, 0.0, widgets::color([34, 28, 24]));
    painter.rect_stroke(
        face,
        0.0,
        Stroke::new(3.0, widgets::color(palette::BLACK)),
        StrokeKind::Outside,
    );
    widgets::bevel(
        painter,
        face.shrink(3.0),
        widgets::color(palette::BRONZE),
        widgets::color(palette::STONE_DARK),
        2.0,
    );
    let config = &offer.config;
    let left = at + Vec2::new(22.0, 30.0);
    let width = SHEET.x - 44.0;
    block(
        painter,
        at + Vec2::new(8.0, 8.0),
        Vec2::new(SHEET.x - 16.0, 74.0),
        tint(config.region),
    );
    let text = |spot: Pos2, size: f32, colour: Rgb, content: &str| {
        widgets::text(
            painter,
            spot,
            Align2::LEFT_CENTER,
            size,
            widgets::color(colour),
            content,
        );
    };
    text(left, 26.0, palette::BONE, name);
    let situation = config.situation.map(|i| &SITUATIONS[i]);
    let title = config.title();
    text(left + Vec2::Y * 34.0, 18.0, palette::SULFUR, title);
    // The work in order, or the single job of a ruler's gate.
    let work = situation.map_or_else(
        || config.objective.brief().to_string(),
        |s| {
            let steps = s.steps.iter().enumerate();
            let lines: Vec<String> = steps
                .map(|(i, step)| format!("{}. {}", i + 1, step.label))
                .collect();
            lines.join("\n")
        },
    );
    // A ruler's orders are what is known of how it fights.
    let work = config.ruler.map_or(work, |r| {
        format!("{}\n{}\n{}", r.trick.hint(), r.ground.hint(), r.turn.hint())
    });
    let mut next = left + Vec2::Y * 72.0;
    for line in work.lines() {
        next = wrapped(painter, next, 14.0, palette::PARCHMENT, line, 40);
    }
    widgets::rule(painter, next, width);

    next.y += 22.0;
    text(next, 14.0, palette::BRONZE, "DANGER");
    for i in 0..5 {
        let colour = if i < config.danger {
            widgets::color(palette::BLOOD)
        } else {
            widgets::color(palette::STONE_DARK)
        };
        let spot = next + Vec2::new(108.0 + i as f32 * 30.0, 0.0);
        stamp(painter, spot, mark(Objective::Boss), 3.0, colour);
    }
    next.y += 26.0;
    text(next, 14.0, palette::BRONZE, "PAYS");
    text(
        next + Vec2::X * 96.0,
        16.0,
        palette::SULFUR,
        &format!("{} IRON", offer.iron),
    );
    next.y += 24.0;
    let mut notes = Vec::new();
    if let Some(mutator) = config.mutator {
        notes.push(("BEWARE", palette::BLOOD, mutator.name().to_string()));
    }
    if let Some(event) = config.event {
        notes.push(("EVENT", palette::BLOOD, event.prize().to_string()));
    }
    if let Some(nemesis) = config.nemesis {
        let gun = nemesis.gun.frame.spec().name;
        let words = format!("{} HAS YOUR {gun}", nemesis.name());
        notes.push(("HUNTER", palette::BLOOD, words));
    }
    for (i, side) in config.sides.iter().enumerate() {
        let head = if i == 0 { "ALSO" } else { "" };
        notes.push((head, palette::PARCHMENT, side.brief().to_string()));
    }
    let notes: Vec<_> = notes
        .into_iter()
        .map(|(head, colour, words)| (head, colour, widgets::wrap(&words, 31)))
        .collect();
    // The reward is pinned to the foot of the sheet, and the lines above close
    // up to leave it room.
    let foot = face.bottom() - 156.0;
    let lines: usize = notes.iter().map(|n| n.2.len()).sum();
    let gaps = notes.len() as f32 * GAP;
    let pitch = ((foot - next.y - gaps) / lines.max(1) as f32).clamp(12.0, 18.0);
    for (head, colour, words) in notes {
        text(next, 14.0, palette::BRONZE, head);
        for line in words {
            text(next + Vec2::X * 96.0, 14.0, colour, &line);
            next.y += pitch;
        }
        next.y += GAP;
    }
    let next = Pos2::new(left.x, foot);
    widgets::rule(painter, next, width);

    let next = next + Vec2::Y * 22.0;
    text(next, 14.0, palette::BRONZE, "WIN IT AND TAKE HOME");
    let crate_rect = Rect::from_min_size(next + Vec2::new(0.0, 14.0), Vec2::new(width, 78.0));
    painter.rect_filled(crate_rect, 0.0, widgets::color(palette::BLACK));
    widgets::bevel(
        painter,
        crate_rect,
        widgets::color(palette::STONE_DARK),
        widgets::color(palette::STONE_LIGHT),
        2.0,
    );
    let middle = crate_rect.center();
    // The daily war and the Heart pay in no weapons.
    let prize = if offer.daily.is_some() {
        Some("NOTHING BUT YOUR TIME")
    } else if offer.heart {
        Some("THE END OF THE WAR")
    } else {
        None
    };
    let label = match offer.promised {
        Some(frame) => {
            let cell = 8.0;
            let corner = middle - Vec2::new(16.0 * cell / 2.0, 6.0 * cell / 2.0 + 12.0);
            for (y, row) in (0u8..).zip(hud::icon(frame)) {
                for (x, mark) in (0u8..).zip(row.bytes()) {
                    let colour = match mark {
                        b'#' => palette::BONE,
                        b'+' => palette::SULFUR,
                        _ => continue,
                    };
                    let spot = corner + Vec2::new(f32::from(x), f32::from(y)) * cell;
                    block(painter, spot, Vec2::splat(cell), colour);
                }
            }
            format!("THE {}", frame.spec().name)
        }
        None if prize.is_some() => String::new(),
        None => {
            for i in 0..3 {
                let spot = middle + Vec2::new(-92.0 + i as f32 * 74.0, -31.0);
                block(painter, spot, Vec2::new(36.0, 36.0), palette::STONE_DARK);
                widgets::text(
                    painter,
                    spot + Vec2::splat(18.0),
                    Align2::CENTER_CENTER,
                    22.0,
                    widgets::color(palette::SULFUR),
                    "?",
                );
            }
            "ONE OF THREE NEW WEAPONS".into()
        }
    };
    let label = prize.map_or(label, String::from);
    widgets::text(
        painter,
        Pos2::new(middle.x, crate_rect.bottom() - 16.0),
        Align2::CENTER_CENTER,
        15.0,
        widgets::color(palette::SULFUR),
        label,
    );
    text(
        Pos2::new(left.x, face.bottom() - 22.0),
        14.0,
        palette::GOLD,
        if marked {
            "THE SLIPGATE IS OPEN."
        } else {
            "PICK IT ON THE MAP TO OPEN THE GATE."
        },
    );
}

/// The curses that can be taken into the next area. Returns whether one changed.
fn wagers(ui: &mut Ui, at: Pos2, campaign: &mut Campaign) -> bool {
    let painter = ui.painter().clone();
    widgets::text(
        &painter,
        at + Vec2::Y * 13.0,
        Align2::LEFT_CENTER,
        14.0,
        widgets::color(palette::BRONZE),
        "WAGER FOR BETTER SPOILS",
    );
    let mut changed = false;
    for (i, wager) in Wager::ALL.into_iter().enumerate() {
        let rect = Rect::from_min_size(
            at + Vec2::new(220.0 + i as f32 * 168.0, 0.0),
            Vec2::new(158.0, 26.0),
        );
        let response = ui.interact(rect, ui.id().with(("wager", i)), Sense::click());
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if response.clicked() {
            campaign.profile.toggle(wager);
            campaign.refresh();
            changed = true;
        }
        let on = campaign.profile.wagers.contains(&wager);
        let fill = if on { [120, 34, 26] } else { [46, 30, 20] };
        painter.rect_filled(rect, 0.0, widgets::color(fill));
        let edge = if on || response.hovered() {
            palette::SULFUR
        } else {
            palette::STONE_DARK
        };
        widgets::bevel(
            &painter,
            rect,
            widgets::color(edge),
            widgets::color(palette::BLACK),
            2.0,
        );
        widgets::text(
            &painter,
            rect.center(),
            Align2::CENTER_CENTER,
            14.0,
            widgets::color(palette::BONE),
            wager.name(),
        );
    }
    changed
}

/// The way to the last fight of the story. Returns whether it was picked.
fn heart(ui: &mut Ui, at: Pos2, campaign: &mut Campaign) -> bool {
    let rect = Rect::from_min_size(at, Vec2::new(260.0, 36.0));
    let response = ui.interact(rect, ui.id().with("heart"), Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let painter = ui.painter();
    let on = campaign.marked && campaign.heart;
    let fill = if on { [150, 40, 30] } else { [96, 26, 22] };
    painter.rect_filled(rect, 0.0, widgets::color(fill));
    widgets::text(
        painter,
        rect.center(),
        Align2::CENTER_CENTER,
        19.0,
        widgets::color(palette::SULFUR),
        "INTO THE HEART",
    );
    if response.clicked() {
        campaign.heart = true;
        campaign.daily = false;
        campaign.marked = true;
    }
    response.clicked()
}

/// The ways the story can end, laid over the board. Returns the one taken.
fn endings(ui: &mut Ui, at: Pos2) -> Option<Ending> {
    let painter = ui.painter().clone();
    let face = Rect::from_min_size(at, BOARD);
    painter.rect_filled(face, 0.0, widgets::color([22, 16, 12]));
    let write = |spot: Pos2, size: f32, colour: Rgb, words: &str| {
        widgets::text(
            &painter,
            spot,
            Align2::CENTER_CENTER,
            size,
            widgets::color(colour),
            words,
        );
    };
    write(
        Pos2::new(face.center().x, at.y + 90.0),
        24.0,
        palette::PARCHMENT,
        "THE HEART IS STILL. WHAT NOW?",
    );
    let mut taken = None;
    for (i, ending) in Ending::ALL.into_iter().enumerate() {
        let card = Rect::from_min_size(
            at + Vec2::new(18.0 + i as f32 * 232.0, 160.0),
            Vec2::new(220.0, 180.0),
        );
        let response = ui.interact(card, ui.id().with(("ending", i)), Sense::click());
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if response.clicked() {
            taken = Some(ending);
        }
        painter.rect_filled(card, 0.0, widgets::color([46, 30, 20]));
        let middle = card.center().x;
        write(
            Pos2::new(middle, card.top() + 50.0),
            19.0,
            palette::SULFUR,
            ending.name(),
        );
        write(
            Pos2::new(middle, card.top() + 120.0),
            14.0,
            palette::BONE,
            ending.rule().name(),
        );
    }
    taken
}

/// The button for the day's own area. Returns whether it was picked.
fn daily_war(ui: &mut Ui, at: Pos2, campaign: &mut Campaign) -> bool {
    let day = crate::campaign::today();
    let rect = Rect::from_min_size(at, Vec2::new(210.0, 26.0));
    let response = ui.interact(rect, ui.id().with("daily"), Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let painter = ui.painter();
    let on = campaign.marked && campaign.daily;
    let fill = if on { [120, 34, 26] } else { [46, 30, 20] };
    painter.rect_filled(rect, 0.0, widgets::color(fill));
    let text = match campaign.profile.daily_best.filter(|b| b.0 == day) {
        Some((_, best)) => format!("DAILY WAR  {}:{:02}", best / 60, best % 60),
        None => "DAILY WAR".to_string(),
    };
    widgets::text(
        painter,
        rect.center(),
        Align2::CENTER_CENTER,
        14.0,
        widgets::color(palette::SULFUR),
        &text,
    );
    if response.clicked() {
        campaign.daily = true;
        campaign.heart = false;
        campaign.marked = true;
    }
    response.clicked()
}

/// The whole table, from the corner the panel's contents start at.
pub(super) fn table(ui: &mut Ui, at: Pos2, campaign: &mut Campaign, sounds: &mut UiSounds) {
    let choice = campaign.profile.choice();
    // Picking a mission, even the one already shown, opens the gate to it.
    if let Some(picked) = board(ui, at, campaign)
        && choice.is_none()
        && !(campaign.marked && campaign.chosen == picked && !campaign.daily && !campaign.heart)
    {
        campaign.chosen = picked;
        campaign.marked = true;
        campaign.daily = false;
        campaign.heart = false;
        sounds.0.push(Sfx::Click);
    }
    if wagers(ui, at + Vec2::Y * (BOARD.y + 18.0), campaign) {
        sounds.0.push(Sfx::Click);
    }
    if daily_war(ui, at + Vec2::new(912.0, BOARD.y + 18.0), campaign) {
        sounds.0.push(Sfx::Click);
    }
    if campaign.profile.heart_open() && heart(ui, at + Vec2::new(430.0, -58.0), campaign) {
        sounds.0.push(Sfx::Click);
    }
    if campaign.profile.heart
        && campaign.profile.ending.is_none()
        && let Some(ending) = endings(ui, at)
        && campaign.profile.conclude(ending)
    {
        campaign.marked = false;
        campaign.daily = false;
        campaign.heart = false;
        campaign.chosen = 0;
        campaign.refresh();
        sounds.0.push(Sfx::Click);
    }
    if let Some(choice) = choice
        && let Some(global) = crossroads(ui, at, &choice)
        && campaign.profile.advance(global)
    {
        campaign.marked = false;
        campaign.daily = false;
        campaign.heart = false;
        campaign.chosen = 0;
        campaign.refresh();
        sounds.0.push(Sfx::Click);
    }
    if let Some(offer) = campaign.picked() {
        // The daily war and the Heart are not areas of the current front.
        let name = if offer.daily.is_some() || offer.heart {
            offer.config.region.name().to_string()
        } else {
            campaign.profile.regions()[offer.area.0].name.clone()
        };
        sheet(
            ui.painter(),
            at + Vec2::X * (BOARD.x + 34.0),
            &offer,
            &name,
            campaign.marked,
        );
    }
}
