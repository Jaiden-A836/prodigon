//! `--capture <dir>`: renders every screen without a window and saves it.

use std::path::PathBuf;

use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
use prodigon_sim::{
    SimRng, SimTick,
    arena::Arena,
    director::{Director, DirectorSignal, WAVES},
    enemy::{Body, Enemy, Role},
    events::SimEvent,
    hazards::Grenade,
    input::PlayerInput,
    nav::NavField,
    player::Player,
    weapons::Weapon,
};

use crate::{
    flow::{Screen, SettingsOrigin, fresh_run},
    intro::IntroClock,
    render::OffscreenOutput,
    ui::settings_panel::{Draft, Tab},
};

/// Frames for shaders and assets to load before the first shot.
const WARMUP: u32 = 150;
/// Frames between setting a screen up and saving it.
const SETTLE: u32 = 45;

#[derive(Clone, Copy)]
enum Shot {
    Menu,
    Settings(Tab),
    Intro(f32),
    Combat,
    Roster,
    /// The four monsters up close.
    Lineup,
    /// A blast among a pack, caught mid flight.
    Carnage,
    /// A weapon at rest or at the moment of firing.
    Arms(Weapon, bool),
    Paused,
    GameOver,
}

const SHOTS: &[(&str, Shot)] = &[
    ("01-main-menu", Shot::Menu),
    ("02-settings-audio", Shot::Settings(Tab::Audio)),
    ("03-settings-quality", Shot::Settings(Tab::Quality)),
    ("04-settings-controls", Shot::Settings(Tab::Controls)),
    ("05-intro-cold-boot", Shot::Intro(4.0)),
    ("06-intro-reactivation", Shot::Intro(8.4)),
    ("07-intro-awakening", Shot::Intro(14.2)),
    ("08-intro-title", Shot::Intro(17.0)),
    ("09-combat", Shot::Combat),
    ("10-roster", Shot::Roster),
    ("11-paused", Shot::Paused),
    ("12-game-over", Shot::GameOver),
    ("13-lineup", Shot::Lineup),
    ("14-carnage", Shot::Carnage),
    ("15-riveter-firing", Shot::Arms(Weapon::Riveter, true)),
    ("16-boiler", Shot::Arms(Weapon::Boiler, false)),
    ("17-lance", Shot::Arms(Weapon::Lance, false)),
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
        Shot::Arms(weapon, _) => {
            stage(world, &[(Role::Fodder, false, 1.6, -7.0)]);
            world.resource_mut::<Player>().arsenal.weapon = weapon;
        }
        Shot::Lineup => stage(
            world,
            &[
                (Role::Fodder, false, -2.1, -3.0),
                (Role::Fodder, true, -0.8, -3.2),
                (Role::Duelist, false, 0.7, -3.4),
                (Role::Anchor, false, 2.8, -4.6),
            ],
        ),
        Shot::Carnage => stage(
            world,
            &[
                (Role::Fodder, false, -1.6, -5.0),
                (Role::Fodder, false, -0.6, -6.2),
                (Role::Fodder, true, 0.4, -5.4),
                (Role::Fodder, false, 1.4, -6.0),
                (Role::Duelist, false, 2.6, -6.4),
                (Role::Duelist, false, -2.8, -6.6),
            ],
        ),
        Shot::Paused => set_screen(world, Screen::Paused),
        Shot::GameOver => {
            let mut player = world.resource_mut::<Player>();
            player.vitals.health = 0.0;
            player.death = Some("DUELIST BOLT");
            set_screen(world, Screen::GameOver);
        }
    }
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
fn stage(world: &mut World, cast: &[(Role, bool, f32, f32)]) {
    let start = hush(world, 1);
    for &(role, ranged, x, z) in cast {
        let pos = start + Vec3::new(x, 0.0, z);
        let mut body = Body::new(role, pos);
        body.yaw = std::f32::consts::PI;
        world.spawn((Enemy::new(role, ranged, 1, pos, 99.0), body));
    }
    set_screen(world, Screen::InGame);
}

/// One of each role winding up in a later module, to check silhouettes.
fn roster(world: &mut World) {
    let start = hush(world, 3);
    for (role, ranged, x, z) in [
        (Role::Fodder, false, -2.2, -4.5),
        (Role::Fodder, true, -0.9, -5.5),
        (Role::Duelist, false, 0.9, -6.0),
        (Role::Anchor, false, 4.0, -8.0),
    ] {
        let pos = start + Vec3::new(x, 0.0, z);
        world.spawn((Enemy::new(role, ranged, 0, pos, 0.0), Body::new(role, pos)));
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
            pos: at,
            velocity: Vec3::ZERO,
            fuse: 0.01,
        });
    }
    // Keep the intro on the wanted moment while it renders.
    if let Shot::Intro(at) = shot {
        world.resource_mut::<IntroClock>().t = at;
    }
    if let Shot::Arms(weapon, true) = shot
        && step == SETTLE - 2
    {
        let from = world.resource::<Player>().eye();
        let to = from + Vec3::new(0.0, -0.4, -9.0);
        world.write_message(SimEvent::Shot {
            weapon,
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
