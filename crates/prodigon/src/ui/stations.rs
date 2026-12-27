//! The panels of the base stations and the report after a mission.

use bevy::prelude::*;
use bevy_egui::{
    EguiContexts, EguiPrimaryContextPass,
    egui::{self, Align2, Color32, Pos2, Rect, Ui, Vec2},
};
use prodigon_sim::{
    base::{Dummy, Station},
    campaign::{CARRIED, Offer, Part, Profile, Upgrade},
    enemy::{self, Enemy},
    weapons::{Core, Frame, Gun},
};

use super::{UiSet, UiSounds, widgets};
use crate::{
    campaign::{self, Campaign},
    flow::{Intent, Screen},
    palette,
};

const PANEL: Vec2 = Vec2::new(940.0, 580.0);
/// Weapons listed on one page of the wall.
const PAGE: usize = 8;

/// What a panel remembers while it is open.
#[derive(Default)]
struct View {
    page: usize,
    /// The weapon on the bench, and the part choices offered for it.
    bench: usize,
    choices: Vec<Gun>,
}

fn label(ui: &Ui, at: Pos2, size: f32, tint: palette::Rgb, content: impl ToString) {
    // Nothing smaller stays readable against the stone.
    let size = size.max(14.0);
    widgets::text(
        ui.painter(),
        at,
        Align2::LEFT_CENTER,
        size,
        widgets::color(tint),
        content,
    );
}

fn button(ui: &mut Ui, at: Pos2, size: Vec2, text: &str, on: bool, sounds: &mut UiSounds) -> bool {
    let rect = Rect::from_min_size(at, size);
    widgets::button(ui, rect, text, 14.0, on, &mut sounds.0)
}

/// The parts of a gun in a line.
fn parts(gun: &Gun) -> String {
    let mut all: Vec<&str> = Vec::new();
    all.extend(gun.barrel.map(|p| p.name()));
    all.extend(gun.action.map(|p| p.name()));
    all.extend(gun.core.filter(|&c| c != Core::Plain).map(|p| p.name()));
    if all.is_empty() {
        all.push("NO PARTS");
    }
    all.join(" / ")
}

/// Name, grade and what it does, in three rows.
fn describe(ui: &Ui, at: Pos2, gun: &Gun) {
    label(ui, at, 16.0, palette::BONE, gun.name());
    let grade = format!(
        "{} {}  MARK {}  -  {}",
        gun.quality.name(),
        gun.frame.spec().name,
        gun.mark,
        parts(gun)
    );
    label(ui, at + Vec2::Y * 18.0, 13.0, palette::PARCHMENT, grade);
    let rule = match gun.twist {
        Some(twist) => format!("{}: {}", twist.name(), twist.note()),
        None => format!(
            "{}. ALT: {}",
            gun.frame.spec().job,
            gun.frame.spec().secondary
        ),
    };
    label(ui, at + Vec2::Y * 33.0, 13.0, palette::GOLD, rule);
}

/// The title and details shown for one mission on offer.
fn offer_lines(offer: &Offer) -> (String, String) {
    let config = &offer.config;
    let title = format!("{} - {}", config.region.name(), config.objective.name());
    let mut detail = format!(
        "{}.  DANGER {}/5.  PAYS {} SCRAP",
        config.objective.brief(),
        config.danger,
        offer.scrap
    );
    if let Some(mutator) = config.mutator {
        detail.push_str("  -  ");
        detail.push_str(mutator.name());
    }
    if let Some(frame) = offer.promised {
        detail.push_str("  -  REWARD: ");
        detail.push_str(frame.spec().name);
    }
    if let Some(contract) = config.contract {
        detail.push_str(&format!("\nBONUS: {}", contract.brief()));
    }
    (title, detail)
}

/// The mission table, where the next mission is chosen.
fn table(ui: &mut Ui, at: Pos2, campaign: &mut Campaign, sounds: &mut UiSounds) {
    for (i, offer) in campaign.offers.clone().iter().enumerate() {
        let top = at + Vec2::Y * (i as f32 * 92.0);
        let (title, detail) = offer_lines(offer);
        let chosen = campaign.chosen == i;
        if button(ui, top, Vec2::new(420.0, 40.0), &title, chosen, sounds) {
            campaign.chosen = i;
        }
        label(
            ui,
            top + Vec2::new(6.0, 58.0),
            12.0,
            palette::PARCHMENT,
            detail,
        );
    }
    label(
        ui,
        at + Vec2::Y * 390.0,
        14.0,
        palette::SULFUR,
        "PICK A MISSION, ARM YOURSELF, THEN TAKE THE LIFT",
    );
}

/// The lift, which starts the chosen mission.
fn lift(
    ui: &mut Ui,
    at: Pos2,
    campaign: &Campaign,
    sounds: &mut UiSounds,
    intents: &mut MessageWriter<Intent>,
) {
    let Some(offer) = campaign.offers.get(campaign.chosen) else {
        return;
    };
    let (title, detail) = offer_lines(offer);
    label(ui, at, 22.0, palette::BONE, title);
    label(ui, at + Vec2::Y * 30.0, 13.0, palette::PARCHMENT, detail);
    label(ui, at + Vec2::Y * 74.0, 14.0, palette::SULFUR, "YOU CARRY");
    let guns = campaign.profile.arsenal().guns;
    for (i, gun) in guns.iter().flatten().enumerate() {
        describe(ui, at + Vec2::Y * (104.0 + i as f32 * 58.0), gun);
    }
    label(
        ui,
        at + Vec2::Y * 352.0,
        12.0,
        palette::COPPER,
        "DIE DOWN THERE AND EVERYTHING BUT THE PISTOL IS LOST",
    );
    let size = Vec2::new(260.0, 48.0);
    if button(ui, at + Vec2::Y * 380.0, size, "DESCEND", true, sounds) {
        intents.write(Intent::Deploy);
    }
}

/// The controls for turning through a long list.
fn pages(ui: &mut Ui, at: Pos2, count: usize, view: &mut View, sounds: &mut UiSounds) {
    let total = count.div_ceil(PAGE).max(1);
    view.page = view.page.min(total - 1);
    let size = Vec2::new(60.0, 28.0);
    if button(ui, at, size, "<", false, sounds) {
        view.page = view.page.saturating_sub(1);
    }
    label(
        ui,
        at + Vec2::new(72.0, 14.0),
        13.0,
        palette::PARCHMENT,
        format!("{}/{total}", view.page + 1),
    );
    if button(ui, at + Vec2::X * 130.0, size, ">", false, sounds) {
        view.page = (view.page + 1).min(total - 1);
    }
}

/// The armory wall, where the carried weapons are chosen from those stored.
fn armory(ui: &mut Ui, at: Pos2, profile: &mut Profile, view: &mut View, sounds: &mut UiSounds) {
    label(
        ui,
        at,
        14.0,
        palette::SULFUR,
        "CARRIED (THE PISTOL ALWAYS COMES)",
    );
    for slot in 0..CARRIED {
        let top = at + Vec2::Y * (32.0 + slot as f32 * 92.0);
        label(ui, top, 13.0, palette::SLATE, format!("SLOT {}", slot + 2));
        match profile.loadout[slot] {
            Some(gun) => {
                describe(ui, top + Vec2::Y * 18.0, &gun);
                let under = top + Vec2::Y * 62.0;
                if button(ui, under, Vec2::new(100.0, 22.0), "HANG UP", false, sounds) {
                    profile.unequip(slot);
                }
            }
            None => label(ui, top + Vec2::Y * 22.0, 13.0, palette::STONE_DARK, "EMPTY"),
        }
    }
    let right = at + Vec2::X * 450.0;
    label(
        ui,
        right,
        14.0,
        palette::SULFUR,
        format!("ON THE WALL {}/{}", profile.armory.len(), profile.racks()),
    );
    let over = right + Vec2::new(250.0, -14.0);
    pages(ui, over, profile.armory.len(), view, sounds);
    let shown: Vec<(usize, Gun)> = profile
        .armory
        .iter()
        .copied()
        .enumerate()
        .skip(view.page * PAGE)
        .take(PAGE)
        .collect();
    for (row, (rack, gun)) in shown.into_iter().enumerate() {
        let top = right + Vec2::Y * (30.0 + row as f32 * 54.0);
        label(ui, top + Vec2::Y * 6.0, 13.0, palette::BONE, gun.name());
        label(
            ui,
            top + Vec2::Y * 22.0,
            12.0,
            palette::PARCHMENT,
            format!("{} {}", gun.quality.name(), gun.frame.spec().name),
        );
        for slot in 0..CARRIED {
            let at = top + Vec2::new(290.0 + slot as f32 * 34.0, 0.0);
            let number = (slot + 2).to_string();
            if button(ui, at, Vec2::new(30.0, 28.0), &number, false, sounds) {
                profile.equip(rack, slot);
            }
        }
        let at = top + Vec2::X * 398.0;
        if button(ui, at, Vec2::new(46.0, 28.0), "X", false, sounds) {
            profile.break_up(rack);
        }
    }
    label(
        ui,
        at + Vec2::Y * 430.0,
        13.0,
        palette::SLATE,
        "2/3/4 CARRY IT.  X BREAKS IT INTO SCRAP.",
    );
}

/// The workbench, for replacing a part or breaking a weapon into scrap.
fn workbench(ui: &mut Ui, at: Pos2, profile: &mut Profile, view: &mut View, sounds: &mut UiSounds) {
    if profile.armory.is_empty() {
        label(
            ui,
            at,
            14.0,
            palette::PARCHMENT,
            "NOTHING ON THE WALL TO WORK ON",
        );
        return;
    }
    pages(ui, at, profile.armory.len(), view, sounds);
    view.bench = view.bench.min(profile.armory.len() - 1);
    let listed = profile.armory.iter().enumerate().skip(view.page * PAGE);
    for (row, (rack, gun)) in listed.take(PAGE).enumerate() {
        let top = at + Vec2::Y * (40.0 + row as f32 * 50.0);
        let size = Vec2::new(380.0, 40.0);
        if button(ui, top, size, &gun.name(), view.bench == rack, sounds) {
            view.bench = rack;
            view.choices.clear();
        }
    }
    let right = at + Vec2::X * 420.0;
    let gun = profile.armory[view.bench];
    describe(ui, right, &gun);
    if gun.named.is_some() {
        let at = right + Vec2::Y * 70.0;
        label(
            ui,
            at,
            13.0,
            palette::GOLD,
            "NAMED GUNS ARE LEFT AS THEY ARE",
        );
        return;
    }
    let price = Profile::reforge_price(&gun);
    label(
        ui,
        right + Vec2::Y * 70.0,
        13.0,
        palette::SULFUR,
        format!("REPLACE A PART FOR {price} SCRAP"),
    );
    let kinds = [
        ("BARREL", Part::Barrel),
        ("ACTION", Part::Action),
        ("CORE", Part::Core),
        ("TWIST", Part::Twist),
    ];
    for (i, (name, part)) in kinds.into_iter().enumerate() {
        let top = right + Vec2::new(i as f32 * 118.0, 90.0);
        if button(ui, top, Vec2::new(110.0, 34.0), name, false, sounds) && profile.scrap >= price {
            view.choices = profile.reforge(view.bench, part);
        }
    }
    for (i, choice) in view.choices.clone().iter().enumerate() {
        let top = right + Vec2::Y * (150.0 + i as f32 * 90.0);
        describe(ui, top, choice);
        let under = top + Vec2::Y * 46.0;
        if button(ui, under, Vec2::new(120.0, 26.0), "FIT IT", false, sounds) {
            profile.fit(view.bench, *choice);
            view.choices.clear();
        }
    }
}

/// The quartermaster, who sells plain weapons and permanent upgrades.
fn quartermaster(ui: &mut Ui, at: Pos2, profile: &mut Profile, sounds: &mut UiSounds) {
    let title = format!("PLAIN WEAPONS, {} SCRAP", Profile::PRICE);
    label(ui, at, 14.0, palette::SULFUR, title);
    let stock: Vec<Frame> = profile
        .unlocked
        .iter()
        .copied()
        .filter(|&f| f != Frame::Stub)
        .collect();
    if stock.is_empty() {
        let at = at + Vec2::Y * 30.0;
        label(ui, at, 13.0, palette::PARCHMENT, "NOTHING UNLOCKED YET");
    }
    for (i, frame) in stock.into_iter().enumerate() {
        let spec = frame.spec();
        let top = at + Vec2::new((i % 2) as f32 * 210.0, 24.0 + (i / 2) as f32 * 50.0);
        if button(ui, top, Vec2::new(200.0, 30.0), spec.name, false, sounds) {
            profile.buy(frame);
        }
        label(
            ui,
            top + Vec2::new(4.0, 40.0),
            11.0,
            palette::SLATE,
            spec.job,
        );
    }
    let right = at + Vec2::X * 450.0;
    label(ui, right, 14.0, palette::SULFUR, "IMPROVEMENTS");
    for (i, upgrade) in Upgrade::ALL.into_iter().enumerate() {
        let top = right + Vec2::Y * (20.0 + i as f32 * 52.0);
        let owned = profile.owned(upgrade);
        let text = if owned >= upgrade.levels() {
            format!("{} - DONE", upgrade.name())
        } else {
            format!("{} - {}", upgrade.name(), upgrade.cost(owned))
        };
        if button(ui, top, Vec2::new(440.0, 28.0), &text, false, sounds) {
            profile.upgrade(upgrade);
        }
        label(
            ui,
            top + Vec2::new(4.0, 39.0),
            12.0,
            palette::SLATE,
            upgrade.note(),
        );
    }
}

/// The firing range panel, for summoning monsters to practise on.
fn range(ui: &mut Ui, at: Pos2, profile: &Profile, commands: &mut Commands, sounds: &mut UiSounds) {
    label(
        ui,
        at,
        14.0,
        palette::SULFUR,
        "CALL UP ANYTHING YOU HAVE KILLED",
    );
    if profile.slain.is_empty() {
        let at = at + Vec2::Y * 30.0;
        label(ui, at, 13.0, palette::PARCHMENT, "NOTHING YET");
    }
    for (i, &species) in profile.slain.iter().enumerate() {
        let top = at + Vec2::new((i % 4) as f32 * 222.0, 28.0 + (i / 4) as f32 * 46.0);
        let size = Vec2::new(212.0, 36.0);
        if button(ui, top, size, species.spec().name, false, sounds) {
            commands.queue(move |world: &mut World| {
                let spot = Station::Range.pos() + Vec3::new(2.0, 0.0, -14.0);
                enemy::summon(world, species, 1, spot);
            });
        }
    }
    let size = Vec2::new(220.0, 40.0);
    if button(
        ui,
        at + Vec2::Y * 390.0,
        size,
        "CLEAR THE RANGE",
        false,
        sounds,
    ) {
        commands.queue(|world: &mut World| {
            let loose: Vec<Entity> = world
                .query_filtered::<Entity, (With<Enemy>, Without<Dummy>)>()
                .iter(world)
                .collect();
            for entity in loose {
                world.despawn(entity);
            }
        });
    }
}

/// The trophy hall, showing the records of the campaign.
fn trophies(ui: &Ui, at: Pos2, profile: &Profile) {
    let lines = [
        format!("MISSIONS COMPLETED: {}", profile.completed),
        format!("BOSSES BROKEN: {}", profile.bosses_beaten()),
        format!("DEATHS: {}", profile.deaths),
        format!("KILLS: {}", profile.kills),
        format!("BEST PIT SCORE: {}", profile.best_pit),
        format!(
            "WEAPON TYPES: {}/{}",
            profile.unlocked.len(),
            Frame::ALL.len()
        ),
    ];
    for (i, line) in lines.iter().enumerate() {
        label(
            ui,
            at + Vec2::Y * (i as f32 * 28.0),
            16.0,
            palette::BONE,
            line,
        );
    }
    let right = at + Vec2::X * 450.0;
    label(ui, right, 14.0, palette::SULFUR, "MONSTERS SLAIN");
    for (i, species) in profile.slain.iter().enumerate() {
        let top = right + Vec2::new((i % 2) as f32 * 220.0, 30.0 + (i / 2) as f32 * 26.0);
        let tint = if species.is_boss() {
            palette::SULFUR
        } else {
            palette::PARCHMENT
        };
        label(ui, top, 13.0, tint, species.spec().name);
    }
}

/// Draws the iron plate and its heading, and says where the contents start.
fn plate(ui: &mut Ui, full: Rect, title: &str, scrap: u32) -> Pos2 {
    ui.painter()
        .rect_filled(full, 0.0, Color32::from_black_alpha(150));
    let panel = Rect::from_center_size(full.center(), PANEL);
    widgets::panel(ui.painter(), panel, 0.97);
    let corner = panel.left_top();
    label(
        ui,
        corner + Vec2::new(30.0, 34.0),
        26.0,
        palette::BONE,
        title,
    );
    label(
        ui,
        panel.right_top() + Vec2::new(-190.0, 34.0),
        16.0,
        palette::SULFUR,
        format!("SCRAP {scrap}"),
    );
    widgets::rule(
        ui.painter(),
        corner + Vec2::new(24.0, 60.0),
        panel.width() - 48.0,
    );
    corner + Vec2::new(30.0, 86.0)
}

/// Shows the panel of whichever station is in use.
fn station(
    mut contexts: EguiContexts,
    state: Res<State<Screen>>,
    mut campaign: ResMut<Campaign>,
    mut commands: Commands,
    mut view: Local<View>,
    mut sounds: ResMut<UiSounds>,
    mut intents: MessageWriter<Intent>,
) -> Result {
    if *state.get() != Screen::Station {
        view.choices.clear();
        return Ok(());
    }
    let Some(station) = campaign.station else {
        intents.write(Intent::Back);
        return Ok(());
    };
    let ctx = contexts.ctx_mut()?;
    widgets::screen(ctx, "station", egui::Order::Middle, |ui, full| {
        let at = plate(ui, full, station.name(), campaign.profile.scrap);
        match station {
            Station::Table => table(ui, at, &mut campaign, &mut sounds),
            Station::Lift => lift(ui, at, &campaign, &mut sounds, &mut intents),
            Station::Armory => armory(ui, at, &mut campaign.profile, &mut view, &mut sounds),
            Station::Workbench => {
                workbench(ui, at, &mut campaign.profile, &mut view, &mut sounds);
            }
            Station::Quartermaster => quartermaster(ui, at, &mut campaign.profile, &mut sounds),
            Station::Range => range(ui, at, &campaign.profile, &mut commands, &mut sounds),
            Station::Pit => {
                let note = "ENDLESS WAVES. NOTHING IS WON OR LOST.";
                label(ui, at, 14.0, palette::PARCHMENT, note);
                label(
                    ui,
                    at + Vec2::Y * 30.0,
                    16.0,
                    palette::BONE,
                    format!("BEST SCORE: {}", campaign.profile.best_pit),
                );
                let size = Vec2::new(240.0, 48.0);
                if button(ui, at + Vec2::Y * 70.0, size, "DROP IN", true, &mut sounds) {
                    intents.write(Intent::Practice);
                }
            }
            Station::Trophies => trophies(ui, at, &campaign.profile),
        }
        let back = full.center() + Vec2::new(PANEL.x / 2.0 - 170.0, PANEL.y / 2.0 - 56.0);
        let size = Vec2::new(140.0, 36.0);
        if button(ui, back, size, "BACK (ESC)", false, &mut sounds) {
            intents.write(Intent::Back);
        }
    });
    Ok(())
}

/// The screen after a mission, reporting what was won or lost.
fn debrief(
    mut contexts: EguiContexts,
    state: Res<State<Screen>>,
    mut campaign: ResMut<Campaign>,
    mut sounds: ResMut<UiSounds>,
    mut intents: MessageWriter<Intent>,
) -> Result {
    if *state.get() != Screen::Debrief {
        return Ok(());
    }
    let Some(report) = campaign.debrief.clone() else {
        intents.write(Intent::Back);
        return Ok(());
    };
    let ctx = contexts.ctx_mut()?;
    widgets::screen(ctx, "debrief", egui::Order::Middle, |ui, full| {
        let at = plate(ui, full, "BACK ALIVE", campaign.profile.scrap);
        let mut line = format!("+{} SCRAP", report.scrap);
        if !report.unlocked.is_empty() {
            line.push_str("   NOW AVAILABLE:");
            for frame in &report.unlocked {
                line.push(' ');
                line.push_str(frame.spec().name);
            }
        }
        label(ui, at, 16.0, palette::SULFUR, line);
        let prompt = "TAKE ONE FOR THE WALL";
        label(ui, at + Vec2::Y * 34.0, 14.0, palette::PARCHMENT, prompt);
        for (i, gun) in report.choices.iter().enumerate() {
            let top = at + Vec2::Y * (66.0 + i as f32 * 90.0);
            describe(ui, top, gun);
            let take = top + Vec2::new(720.0, 4.0);
            if button(
                ui,
                take,
                Vec2::new(140.0, 40.0),
                "TAKE",
                i == 0,
                &mut sounds,
            ) {
                campaign::claim(&mut campaign, Some(*gun));
                intents.write(Intent::Back);
            }
        }
    });
    Ok(())
}

/// Draws the station panels and the mission report.
pub struct StationPlugin;

impl Plugin for StationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            EguiPrimaryContextPass,
            (station, debrief).in_set(UiSet::Screens),
        );
    }
}
