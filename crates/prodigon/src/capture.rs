//! `--capture <dir>`: renders every screen without a window and saves it.

use std::path::PathBuf;

use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
use prodigon_sim::{
    SimRng, SimTick,
    arena::Arena,
    director::{Director, DirectorSignal},
    enemy::{Body, Enemy, Role},
    input::PlayerInput,
    nav::NavField,
    player::Player,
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
        Shot::Paused => set_screen(world, Screen::Paused),
        Shot::GameOver => {
            let mut player = world.resource_mut::<Player>();
            player.vitals.health = 0.0;
            player.death = Some("DUELIST BOLT");
            set_screen(world, Screen::GameOver);
        }
    }
}

/// One of each role winding up in a later module, to check silhouettes.
fn roster(world: &mut World) {
    fresh_run(world);
    let mut rng = SimRng(fastrand::Rng::with_seed(1));
    let arena = Arena::for_sector(3);
    world.insert_resource(Director::new(3, &mut rng));
    world.insert_resource(NavField::new(&arena));
    let start = arena.player_start;
    world.insert_resource(arena);
    for gate in 0..2 {
        world.write_message(DirectorSignal::SetGate { gate, open: false });
    }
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
    // Keep the intro on the wanted moment while it renders.
    if let Shot::Intro(at) = shot {
        world.resource_mut::<IntroClock>().t = at;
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
