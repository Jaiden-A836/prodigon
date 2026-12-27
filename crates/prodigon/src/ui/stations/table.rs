//! The mission table: a painted war map with a pin for every mission on offer,
//! and the orders for the one that is picked.

use bevy_egui::egui::{
    Align2, Color32, CursorIcon, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
};
use prodigon_sim::{campaign::Offer, mission::Objective, region::Region};

use crate::{
    audio::synth::Sfx,
    campaign::Campaign,
    palette::{self, Rgb},
    ui::{UiSounds, hud, widgets},
};

/// The painted board.
const BOARD: Vec2 = Vec2::new(720.0, 530.0);
/// The sheet of orders beside it.
const SHEET: Vec2 = Vec2::new(410.0, 530.0);
const HIDE: Rgb = [92, 70, 48];
const INK: Rgb = [40, 28, 20];

/// Where each region lies on the board, from its top left corner.
fn ground(region: Region) -> Vec2 {
    match region {
        Region::Foundry => Vec2::new(170.0, 135.0),
        Region::Pumpworks => Vec2::new(550.0, 130.0),
        Region::ColdStore => Vec2::new(165.0, 385.0),
        Region::Undercroft => Vec2::new(555.0, 390.0),
    }
}

fn tint(region: Region) -> Rgb {
    match region {
        Region::Foundry => [150, 82, 40],
        Region::Pumpworks => [86, 104, 62],
        Region::ColdStore => [92, 112, 132],
        Region::Undercroft => [108, 62, 66],
    }
}

/// Where every offer is pinned. A second mission in a region sits to one side.
fn pins(offers: &[Offer]) -> Vec<Vec2> {
    let mut at = Vec::with_capacity(offers.len());
    let mut seen: Vec<Region> = Vec::new();
    for offer in offers {
        let region = offer.config.region;
        let nth = seen.iter().filter(|&&r| r == region).count();
        seen.push(region);
        let aside = [Vec2::ZERO, Vec2::new(94.0, 34.0), Vec2::new(-94.0, 34.0)];
        at.push(ground(region) + aside[nth.min(2)]);
    }
    at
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

/// The board, its roads and its pins. Returns the pin clicked.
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
    let home = face.center();
    for region in Region::ALL {
        let site = at + ground(region);
        painter.rect_filled(
            Rect::from_center_size(site, Vec2::new(250.0, 190.0)),
            0.0,
            widgets::faded(tint(region), 0.28),
        );
        // A road of dashes from the Bastion.
        let way = site - home;
        let steps = (way.length() / 18.0) as usize;
        for i in 2..steps {
            let t = i as f32 / steps as f32;
            line(
                &painter,
                home + way * t,
                home + way * (t + 0.5 / steps as f32),
                4.0,
                INK,
            );
        }
        landmark(&painter, region, site);
        widgets::text(
            &painter,
            site + Vec2::new(0.0, -96.0),
            Align2::CENTER_CENTER,
            17.0,
            widgets::color(palette::PARCHMENT),
            region.name(),
        );
    }
    diamond(&painter, home, 34.0, palette::STONE, palette::BRONZE, 4.0);
    diamond(
        &painter,
        home,
        16.0,
        palette::STONE_DARK,
        palette::GOLD,
        2.0,
    );
    widgets::text(
        &painter,
        home + Vec2::new(0.0, 46.0),
        Align2::CENTER_CENTER,
        14.0,
        widgets::color(palette::BONE),
        "THE BASTION",
    );

    let pulse = ((ui.input(|i| i.time) * 4.0).sin() * 0.5 + 0.5) as f32;
    let mut picked = None;
    for (i, (offer, spot)) in campaign
        .offers
        .iter()
        .zip(pins(&campaign.offers))
        .enumerate()
    {
        let pin = at + spot + Vec2::new(0.0, 14.0);
        let boss = offer.config.objective == Objective::Boss;
        // A boss stands below its region so that both can be picked.
        let pin = if boss {
            pin + Vec2::new(0.0, 56.0)
        } else {
            pin
        };
        let hit = Rect::from_center_size(pin + Vec2::Y * 12.0, Vec2::new(90.0, 66.0));
        let id = ui.id().with(("pin", i));
        let response = ui.interact(hit, id, Sense::click());
        let hovered = response.hovered();
        if hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if response.clicked() {
            picked = Some(i);
        }
        let chosen = campaign.chosen == i;
        let size = if boss { 24.0 } else { 17.0 };
        if chosen {
            let ring = size + 8.0 + pulse * 5.0;
            diamond(&painter, pin, ring, HIDE, palette::SULFUR, 2.0);
        }
        let fill = if boss {
            [128, 34, 26]
        } else {
            tint(offer.config.region)
        };
        let edge = if chosen || hovered {
            palette::SULFUR
        } else {
            INK
        };
        diamond(&painter, pin, size, fill, edge, 3.0);
        let cell = if boss { 3.0 } else { 2.0 };
        stamp(
            &painter,
            pin,
            mark(offer.config.objective),
            cell,
            widgets::color(palette::BONE),
        );
        widgets::text(
            &painter,
            pin + Vec2::new(0.0, size + 12.0),
            Align2::CENTER_CENTER,
            14.0,
            widgets::color(if chosen {
                palette::SULFUR
            } else {
                palette::BONE
            }),
            offer.config.objective.name(),
        );
        for pip in 0..offer.config.danger {
            let x = (pip as f32 - (offer.config.danger - 1) as f32 / 2.0) * 9.0;
            let dot = pin + Vec2::new(x - 3.0, size + 22.0);
            block(&painter, dot, Vec2::splat(6.0), palette::BLOOD);
        }
    }
    picked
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
fn sheet(painter: &Painter, at: Pos2, offer: &Offer) {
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
    text(left, 26.0, palette::BONE, config.region.name());
    text(
        left + Vec2::Y * 34.0,
        18.0,
        palette::SULFUR,
        config.objective.name(),
    );
    let mut next = wrapped(
        painter,
        left + Vec2::Y * 80.0,
        15.0,
        palette::PARCHMENT,
        config.objective.brief(),
        40,
    );
    widgets::rule(painter, next, width);

    next.y += 24.0;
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
    next.y += 34.0;
    text(next, 14.0, palette::BRONZE, "PAYS");
    text(
        next + Vec2::X * 96.0,
        16.0,
        palette::SULFUR,
        &format!("{} SCRAP", offer.scrap),
    );
    next.y += 30.0;
    if let Some(mutator) = config.mutator {
        text(next, 14.0, palette::BRONZE, "BEWARE");
        text(next + Vec2::X * 96.0, 16.0, palette::BLOOD, mutator.name());
        next.y += 30.0;
    }
    if let Some(contract) = config.contract {
        text(next, 14.0, palette::BRONZE, "BONUS");
        next = wrapped(
            painter,
            next + Vec2::X * 96.0,
            14.0,
            palette::PARCHMENT,
            contract.brief(),
            30,
        ) - Vec2::new(96.0, -8.0);
    }
    widgets::rule(painter, next, width);

    next.y += 24.0;
    text(next, 14.0, palette::BRONZE, "WIN IT AND TAKE HOME");
    let crate_rect = Rect::from_min_size(next + Vec2::new(0.0, 16.0), Vec2::new(width, 96.0));
    painter.rect_filled(crate_rect, 0.0, widgets::color(palette::BLACK));
    widgets::bevel(
        painter,
        crate_rect,
        widgets::color(palette::STONE_DARK),
        widgets::color(palette::STONE_LIGHT),
        2.0,
    );
    let middle = crate_rect.center();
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
        None => {
            for i in 0..3 {
                let spot = middle + Vec2::new(-92.0 + i as f32 * 74.0, -38.0);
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
        "MARKED. RIDE THE LIFT TO SET OUT.",
    );
}

/// The whole table, from the corner the panel's contents start at.
pub(super) fn table(ui: &mut Ui, at: Pos2, campaign: &mut Campaign, sounds: &mut UiSounds) {
    if let Some(picked) = board(ui, at, campaign)
        && campaign.chosen != picked
    {
        campaign.chosen = picked;
        sounds.0.push(Sfx::Click);
    }
    if let Some(offer) = campaign.offers.get(campaign.chosen) {
        sheet(ui.painter(), at + Vec2::X * (BOARD.x + 34.0), offer);
    }
}
