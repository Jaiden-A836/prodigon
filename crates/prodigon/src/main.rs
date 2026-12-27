//! Prodigon: a retro first-person combat game.

mod audio;
mod campaign;
mod capture;
mod controls;
mod drive;
mod flow;
mod heft;
#[cfg(target_os = "macos")]
mod icon;
mod intro;
mod palette;
mod render;
mod saves;
mod settings;
mod ui;

use std::{path::PathBuf, time::Duration};

use bevy::{app::ScheduleRunnerPlugin, prelude::*, window::ExitCondition, winit::WinitPlugin};
use bevy_egui::EguiPlugin;
use prodigon_sim::{SimPlugin, tuning::TICK_HZ};

const USAGE: &str = "usage: prodigon [--reset-save] [--data <directory>] [--capture <directory>] [--render-audio <directory>] [--drive <directory>]";

#[derive(Default)]
struct Options {
    reset_save: bool,
    /// A folder to keep saves and settings in, instead of the usual one.
    data: Option<PathBuf>,
    capture: Option<PathBuf>,
    render_audio: Option<PathBuf>,
    drive: Option<PathBuf>,
}

/// Parses the command line.
fn options(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut options = Options::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--reset-save" => options.reset_save = true,
            "--data" => options.data = Some(args.next().ok_or(USAGE)?.into()),
            "--capture" => {
                let directory = args.next().ok_or("--capture needs a directory")?;
                options.capture = Some(directory.into());
            }
            "--render-audio" => {
                let directory = args.next().ok_or("--render-audio needs a directory")?;
                options.render_audio = Some(directory.into());
            }
            "--drive" => {
                let directory = args.next().ok_or("--drive needs a directory")?;
                options.drive = Some(directory.into());
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(options)
}

fn main() -> AppExit {
    let options = match options(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("{error}\n{USAGE}");
            return AppExit::error();
        }
    };
    if let Some(directory) = &options.render_audio {
        return match audio::preview(directory) {
            Ok(()) => AppExit::Success,
            Err(error) => {
                eprintln!("could not render audio: {error}");
                AppExit::error()
            }
        };
    }
    // A driven game has no window at all, so it cannot get in anyone's way.
    let driven = options.drive.is_some();
    let offscreen = driven || options.capture.is_some();

    let window = (!offscreen).then(|| Window {
        title: "PRODIGON".into(),
        resolution: (1280, 720).into(),
        ..default()
    });
    let mut plugins = DefaultPlugins
        .set(ImagePlugin::default_nearest())
        .set(WindowPlugin {
            primary_window: window,
            exit_condition: if offscreen {
                ExitCondition::DontExit
            } else {
                ExitCondition::OnPrimaryClosed
            },
            ..default()
        });
    let mut app = App::new();
    if offscreen {
        plugins = plugins.disable::<WinitPlugin>();
        app.add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(
            1.0 / TICK_HZ,
        )));
    }

    app.insert_resource(Time::<Fixed>::from_hz(TICK_HZ))
        .add_plugins((plugins, EguiPlugin::default(), SimPlugin))
        .add_plugins((
            settings::SettingsPlugin {
                persist: !offscreen,
                data: options.data,
                reset_save: options.reset_save,
            },
            controls::ControlsPlugin,
            campaign::CampaignPlugin,
            saves::SavesPlugin,
            flow::FlowPlugin,
            audio::SoundPlugin {
                enabled: !offscreen,
            },
            render::RenderPlugin { offscreen },
            intro::IntroPlugin,
            ui::UiPlugin,
        ));
    if let Some(dir) = options.drive {
        if let Err(error) = std::fs::create_dir_all(&dir) {
            eprintln!("cannot create {}: {error}", dir.display());
            return AppExit::error();
        }
        app.insert_resource(drive::Driven { dir })
            .add_plugins(drive::DrivePlugin);
    }
    if let Some(directory) = options.capture {
        if let Err(error) = std::fs::create_dir_all(&directory) {
            eprintln!("cannot create {}: {error}", directory.display());
            return AppExit::error();
        }
        app.add_plugins(capture::CapturePlugin { directory });
    }
    #[cfg(target_os = "macos")]
    if !offscreen {
        app.add_plugins(icon::IconPlugin);
    }
    app.run()
}
