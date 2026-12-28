//! `--capture <dir>`: renders every screen without a window and saves it.

use std::path::PathBuf;

use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
use prodigon_sim::world;
use prodigon_sim::{
    SimRng, SimTick,
    arena::Arena,
    arena::tiles::TILE,
    base::Station,
    campaign::Profile,
    director::{Director, DirectorSignal, WAVES},
    enemy::{Body, Enemy, Species},
    events::SimEvent,
    hazards::Grenade,
    input::PlayerInput,
    mission::{self, Objective},
    nav::NavField,
    player::Player,
    props::Prop,
    region::Region,
    start_mission,
    weapons::{Arsenal, Frame, Gun, Rarity},
};

use crate::{
    campaign::{self, Campaign},
    controls::Look,
    flow::{Screen, SettingsOrigin, fresh_run},
    intro::IntroClock,
    render::{OffscreenOutput, props},
    ui::settings_panel::{Draft, Tab},
};

/// Frames for shaders and assets to load before the first shot.
const WARMUP: u32 = 150;
/// Frames between setting a screen up and saving it.
const SETTLE: u32 = 45;

/// What a vista shot looks at.
#[derive(Clone, Copy)]
enum Vista {
    Stairs,
    Gallery,
    Pool,
    Under,
}

#[derive(Clone, Copy)]
enum Shot {
    /// A look at the height or water of a generated level.
    Vista(Region, u64, Vista),
    Menu,
    Settings(Tab),
    Intro(f32),
    Combat,
    Roster,
    /// The four monsters up close.
    Lineup,
    /// A blast among a pack, caught mid flight.
    Carnage,
    /// One page of the other species.
    Menagerie(usize),
    /// A weapon rolled with every part.
    Rolled(usize),
    /// A room of a generated level: the seed and the room.
    Level(u64, usize),
    /// A room of a region, with its props.
    Region(Region, u64, usize),
    /// A row of every prop.
    Props(usize),
    /// A weapon at rest or at the moment of firing.
    Arms(Frame, bool),
    Paused,
    GameOver,
    /// The base as the player arrives, with a stocked armory.
    Base,
    /// Stood on one spot of the base, looking a given way.
    BaseView(Station, f32),
    /// A station's panel.
    Panel(Station),
    Debrief,
    /// The war table once two rulers have fallen.
    Crossroads,
}

const SHOTS: &[(&str, Shot)] = &[
    ("01-main-menu", Shot::Menu),
    ("02-settings-audio", Shot::Settings(Tab::Audio)),
    ("03-settings-quality", Shot::Settings(Tab::Quality)),
    ("04-settings-controls", Shot::Settings(Tab::Controls)),
    ("intro_0", Shot::Intro(7.0)),
    ("intro_1", Shot::Intro(19.0)),
    ("intro_2", Shot::Intro(31.0)),
    ("intro_3", Shot::Intro(43.0)),
    ("intro_4", Shot::Intro(55.0)),
    ("intro_5", Shot::Intro(68.0)),
    ("intro_6", Shot::Intro(78.0)),
    ("intro_7", Shot::Intro(88.0)),
    ("09-combat", Shot::Combat),
    ("10-roster", Shot::Roster),
    ("11-paused", Shot::Paused),
    ("12-game-over", Shot::GameOver),
    ("13-lineup", Shot::Lineup),
    ("14-carnage", Shot::Carnage),
    ("15-riveter-firing", Shot::Arms(Frame::Riveter, true)),
    ("16-boiler", Shot::Arms(Frame::Boiler, false)),
    ("17-lance", Shot::Arms(Frame::Lance, false)),
    ("18-small-kinds", Shot::Menagerie(0)),
    ("19-duelist-kinds", Shot::Menagerie(1)),
    ("20-bosses", Shot::Menagerie(2)),
    ("76-stairs", Shot::Vista(Region::Foundry, 3, Vista::Stairs)),
    (
        "77-gallery",
        Shot::Vista(Region::Foundry, 3, Vista::Gallery),
    ),
    ("78-pool", Shot::Vista(Region::Pumpworks, 4, Vista::Pool)),
    (
        "79-underwater",
        Shot::Vista(Region::Pumpworks, 2, Vista::Under),
    ),
    ("21-level-start", Shot::Level(3, 0)),
    ("22-level-room", Shot::Level(3, 2)),
    ("23-level-large", Shot::Level(7, 3)),
    ("24-stub", Shot::Arms(Frame::Stub, false)),
    ("25-spiker", Shot::Arms(Frame::Spiker, false)),
    ("26-mortar", Shot::Arms(Frame::Mortar, false)),
    ("27-ripsaw", Shot::Arms(Frame::Ripsaw, false)),
    ("28-arccoil", Shot::Arms(Frame::ArcCoil, false)),
    ("29-harpoon", Shot::Arms(Frame::Harpoon, false)),
    ("30-ram", Shot::Arms(Frame::Ram, false)),
    ("31-furnace", Shot::Arms(Frame::Furnace, false)),
    ("32-lodestone", Shot::Arms(Frame::Lodestone, false)),
    ("33-limpet", Shot::Arms(Frame::Limpet, false)),
    ("34-toll", Shot::Arms(Frame::Toll, false)),
    ("35-choir", Shot::Arms(Frame::Choir, false)),
    ("36-crucible", Shot::Arms(Frame::Crucible, false)),
    ("36n-twinspit", Shot::Arms(Frame::Twinspit, false)),
    ("36n-flare", Shot::Arms(Frame::Flare, false)),
    ("36n-coachlock", Shot::Arms(Frame::Coachlock, false)),
    ("36n-punch", Shot::Arms(Frame::Punch, false)),
    ("36n-thresher", Shot::Arms(Frame::Thresher, false)),
    ("36n-drill", Shot::Arms(Frame::Drill, false)),
    ("36n-doorknocker", Shot::Arms(Frame::Doorknocker, false)),
    ("36n-fan", Shot::Arms(Frame::Fan, false)),
    ("36n-bellows", Shot::Arms(Frame::Bellows, false)),
    ("36n-hopper", Shot::Arms(Frame::Hopper, false)),
    ("36n-longnail", Shot::Arms(Frame::Longnail, false)),
    ("36n-arbalest", Shot::Arms(Frame::Arbalest, false)),
    ("36n-prism", Shot::Arms(Frame::Prism, false)),
    ("36n-stovepipe", Shot::Arms(Frame::Stovepipe, false)),
    ("36n-anvil", Shot::Arms(Frame::Anvil, false)),
    ("37-rolled", Shot::Rolled(0)),
    ("38-rolled", Shot::Rolled(1)),
    ("39-rolled", Shot::Rolled(2)),
    ("40-rolled", Shot::Rolled(3)),
    ("41-base", Shot::Base),
    ("42-base-armory", Shot::BaseView(Station::Armory, 2.2)),
    ("43-base-bench", Shot::BaseView(Station::Workbench, 1.57)),
    ("44-base-range", Shot::BaseView(Station::Range, 0.0)),
    ("45-panel-table", Shot::Panel(Station::Table)),
    ("46-panel-armory", Shot::Panel(Station::Armory)),
    ("47-panel-workbench", Shot::Panel(Station::Workbench)),
    (
        "48-panel-quartermaster",
        Shot::Panel(Station::Quartermaster),
    ),
    ("49-panel-range", Shot::Panel(Station::Range)),
    ("50-panel-pit", Shot::Panel(Station::Pit)),
    ("51-panel-lift", Shot::Panel(Station::Gate)),
    ("52-panel-trophies", Shot::Panel(Station::Trophies)),
    ("53-debrief", Shot::Debrief),
    ("54-pumpworks", Shot::Region(Region::Pumpworks, 4, 2)),
    ("55-pumpworks-hall", Shot::Region(Region::Pumpworks, 9, 3)),
    ("56-cold-store", Shot::Region(Region::ColdStore, 4, 2)),
    ("57-cold-store-hall", Shot::Region(Region::ColdStore, 9, 3)),
    ("58-undercroft", Shot::Region(Region::Undercroft, 4, 2)),
    ("59-undercroft-hall", Shot::Region(Region::Undercroft, 9, 3)),
    ("60-props", Shot::Props(0)),
    ("61-props", Shot::Props(1)),
    ("62-new-ground", Shot::Menagerie(3)),
    ("63-new-ranged", Shot::Menagerie(4)),
    ("64-flyers-parasites", Shot::Menagerie(5)),
    ("65-helpers", Shot::Menagerie(6)),
    ("66-more-helpers", Shot::Menagerie(7)),
    ("67-parasites", Shot::Menagerie(8)),
    ("68-crossroads", Shot::Crossroads),
    ("69-rulers", Shot::Menagerie(9)),
    ("70-cathedral", Shot::Region(Region::Cathedral, 4, 2)),
    ("71-cathedral-hall", Shot::Region(Region::Cathedral, 9, 3)),
    ("72-ash-fields", Shot::Region(Region::AshFields, 4, 2)),
    ("73-ash-hall", Shot::Region(Region::AshFields, 9, 3)),
    ("74-wards", Shot::Region(Region::Hospital, 4, 2)),
    ("75-wards-hall", Shot::Region(Region::Hospital, 9, 3)),
    ("76-natives", Shot::Menagerie(10)),
];

const MENAGERIE: [&[(Species, f32, f32)]; 11] = [
    &[
        (Species::Skitter, -2.4, -3.0),
        (Species::Bloater, -1.0, -4.0),
        (Species::Creeper, 0.3, -3.2),
        (Species::Shrike, 1.5, -4.0),
        (Species::Nest, 3.4, -5.0),
    ],
    &[
        (Species::Tether, -2.4, -4.0),
        (Species::Sightline, -0.7, -4.2),
        (Species::Stitcher, 0.9, -4.2),
        (Species::Bulwark, 3.0, -5.0),
    ],
    &[
        (Species::FurnaceTitan, -5.5, -10.0),
        (Species::DrownedEngine, -1.8, -11.0),
        (Species::MotherStitch, 2.2, -10.5),
        (Species::Bellkeeper, 5.8, -10.0),
    ],
    &[
        (Species::Ramhound, -3.0, -3.5),
        (Species::Leechling, -1.7, -3.0),
        (Species::Carver, -0.3, -4.0),
        (Species::Mimic, 1.3, -3.6),
        (Species::Slab, 3.6, -5.5),
    ],
    &[
        (Species::Smelter, -3.2, -4.8),
        (Species::Drowner, -1.5, -4.6),
        (Species::Frostjaw, 0.3, -4.8),
        (Species::Wraith, 2.0, -4.4),
        (Species::Kilnback, 4.8, -6.5),
    ],
    &[
        (Species::Cinderwasp, -4.0, -9.0),
        (Species::Gasbag, -1.6, -10.0),
        (Species::Hookwing, 1.0, -9.0),
        (Species::VultureEngine, 4.5, -11.0),
    ],
    &[
        (Species::Censer, -3.0, -4.6),
        (Species::Gravecaller, -1.4, -4.6),
        (Species::ValvePriest, 0.2, -4.6),
        (Species::Mender, 1.8, -4.6),
        (Species::Drummer, 3.4, -4.6),
    ],
    &[
        (Species::Shellbearer, -1.8, -5.0),
        (Species::Lamplighter, 0.3, -4.6),
        (Species::Puppeteer, 2.0, -4.6),
    ],
    &[
        (Species::Skullcap, -1.4, -3.4),
        (Species::Spinegraft, -0.5, -3.4),
        (Species::Swellworm, 0.5, -3.4),
        (Species::Splitlouse, 1.4, -3.4),
    ],
    &[
        (Species::Stormkite, -5.0, -10.0),
        (Species::Hivemind, -1.6, -9.5),
        (Species::SlagSerpent, 2.0, -9.0),
        (Species::Twins, 5.4, -10.0),
        (Species::Keystone, 0.2, -5.0),
    ],
    &[
        (Species::Chorister, -2.2, -5.0),
        (Species::Ashwalker, 0.2, -6.0),
        (Species::Surgeon, 2.4, -4.6),
    ],
];

#[derive(Resource)]
struct Plan {
    directory: PathBuf,
    frame: u32,
    index: usize,
}

/// Saves a screenshot of each screen and then exits.
pub struct CapturePlugin {
    pub directory: PathBuf,
}

impl Plugin for CapturePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Plan {
            directory: self.directory.clone(),
            frame: 0,
            index: 0,
        })
        .add_systems(First, drive);
    }
}

fn set_screen(world: &mut World, screen: Screen) {
    world.resource_mut::<NextState<Screen>>().set(screen);
}

/// Puts the game into the state a screenshot needs.
fn prepare(world: &mut World, shot: Shot) {
    match shot {
        Shot::Menu => set_screen(world, Screen::MainMenu),
        Shot::Settings(tab) => {
            world.resource_mut::<SettingsOrigin>().0 = Screen::MainMenu;
            world.resource_mut::<Draft>().tab = tab;
            set_screen(world, Screen::Settings);
        }
        Shot::Intro(_) => {
            fresh_run(world);
            set_screen(world, Screen::Intro);
        }
        Shot::Combat => {
            fresh_run(world);
            set_screen(world, Screen::InGame);
            // Let the first wave close in.
            for _ in 0..300 {
                world.resource_mut::<PlayerInput>().held = default();
                world.run_schedule(SimTick);
            }
        }
        Shot::Roster => roster(world),
        Shot::Crossroads => {
            prepare(world, Shot::Panel(Station::Table));
            let mut campaign = world.resource_mut::<Campaign>();
            for (r, plan) in campaign.profile.regions().iter().enumerate().take(2) {
                campaign.profile.cleared |= world::bit(r, plan.areas.len() - 1);
            }
            campaign.refresh();
        }
        Shot::Arms(frame, _) => {
            stage(world, &[(Species::Gnasher, 1.6, -7.0)]);
            hold(world, Gun::plain(frame));
        }
        Shot::Rolled(index) => {
            stage(world, &[(Species::Gnasher, 1.6, -7.0)]);
            let frame = Frame::ALL[(index * 3 + 1) % Frame::ALL.len()];
            let mut rng = fastrand::Rng::with_seed(index as u64 + 4);
            hold(world, Gun::roll(&mut rng, frame, Rarity::Epic, 3));
        }
        Shot::Lineup => stage(
            world,
            &[
                (Species::Gnasher, -2.1, -3.0),
                (Species::Retcher, -0.8, -3.2),
                (Species::Warden, 0.7, -3.4),
                (Species::Hulk, 2.8, -4.6),
            ],
        ),
        Shot::Menagerie(page) => stage(world, MENAGERIE[page]),
        Shot::Carnage => stage(
            world,
            &[
                (Species::Gnasher, -1.6, -5.0),
                (Species::Gnasher, -0.6, -6.2),
                (Species::Retcher, 0.4, -5.4),
                (Species::Gnasher, 1.4, -6.0),
                (Species::Warden, 2.6, -6.4),
                (Species::Warden, -2.8, -6.6),
            ],
        ),
        Shot::Vista(region, seed, what) => vista(world, region, seed, what),
        Shot::Level(seed, room) => level(world, Region::Foundry, seed, room),
        Shot::Region(region, seed, room) => level(world, region, seed, room),
        Shot::Props(page) => {
            stage(world, &[]);
            let start = world.resource::<Player>().pos;
            for (i, &kind) in props::KINDS.iter().skip(page * 7).take(7).enumerate() {
                let x = (i as f32 - 3.0) * 1.9;
                let z = -7.0 - (i % 2) as f32 * 2.5;
                world.spawn(Prop::new(kind, start + Vec3::new(x, 0.0, z)));
            }
        }
        Shot::Base => home(world, None),
        Shot::BaseView(station, yaw) => home(world, Some((station, yaw))),
        Shot::Panel(station) => {
            home(world, None);
            world.resource_mut::<Campaign>().station = Some(station);
            set_screen(world, Screen::Station);
        }
        Shot::Debrief => {
            home(world, None);
            let mut campaign = world.resource_mut::<Campaign>();
            let offer = campaign.offers[0].clone();
            let carried = campaign.profile.arsenal().guns;
            let report = campaign.profile.extracted(&offer, carried, &[]);
            campaign.debrief = Some(report);
            set_screen(world, Screen::Debrief);
        }
        Shot::Paused => set_screen(world, Screen::Paused),
        Shot::GameOver => {
            let mut player = world.resource_mut::<Player>();
            player.vitals.health = 0.0;
            player.death = Some("DUELIST BOLT");
            set_screen(world, Screen::GameOver);
        }
    }
}

/// A profile some way into the campaign.
fn veteran(world: &mut World) {
    let mut rng = fastrand::Rng::with_seed(12);
    let mut profile = Profile {
        seed: 5,
        completed: 7,
        iron: 340,
        kills: 612,
        deaths: 3,
        unlocked: Frame::ALL.to_vec(),
        slain: Species::ALL.to_vec(),
        blade: prodigon_sim::weapons::Melee::Hammer,
        blades: vec![prodigon_sim::weapons::Melee::Hammer],
        nade: Some(prodigon_sim::weapons::Nade::Cold),
        nades: vec![prodigon_sim::weapons::Nade::Cold],
        parts: prodigon_sim::weapons::Piece::all()
            .into_iter()
            .step_by(3)
            .collect(),
        ..default()
    };
    for i in 0..10 {
        let quality = [Rarity::Uncommon, Rarity::Rare, Rarity::Epic][i % 3];
        profile
            .armory
            .push(Gun::roll(&mut rng, Frame::ALL[i + 1], quality, 2));
    }
    for slot in 0..3 {
        profile.equip(slot, slot);
    }
    world.insert_resource(Campaign::new(profile));
}

/// Stands somewhere in the base.
fn home(world: &mut World, at: Option<(Station, f32)>) {
    veteran(world);
    campaign::go_home(world);
    if let Some((station, yaw)) = at {
        let back = Quat::from_rotation_y(yaw) * Vec3::Z * 3.5;
        let pos = station.pos() + back;
        let mut player = world.resource_mut::<Player>();
        player.pos = pos;
        player.previous_pos = pos;
        world.resource_mut::<Look>().yaw = yaw;
        world.resource_mut::<PlayerInput>().yaw = yaw;
        world.resource_mut::<Player>().yaw = yaw;
    }
    set_screen(world, Screen::InGame);
}

/// Puts one weapon in the player's hands.
fn hold(world: &mut World, gun: Gun) {
    world.resource_mut::<Player>().arsenal = Arsenal::new([Some(gun), None, None, None]);
}

/// Starts a run in an empty module with every wave held back.
fn hush(world: &mut World, sector: u32) -> Vec3 {
    fresh_run(world);
    let mut rng = SimRng(fastrand::Rng::with_seed(1));
    let arena = Arena::for_sector(sector);
    world.insert_resource(Director::new(sector, &mut rng));
    world.insert_resource(NavField::new(&arena));
    let start = arena.player_start;
    world.insert_resource(arena);
    for gate in 0..WAVES {
        world.write_message(DirectorSignal::SetGate { gate, open: false });
    }
    start
}

/// Stands enemies in front of the player, facing back.
fn stage(world: &mut World, cast: &[(Species, f32, f32)]) {
    let start = hush(world, 1);
    for &(species, x, z) in cast {
        let pos = start + Vec3::new(x, 0.0, z);
        let mut body = Body::new(species, pos);
        body.yaw = std::f32::consts::PI;
        let mut enemy = Enemy::new(species, 1, pos, 99.0);
        enemy.perched = false;
        world.spawn((enemy, body));
    }
    set_screen(world, Screen::InGame);
}

/// Stands in the doorway side of one room of a generated level, looking in.
fn level(world: &mut World, region: Region, seed: u64, room: usize) {
    fresh_run(world);
    let mut config = mission::Config::new(seed, Objective::Relight, 3);
    config.region = region;
    start_mission(world, config);
    let arena = world.resource::<Arena>();
    let room = &arena.rooms[room % arena.rooms.len()];
    let centre = room.center();
    let at = Vec3::new(centre.x, 0.0, room.max.y - 1.2);
    let at = at.with_y(arena.floor_at(at.with_y(room.floor + 5.0)));
    let mut player = world.resource_mut::<Player>();
    player.pos = at;
    player.previous_pos = at;
    set_screen(world, Screen::InGame);
}

/// Stands where a staircase, a gallery or a pool is in plain view.
fn vista(world: &mut World, region: Region, seed: u64, what: Vista) {
    level(world, region, seed, 0);
    let arena = world.resource::<Arena>();
    let corner = arena.min - Vec2::splat(TILE);
    let mut tiles = arena.map.iter().enumerate().flat_map(|(y, row)| {
        row.iter().enumerate().map(move |(x, tile)| {
            let at = corner + (Vec2::new(x as f32, y as f32) + 0.5) * TILE;
            (*tile, Vec3::new(at.x, tile.floor, at.y))
        })
    });
    let (at, target) = match what {
        Vista::Stairs => {
            let (tile, target) = tiles.find(|(t, _)| t.stair.is_some()).expect("a stair");
            let (x, z) = tile.stair.unwrap_or_default();
            let back = target - Vec3::new(f32::from(x), 0.0, f32::from(z)) * 6.0;
            let floor = arena.floor_at(back.with_y(target.y));
            (back.with_y(floor), target + Vec3::Y)
        }
        Vista::Gallery => {
            let room = arena
                .rooms
                .iter()
                .find(|r| r.perches.len() > 3)
                .expect("a gallery");
            (room.center(), room.perches[0] + Vec3::Y)
        }
        Vista::Pool => {
            let room = arena
                .rooms
                .iter()
                .find(|r| !r.pools.is_empty())
                .expect("a pool");
            (room.center(), room.pools[0])
        }
        Vista::Under => {
            let (_, deep) = tiles
                .filter_map(|(t, at)| Some((t.water? - at.y, at)))
                .max_by(|a, b| a.0.total_cmp(&b.0))
                .expect("water");
            (deep, deep + Vec3::new(6.0, 1.6, 0.0))
        }
    };
    let to = target - (at + Vec3::Y * 1.6);
    let mut look = world.resource_mut::<Look>();
    look.yaw = (-to.x).atan2(-to.z).rem_euclid(std::f32::consts::TAU);
    look.pitch = to.y.atan2(to.xz().length());
    let mut player = world.resource_mut::<Player>();
    player.pos = at;
    player.previous_pos = at;
}

/// One of each role winding up in a later module, to check silhouettes.
fn roster(world: &mut World) {
    let start = hush(world, 3);
    for (species, x, z) in [
        (Species::Gnasher, -2.2, -4.5),
        (Species::Retcher, -0.9, -5.5),
        (Species::Warden, 0.9, -6.0),
        (Species::Hulk, 4.0, -8.0),
    ] {
        let pos = start + Vec3::new(x, 0.0, z);
        world.spawn((Enemy::new(species, 0, pos, 0.0), Body::new(species, pos)));
    }
    set_screen(world, Screen::InGame);
}

/// Steps through the screenshot list.
fn drive(world: &mut World) {
    let mut plan = world.resource_mut::<Plan>();
    plan.frame += 1;
    let (frame, index) = (plan.frame, plan.index);
    if frame < WARMUP {
        return;
    }
    let step = (frame - WARMUP) % (SETTLE + 2);
    let Some(&(name, shot)) = SHOTS.get(index) else {
        // Give the last file time to be written.
        if step == SETTLE {
            world.write_message(AppExit::Success);
        }
        return;
    };
    if step == 0 {
        prepare(world, shot);
    }
    if matches!(shot, Shot::Carnage) && step == 8 {
        let at = world.resource::<Player>().pos + Vec3::new(0.0, 0.6, -5.7);
        world.spawn(Grenade {
            kind: prodigon_sim::weapons::Nade::Frag,
            pos: at,
            velocity: Vec3::ZERO,
            fuse: 0.01,
        });
    }
    // Keep the intro on the wanted moment while it renders.
    if let Shot::Intro(at) = shot {
        world.resource_mut::<IntroClock>().t = at;
    }
    if let Shot::Arms(frame, true) = shot
        && step == SETTLE - 2
    {
        let from = world.resource::<Player>().eye();
        let to = from + Vec3::new(0.0, -0.4, -9.0);
        world.write_message(SimEvent::Fired { frame });
        world.write_message(SimEvent::Shot {
            frame,
            from,
            to,
            surface: Some(to),
        });
    }
    if step == SETTLE {
        let path = world
            .resource::<Plan>()
            .directory
            .join(format!("{name}.png"));
        let output = world.resource::<OffscreenOutput>().0.clone();
        world
            .spawn(Screenshot::image(output))
            .observe(save_to_disk(path));
        world.resource_mut::<Plan>().index += 1;
    }
}
