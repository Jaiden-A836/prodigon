//! The workbench: what a weapon on the wall measures, and the parts on it.

use bevy_egui::egui::{Pos2, Rect, Ui, Vec2};
use prodigon_sim::{
    campaign::Profile,
    weapons::{Gun, Rarity, Slot, Stat},
};

use super::{PAGE, View, button, label, pages};
use crate::{palette, ui::UiSounds, ui::widgets};

/// Loose parts listed on one page of the shelf.
const SHELF: usize = 4;

/// The muted colour of a grade.
pub(super) fn tint(rarity: Rarity) -> palette::Rgb {
    match rarity {
        Rarity::Trash => palette::STONE,
        Rarity::Common => palette::PARCHMENT,
        Rarity::Uncommon => palette::OCHRE,
        Rarity::Rare => palette::SLATE_LIGHT,
        Rarity::Epic => palette::COPPER,
        Rarity::Legendary => palette::GOLD,
        Rarity::Mythical => palette::SULFUR,
    }
}

/// One pip for each grade reached, so that colour is never the only sign.
pub(super) fn pips(ui: &Ui, at: Pos2, rarity: Rarity) {
    for i in 0..=rarity as u32 {
        let pip = Rect::from_min_size(at + Vec2::X * (i as f32 * 9.0), Vec2::splat(6.0));
        ui.painter()
            .rect_filled(pip, 0.0, widgets::color(tint(rarity)));
    }
}

/// The six measures as labelled bars.
fn bars(ui: &Ui, at: Pos2, gun: &Gun) {
    for (i, (stat, value)) in Stat::ALL.into_iter().zip(gun.bars()).enumerate() {
        let top = at + Vec2::Y * (i as f32 * 20.0);
        label(
            ui,
            top + Vec2::Y * 6.0,
            13.0,
            palette::PARCHMENT,
            stat.name(),
        );
        let rect = Rect::from_min_size(top + Vec2::X * 110.0, Vec2::new(220.0, 12.0));
        let colour = if gun.flaw() == Some(stat) {
            palette::BLOOD
        } else {
            tint(gun.rarity)
        };
        widgets::gauge(ui.painter(), rect, 20, value, widgets::color(colour));
    }
}

/// The workbench, for changing parts and raising a weapon's grade.
pub(super) fn workbench(
    ui: &mut Ui,
    at: Pos2,
    profile: &mut Profile,
    view: &mut View,
    sounds: &mut UiSounds,
) {
    if profile.armory.is_empty() {
        let note = "NOTHING ON THE WALL TO WORK ON";
        label(ui, at, 14.0, palette::PARCHMENT, note);
        return;
    }
    let count = profile.armory.len();
    pages(ui, at, count, PAGE, &mut view.page, sounds);
    view.bench = view.bench.min(profile.armory.len() - 1);
    let listed = profile.armory.iter().enumerate().skip(view.page * PAGE);
    for (row, (rack, gun)) in listed.take(PAGE).enumerate() {
        let top = at + Vec2::Y * (40.0 + row as f32 * 46.0);
        let size = Vec2::new(330.0, 34.0);
        let name = widgets::clip(&gun.name(), 34);
        if button(ui, top, size, &name, view.bench == rack, sounds) {
            view.bench = rack;
            view.shelf = 0;
        }
        pips(ui, top + Vec2::new(8.0, 35.0), gun.rarity);
    }

    let right = at + Vec2::X * 360.0;
    let gun = profile.armory[view.bench];
    label(ui, right, 17.0, tint(gun.rarity), gun.name());
    let grade = format!(
        "{} {}  MARK {}",
        gun.rarity.name(),
        gun.frame.spec().name,
        gun.mark
    );
    label(ui, right + Vec2::Y * 20.0, 13.0, palette::PARCHMENT, grade);
    bars(ui, right + Vec2::Y * 36.0, &gun);
    if let Some(price) = Profile::raise_price(&gun) {
        let top = right + Vec2::new(350.0, 36.0);
        let text = format!("RAISE GRADE - {price}");
        if button(ui, top, Vec2::new(180.0, 30.0), &text, false, sounds) {
            profile.raise(view.bench);
        }
    }

    let head = right + Vec2::Y * 170.0;
    if gun.named.is_some() {
        label(
            ui,
            head,
            13.0,
            palette::GOLD,
            "NAMED GUNS ARE LEFT AS THEY ARE",
        );
        for (i, power) in gun.powers().enumerate() {
            let line = format!("{}: {}", power.name(), power.note());
            let below = head + Vec2::Y * (26.0 + i as f32 * 22.0);
            label(ui, below, 14.0, palette::SULFUR, line);
        }
        return;
    }
    let count = format!("PARTS {}/{}", gun.fitted(), gun.rarity.capacity());
    label(ui, head, 14.0, palette::SULFUR, count);
    for (i, slot) in Slot::ALL.into_iter().enumerate() {
        let top = head + Vec2::new((i % 3) as f32 * 182.0, 14.0 + (i / 3) as f32 * 38.0);
        let name = gun.part(slot).map_or(slot.name(), |p| p.name());
        let text = if gun.part(slot).is_some() {
            name.to_string()
        } else {
            format!("- {name} -")
        };
        if button(
            ui,
            top,
            Vec2::new(176.0, 32.0),
            &text,
            view.slot == slot,
            sounds,
        ) {
            view.slot = slot;
            view.shelf = 0;
        }
    }

    let shelf = head + Vec2::Y * 100.0;
    let title = format!("{} ON THE SHELF", view.slot.name());
    label(ui, shelf, 13.0, palette::SLATE_LIGHT, title);
    if gun.part(view.slot).is_some() {
        let top = shelf + Vec2::new(410.0, -12.0);
        if button(ui, top, Vec2::new(130.0, 26.0), "TAKE OFF", false, sounds) {
            profile.strip(view.bench, view.slot);
        }
    }
    let loose: Vec<(usize, _)> = profile
        .parts
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, p)| p.slot() == view.slot && p.fits(gun.frame))
        .collect();
    if loose.len() > SHELF {
        let over = shelf + Vec2::new(210.0, -14.0);
        pages(ui, over, loose.len(), SHELF, &mut view.shelf, sounds);
    }
    view.shelf = view.shelf.min(loose.len().saturating_sub(1) / SHELF);
    if loose.is_empty() {
        let at = shelf + Vec2::Y * 30.0;
        label(ui, at, 13.0, palette::STONE, "NONE THAT FIT");
    }
    let shown = loose.into_iter().skip(view.shelf * SHELF).take(SHELF);
    for (row, (index, piece)) in shown.enumerate() {
        let top = shelf + Vec2::Y * (16.0 + row as f32 * 32.0);
        if button(ui, top, Vec2::new(180.0, 28.0), piece.name(), false, sounds) {
            profile.fit_part(view.bench, index);
        }
        let note = widgets::wrap(piece.note(), 35);
        let first = if note.len() > 1 { 7.0 } else { 14.0 };
        for (line, words) in note.iter().enumerate() {
            let at = top + Vec2::new(188.0, first + line as f32 * 14.0);
            label(ui, at, 12.0, palette::PARCHMENT, words);
        }
        let scrap = top + Vec2::X * 490.0;
        if button(ui, scrap, Vec2::new(52.0, 28.0), "X", false, sounds) {
            profile.break_part(index);
        }
    }
}
