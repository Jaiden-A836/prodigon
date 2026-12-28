//! The panels of the base stations and the report after a mission.

use bevy::prelude::*;
use bevy_egui::{
    EguiContexts, EguiPrimaryContextPass,
    egui::{self, Align2, Color32, Pos2, Rect, Ui, Vec2},
};
use prodigon_sim::gear::Module;
use prodigon_sim::turmoil::{Post, TRAINING};
use prodigon_sim::{
    base::{Dummy, Station},
    campaign::{CARRIED, Offer, Profile, Upgrade},
    enemy::{self, Enemy},
    weapons::{Core, Frame, Gun, Melee, Nade, Slot},
};

use self::{bench::workbench, table::table};
use super::{UiSet, UiSounds, widgets};
use crate::{
    campaign::{self, Campaign},
    flow::{Intent, Screen},
    palette,
};

mod bench;
mod table;

/// The mission table wants the whole screen.
const TABLE_PANEL: Vec2 = Vec2::new(1230.0, 680.0);
const PANEL: Vec2 = Vec2::new(940.0, 580.0);
/// Weapons listed on one page of the wall.
const PAGE: usize = 8;

/// What a panel remembers while it is open.
#[derive(Default)]
struct View {
    page: usize,
    /// The weapon on the bench, and the slot being looked at.
    bench: usize,
    slot: Slot,
    /// The open tab at the quartermaster.
    stock: usize,
    /// The page of loose parts on the bench.
    shelf: usize,
    /// The weapon on the wall that one more click breaks up.
    breaking: Option<usize>,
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
    all.extend(gun.sight.map(|p| p.name()));
    all.extend(gun.stock.map(|p| p.name()));
    if all.is_empty() {
        all.push("NO PARTS");
    }
    all.join(" / ")
}

/// Name, grade, parts and what it does, in four rows no wider than `width`.
fn describe(ui: &Ui, at: Pos2, gun: &Gun, width: f32) {
    let line = |y: f32, size: f32, tint: palette::Rgb, content: String| {
        let letters = widgets::columns(width, size.max(14.0));
        let at = at + Vec2::Y * y;
        label(ui, at, size, tint, widgets::clip(&content, letters));
    };
    line(0.0, 16.0, bench::tint(gun.rarity), gun.name());
    let grade = format!(
        "{} {}  MARK {}",
        gun.rarity.name(),
        gun.frame.spec().name,
        gun.mark
    );
    line(18.0, 13.0, palette::PARCHMENT, grade);
    let rule = match gun.twist {
        Some(twist) => format!("{}: {}", twist.name(), twist.note()),
        None => format!(
            "{}. ALT: {}",
            gun.frame.spec().job,
            gun.frame.spec().secondary
        ),
    };
    line(33.0, 13.0, palette::PARCHMENT, parts(gun));
    line(48.0, 13.0, palette::GOLD, rule);
}

/// The title and details shown for one mission on offer.
fn offer_lines(offer: &Offer) -> (String, String) {
    let config = &offer.config;
    let title = format!("{} - {}", config.region.name(), config.title());
    let mut detail = format!(
        "{}.  DANGER {}/5.  PAYS {} IRON",
        config.objective.brief(),
        config.danger,
        offer.iron
    );
    if let Some(mutator) = config.mutator {
        detail.push_str("  -  ");
        detail.push_str(mutator.name());
    }
    if let Some(frame) = offer.promised {
        detail.push_str("  -  REWARD: ");
        detail.push_str(frame.spec().name);
    }
    for side in &config.sides {
        detail.push_str(&format!("\nALSO: {}", side.brief()));
    }
    (title, detail)
}

/// The lift, which starts the chosen mission.
fn lift(
    ui: &mut Ui,
    at: Pos2,
    campaign: &Campaign,
    sounds: &mut UiSounds,
    intents: &mut MessageWriter<Intent>,
) {
    if !campaign.marked {
        label(ui, at, 22.0, palette::BONE, "THE SLIPGATE IS SHUT");
        let hint = "PICK A MISSION AT THE TABLE TO OPEN IT.";
        label(ui, at + Vec2::Y * 36.0, 16.0, palette::PARCHMENT, hint);
        return;
    }
    let Some(offer) = campaign.picked() else {
        return;
    };
    let (title, _) = offer_lines(&offer);
    label(ui, at, 22.0, palette::BONE, title);
    let mut guns = campaign.profile.arsenal().guns;
    // The daily war hands out its own weapons.
    if let Some(day) = offer.daily {
        guns[0] = Some(Gun::plain(Frame::Stub));
        guns[1..].copy_from_slice(&prodigon_sim::campaign::daily(day).1);
    }
    for (i, gun) in guns.iter().flatten().enumerate() {
        let top = at + Vec2::Y * (60.0 + i as f32 * 30.0);
        label(ui, top, 18.0, palette::PARCHMENT, gun.name());
    }
    label(
        ui,
        at + Vec2::Y * 352.0,
        12.0,
        palette::COPPER,
        if offer.daily.is_some() {
            "NOTHING IS AT STAKE. YOUR TIME IS KEPT."
        } else {
            "DIE AND YOU LOSE WHAT YOU CARRY"
        },
    );
    let size = Vec2::new(260.0, 48.0);
    if button(ui, at + Vec2::Y * 380.0, size, "STEP THROUGH", true, sounds) {
        intents.write(Intent::Deploy);
    }
}

/// The controls for turning through a long list.
fn pages(ui: &mut Ui, at: Pos2, count: usize, per: usize, page: &mut usize, sounds: &mut UiSounds) {
    let total = count.div_ceil(per).max(1);
    *page = (*page).min(total - 1);
    let size = Vec2::new(60.0, 28.0);
    if button(ui, at, size, "<", false, sounds) {
        *page = page.saturating_sub(1);
    }
    label(
        ui,
        at + Vec2::new(72.0, 14.0),
        13.0,
        palette::PARCHMENT,
        format!("{}/{total}", *page + 1),
    );
    if button(ui, at + Vec2::X * 130.0, size, ">", false, sounds) {
        *page = (*page + 1).min(total - 1);
    }
}

/// The armory wall, where the carried weapons are chosen from those stored.
fn armory(ui: &mut Ui, at: Pos2, profile: &mut Profile, view: &mut View, sounds: &mut UiSounds) {
    label(ui, at, 14.0, palette::SULFUR, "CARRIED");
    for slot in 0..CARRIED {
        let top = at + Vec2::Y * (32.0 + slot as f32 * 108.0);
        label(ui, top, 13.0, palette::SLATE, format!("SLOT {}", slot + 2));
        match profile.loadout[slot] {
            Some(gun) => {
                describe(ui, top + Vec2::Y * 18.0, &gun, 440.0);
                let under = top + Vec2::Y * 80.0;
                if button(ui, under, Vec2::new(100.0, 22.0), "HANG UP", false, sounds) {
                    profile.unequip(slot);
                    view.breaking = None;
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
    let was = view.page;
    let count = profile.armory.len();
    pages(ui, over, count, PAGE, &mut view.page, sounds);
    if view.page != was {
        view.breaking = None;
    }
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
        // A long name takes a second row and pushes the grade down.
        let mut name = widgets::wrap(&gun.name(), 31);
        if name.len() > 2 {
            name[1] = widgets::clip(&name[1..].join(" "), 31);
            name.truncate(2);
        }
        for (line, words) in name.iter().enumerate() {
            let at = top + Vec2::Y * (5.0 + line as f32 * 15.0);
            label(ui, at, 13.0, palette::BONE, words);
        }
        label(
            ui,
            top + Vec2::Y * (5.0 + name.len() as f32 * 15.0),
            12.0,
            palette::PARCHMENT,
            format!("{} {}", gun.rarity.name(), gun.frame.spec().name),
        );
        for slot in 0..CARRIED {
            let at = top + Vec2::new(270.0 + slot as f32 * 34.0, 0.0);
            let number = (slot + 2).to_string();
            if button(ui, at, Vec2::new(30.0, 28.0), &number, false, sounds) {
                profile.equip(rack, slot);
                view.breaking = None;
            }
        }
        // Breaking up cannot be undone, so it takes a second click.
        let at = top + Vec2::X * 398.0;
        let armed = view.breaking == Some(rack);
        let mark = if armed { "SURE?" } else { "X" };
        if button(ui, at, Vec2::new(46.0, 28.0), mark, armed, sounds) {
            if armed {
                profile.break_up(rack);
                view.breaking = None;
            } else {
                view.breaking = Some(rack);
            }
        }
    }
    label(
        ui,
        at + Vec2::Y * 430.0,
        13.0,
        palette::SLATE,
        "2/3/4 CARRY IT.  X TWICE BREAKS IT UP.",
    );
}

/// The quartermaster, who sells plain weapons and permanent upgrades.
fn quartermaster(
    ui: &mut Ui,
    at: Pos2,
    profile: &mut Profile,
    view: &mut View,
    sounds: &mut UiSounds,
) {
    for (i, name) in ["WEAPONS", "PARTS", "KIT", "SUIT", "PEOPLE"]
        .into_iter()
        .enumerate()
    {
        let top = at + Vec2::new(i as f32 * 85.0, -10.0);
        if button(
            ui,
            top,
            Vec2::new(80.0, 26.0),
            name,
            view.stock == i,
            sounds,
        ) {
            view.stock = i;
            view.page = 0;
        }
    }
    let right = at + Vec2::X * 450.0;
    label(ui, right, 14.0, palette::SULFUR, "IMPROVEMENTS");
    improvements(ui, at, right, profile, sounds);
    let at = at + Vec2::Y * 34.0;
    match view.stock {
        0 => weapon_stock(ui, at, profile, view, sounds),
        1 => part_stock(ui, at, profile, sounds),
        2 => kit_stock(ui, at, profile, sounds),
        3 => suit_stock(ui, at, profile, view, sounds),
        _ => people(ui, at, profile, sounds),
    }
}

/// Plain weapons of every unlocked type.
fn weapon_stock(
    ui: &mut Ui,
    at: Pos2,
    profile: &mut Profile,
    view: &mut View,
    sounds: &mut UiSounds,
) {
    let title = format!(
        "PLAIN WEAPONS, {} IRON  WALL {}/{}",
        Profile::PRICE,
        profile.armory.len(),
        profile.racks()
    );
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
    let below = at + Vec2::Y * 240.0;
    pages(ui, below, stock.len(), PAGE, &mut view.page, sounds);
    let shown = stock.into_iter().skip(view.page * PAGE).take(PAGE);
    for (i, frame) in shown.enumerate() {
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
}

/// Melee weapons and grenades: click to buy, or to take up one already owned.
fn kit_stock(ui: &mut Ui, at: Pos2, profile: &mut Profile, sounds: &mut UiSounds) {
    label(ui, at, 14.0, palette::SULFUR, "MELEE");
    for (i, &blade) in Melee::ALL.iter().enumerate() {
        let top = at + Vec2::new((i % 3) as f32 * 138.0, 14.0 + (i / 3) as f32 * 34.0);
        let spec = blade.spec();
        let text = if profile.owns_blade(blade) {
            spec.name.to_string()
        } else {
            format!("{} {}", spec.name, spec.price)
        };
        let size = Vec2::new(132.0, 28.0);
        if button(ui, top, size, &text, profile.blade == blade, sounds) {
            profile.take_blade(blade);
        }
        if ui.rect_contains_pointer(Rect::from_min_size(top, size)) {
            label(
                ui,
                at + Vec2::Y * 372.0,
                13.0,
                palette::PARCHMENT,
                spec.note,
            );
        }
    }
    let lower = at + Vec2::Y * 96.0;
    label(ui, lower, 14.0, palette::SULFUR, "GRENADE");
    for (i, &nade) in Nade::ALL.iter().enumerate() {
        let top = lower + Vec2::new((i % 2) as f32 * 208.0, 14.0 + (i / 2) as f32 * 34.0);
        let text = if profile.nades.contains(&nade) {
            nade.name().to_string()
        } else {
            format!("{} {}", nade.name(), nade.price())
        };
        let size = Vec2::new(200.0, 28.0);
        if button(ui, top, size, &text, profile.nade == Some(nade), sounds) {
            profile.take_nade(nade);
        }
        if ui.rect_contains_pointer(Rect::from_min_size(top, size)) {
            label(
                ui,
                at + Vec2::Y * 372.0,
                13.0,
                palette::PARCHMENT,
                nade.note(),
            );
        }
    }
}

/// The parts the armorer has this time.
fn part_stock(ui: &mut Ui, at: Pos2, profile: &mut Profile, sounds: &mut UiSounds) {
    label(ui, at, 14.0, palette::SULFUR, "PARTS THIS TIME");
    for (i, piece) in profile.shop().into_iter().enumerate() {
        let top = at + Vec2::new((i % 2) as f32 * 210.0, 24.0 + (i / 2) as f32 * 58.0);
        let text = if profile.sold & (1 << i) != 0 {
            "SOLD".to_string()
        } else {
            format!("{} - {}", piece.name(), profile.part_price(piece))
        };
        if button(ui, top, Vec2::new(200.0, 30.0), &text, false, sounds) {
            profile.buy_part(i);
        }
        let kind = piece.slot().name();
        label(ui, top + Vec2::new(4.0, 40.0), 11.0, palette::SLATE, kind);
        if ui.rect_contains_pointer(Rect::from_min_size(top, Vec2::new(200.0, 30.0))) {
            let below = at + Vec2::Y * 220.0;
            label(ui, below, 13.0, palette::PARCHMENT, piece.note());
        }
    }
}

/// Suit modules to buy and wear, two at a time.
fn suit_stock(
    ui: &mut Ui,
    at: Pos2,
    profile: &mut Profile,
    view: &mut View,
    sounds: &mut UiSounds,
) {
    label(ui, at, 14.0, palette::SULFUR, "SUIT MODULES, TWO WORN");
    let below = at + Vec2::Y * 240.0;
    let count = Module::ALL.len();
    pages(ui, below, count, PAGE, &mut view.page, sounds);
    let shown = Module::ALL.iter().skip(view.page * PAGE).take(PAGE);
    for (i, &module) in shown.enumerate() {
        let top = at + Vec2::new((i % 2) as f32 * 210.0, 14.0 + (i / 2) as f32 * 50.0);
        let text = if profile.modules.contains(&module) {
            module.name().to_string()
        } else {
            format!("{} {}", module.name(), module.price())
        };
        let size = Vec2::new(202.0, 32.0);
        let worn = profile.worn.contains(&Some(module));
        if button(ui, top, size, &text, worn, sounds) {
            profile.wear(module);
        }
        if ui.rect_contains_pointer(Rect::from_min_size(top, size)) {
            let below = at + Vec2::Y * 290.0;
            label(ui, below, 13.0, palette::PARCHMENT, module.note());
        }
    }
}

/// Survivors to train, and where those trained are posted.
fn people(ui: &mut Ui, at: Pos2, profile: &mut Profile, sounds: &mut UiSounds) {
    let title = format!("{} WAITING, {TRAINING} IRON TO TRAIN", profile.idle());
    label(ui, at, 14.0, palette::SULFUR, title);
    let regions = profile.regions();
    let mut posts: Vec<(String, Post)> = (0u8..)
        .zip(&regions)
        .map(|(i, plan)| (format!("GUARD {}", plan.name), Post::Guard(i)))
        .collect();
    posts.push(("SCOUT AHEAD".into(), Post::Scout));
    posts.push(("WORK THE FORGE".into(), Post::Forge));
    for (i, (name, post)) in posts.into_iter().enumerate() {
        let top = at + Vec2::Y * (24.0 + i as f32 * 36.0);
        if button(ui, top, Vec2::new(300.0, 30.0), &name, false, sounds) {
            profile.recruit(post);
        }
        let there = profile.recruits.iter().filter(|&&p| p == post).count();
        if there > 0 {
            let beside = top + Vec2::new(312.0, 15.0);
            label(ui, beside, 14.0, palette::GOLD, format!("x{there}"));
        }
    }
    let below = at + Vec2::Y * 214.0;
    let note = "GUARDS HOLD OFF SCARS AND FIGHT IN A SIEGE.";
    label(ui, below, 13.0, palette::PARCHMENT, note);
}

/// Permanent upgrades to the Bastion.
fn improvements(ui: &mut Ui, at: Pos2, right: Pos2, profile: &mut Profile, sounds: &mut UiSounds) {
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
        // Only the one under the pointer explains itself.
        if ui.rect_contains_pointer(Rect::from_min_size(top, Vec2::new(440.0, 28.0))) {
            label(
                ui,
                at + Vec2::new(400.0, 450.0),
                13.0,
                palette::PARCHMENT,
                upgrade.note(),
            );
        }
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
        // Six across, so that every kind fits on the plate at once.
        let top = at + Vec2::new((i % 6) as f32 * 148.0, 28.0 + (i / 6) as f32 * 38.0);
        let size = Vec2::new(142.0, 32.0);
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
        format!("RULERS BROKEN: {}", profile.bosses),
        format!("DEATHS: {}", profile.deaths),
        format!("KILLS: {}", profile.kills),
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
    let right = at + Vec2::X * 340.0;
    label(ui, right, 14.0, palette::SULFUR, "MONSTERS SLAIN");
    for (i, species) in profile.slain.iter().enumerate() {
        let top = right + Vec2::new((i % 3) as f32 * 180.0, 30.0 + (i / 3) as f32 * 22.0);
        let tint = if species.is_boss() {
            palette::SULFUR
        } else {
            palette::PARCHMENT
        };
        label(ui, top, 13.0, tint, species.spec().name);
    }
}

/// Draws the iron plate and its heading, and says where the contents start.
fn plate(ui: &mut Ui, full: Rect, size: Vec2, title: &str, iron: u32) -> Pos2 {
    ui.painter()
        .rect_filled(full, 0.0, Color32::from_black_alpha(150));
    let panel = Rect::from_center_size(full.center(), size);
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
        format!("IRON {iron}"),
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
        view.breaking = None;
        return Ok(());
    }
    let Some(station) = campaign.station else {
        intents.write(Intent::Back);
        return Ok(());
    };
    let ctx = contexts.ctx_mut()?;
    widgets::screen(ctx, "station", egui::Order::Middle, |ui, full| {
        let plate_size = if station == Station::Table {
            TABLE_PANEL
        } else {
            PANEL
        };
        let at = plate(ui, full, plate_size, station.name(), campaign.profile.iron);
        match station {
            Station::Table => table(ui, at, &mut campaign, &mut sounds),
            Station::Gate => lift(ui, at, &campaign, &mut sounds, &mut intents),
            Station::Armory => armory(ui, at, &mut campaign.profile, &mut view, &mut sounds),
            Station::Workbench => {
                workbench(ui, at, &mut campaign.profile, &mut view, &mut sounds);
            }
            Station::Quartermaster => {
                quartermaster(ui, at, &mut campaign.profile, &mut view, &mut sounds);
            }
            Station::Range => range(ui, at, &campaign.profile, &mut commands, &mut sounds),
            Station::Pit => {
                let note = "ENDLESS WAVES. NOTHING IS WON OR LOST.";
                label(ui, at, 14.0, palette::PARCHMENT, note);
                let size = Vec2::new(240.0, 48.0);
                if button(ui, at + Vec2::Y * 40.0, size, "DROP IN", true, &mut sounds) {
                    intents.write(Intent::Practice);
                }
            }
            Station::Trophies => trophies(ui, at, &campaign.profile),
        }
        let size = Vec2::new(140.0, 36.0);
        // The table fills its plate, so its way out sits with the heading.
        let back = if station == Station::Table {
            full.center() + Vec2::new(plate_size.x / 2.0 - 360.0, 16.0 - plate_size.y / 2.0)
        } else {
            full.center() + Vec2::new(PANEL.x / 2.0 - 170.0, PANEL.y / 2.0 - 56.0)
        };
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
        let at = plate(ui, full, PANEL, "BACK ALIVE", campaign.profile.iron);
        let mut line = format!("+{} IRON", report.iron);
        if !report.unlocked.is_empty() {
            line.push_str("   NOW AVAILABLE:");
            for frame in &report.unlocked {
                line.push(' ');
                line.push_str(frame.spec().name);
            }
        }
        label(ui, at, 16.0, palette::SULFUR, line);
        let found: Vec<&str> = report.parts.iter().map(|p| p.name()).collect();
        let found = format!("PARTS: {}", found.join(", "));
        label(ui, at + Vec2::Y * 17.0, 13.0, palette::PARCHMENT, found);
        if let Some(gun) = report.regained {
            let back = format!("TAKEN BACK: {}", gun.frame.spec().name);
            label(ui, at + Vec2::new(420.0, 34.0), 14.0, palette::GOLD, back);
        }
        if report.choices.is_empty() {
            let top = at + Vec2::Y * 80.0;
            let size = Vec2::new(200.0, 40.0);
            if button(ui, top, size, "CONTINUE", true, &mut sounds) {
                campaign::claim(&mut campaign, None);
                intents.write(Intent::Back);
            }
            return;
        }
        let (held, racks) = (campaign.profile.armory.len(), campaign.profile.racks());
        let full_wall = held >= racks;
        let prompt = if full_wall {
            format!("THE WALL IS FULL ({held}/{racks}). WHAT YOU TAKE IS BROKEN FOR IRON")
        } else {
            format!("TAKE ONE FOR THE WALL ({held}/{racks})")
        };
        label(ui, at + Vec2::Y * 34.0, 14.0, palette::PARCHMENT, prompt);
        // A long list goes in two columns, to stay on the plate.
        let across = if report.choices.len() > 4 { 2 } else { 1 };
        let rows = report.choices.len().div_ceil(across);
        let pitch = (360.0 / rows as f32).min(90.0);
        for (i, gun) in report.choices.iter().enumerate() {
            let (column, row) = (i % across, i / across);
            let top = at + Vec2::new(column as f32 * 450.0, 66.0 + row as f32 * pitch);
            let (width, take, size) = if across > 1 {
                (430.0, Vec2::new(320.0, 9.0), Vec2::new(110.0, 18.0))
            } else {
                (700.0, Vec2::new(720.0, 4.0), Vec2::new(140.0, 40.0))
            };
            describe(ui, top, gun, width);
            let verb = if full_wall {
                format!("BREAK +{}", gun.worth())
            } else {
                "TAKE".into()
            };
            if button(ui, top + take, size, &verb, i == 0, &mut sounds) {
                campaign::claim(&mut campaign, Some(*gun));
                intents.write(Intent::Back);
            }
        }
        let none = at + Vec2::Y * (66.0 + rows as f32 * pitch);
        let size = Vec2::new(200.0, 40.0);
        if button(ui, none, size, "TAKE NOTHING", false, &mut sounds) {
            campaign::claim(&mut campaign, None);
            intents.write(Intent::Back);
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
