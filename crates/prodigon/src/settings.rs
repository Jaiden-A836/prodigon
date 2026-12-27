//! Player settings and save data, persisted as JSON.

use std::{fs, path::PathBuf};

use bevy::{
    prelude::*,
    window::{MonitorSelection, PresentMode, PrimaryWindow, VideoModeSelection, WindowMode},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::controls::Bindings;

/// How the game window occupies the screen.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayMode {
    Windowed,
    Borderless,
    Fullscreen,
}

impl DisplayMode {
    pub const ALL: [Self; 3] = [Self::Windowed, Self::Borderless, Self::Fullscreen];

    /// The mode's label in the settings panel.
    pub fn name(self) -> &'static str {
        match self {
            Self::Windowed => "WINDOWED",
            Self::Borderless => "BORDERLESS",
            Self::Fullscreen => "FULLSCREEN",
        }
    }
}

pub const RESOLUTIONS: [(u32, u32); 5] = [
    (1280, 720),
    (1600, 900),
    (1920, 1080),
    (2560, 1440),
    (3840, 2160),
];

/// The player's audio, video and control choices.
#[derive(Resource, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub master: f32,
    pub sfx: f32,
    #[serde(alias = "ambient")]
    pub music: f32,
    pub mute: bool,
    pub display: DisplayMode,
    pub resolution: (u32, u32),
    /// Horizontal field of view in degrees.
    pub fov: f32,
    pub vsync: bool,
    pub jitter: bool,
    pub sensitivity: f32,
    pub bindings: Bindings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            master: 0.6,
            sfx: 0.75,
            music: 0.3,
            mute: false,
            display: DisplayMode::Windowed,
            resolution: (1280, 720),
            fov: 90.0,
            vsync: true,
            jitter: true,
            sensitivity: 1.25,
            bindings: Bindings::default(),
        }
    }
}

impl Settings {
    /// Effective volume of effects after master and mute.
    pub fn sfx_volume(&self) -> f32 {
        if self.mute {
            0.0
        } else {
            self.master * self.sfx
        }
    }

    /// Effective volume of the music after master and mute.
    pub fn music_volume(&self) -> f32 {
        if self.mute {
            0.0
        } else {
            self.master * self.music
        }
    }
}

/// Progress remembered between launches.
#[derive(Resource, Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct SaveData {
    pub intro_seen: bool,
}

/// Where files live. `None` keeps everything in memory.
#[derive(Resource)]
pub struct Store(Option<PathBuf>);

impl Store {
    /// Reads a saved file, falling back to defaults.
    pub fn load<T: DeserializeOwned + Default>(&self, name: &str) -> T {
        let Some(path) = self.0.as_ref().map(|d| d.join(name)) else {
            return T::default();
        };
        match fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_else(|error| {
                warn!("ignoring unreadable {}: {error}", path.display());
                T::default()
            }),
            Err(_) => T::default(),
        }
    }

    /// Reads a file that must not be lost, falling back to the copy kept beside
    /// it.
    pub fn load_guarded<T: DeserializeOwned + Default>(&self, name: &str) -> T {
        let read = |name: &str| -> Option<T> {
            let path = self.0.as_ref()?.join(name);
            serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
        };
        read(name)
            .or_else(|| read(&format!("{name}.bak")))
            .unwrap_or_default()
    }

    /// Writes a file so that a crash half way leaves the old one whole.
    pub fn save_guarded<T: Serialize>(&self, name: &str, value: &T) {
        let Some(dir) = &self.0 else {
            return;
        };
        let (target, fresh) = (dir.join(name), dir.join(format!("{name}.new")));
        let written = fs::create_dir_all(dir)
            .and_then(|()| serde_json::to_string_pretty(value).map_err(std::io::Error::from))
            .and_then(|text| fs::write(&fresh, text))
            .and_then(|()| {
                if target.exists() {
                    fs::copy(&target, dir.join(format!("{name}.bak")))?;
                }
                fs::rename(&fresh, &target)
            });
        if let Err(error) = written {
            warn!("could not save {name}: {error}");
        }
    }

    /// Writes a value so it survives a restart.
    pub fn save<T: Serialize>(&self, name: &str, value: &T) {
        let Some(dir) = &self.0 else {
            return;
        };
        let written = fs::create_dir_all(dir)
            .and_then(|()| serde_json::to_string_pretty(value).map_err(std::io::Error::from))
            .and_then(|text| fs::write(dir.join(name), text));
        if let Err(error) = written {
            warn!("could not save {name}: {error}");
        }
    }
}

pub const SETTINGS_FILE: &str = "settings.json";
pub const SAVE_FILE: &str = "save.json";

/// Loads settings and save data and keeps the window matching them.
pub struct SettingsPlugin {
    pub persist: bool,
    pub reset_save: bool,
}

impl Plugin for SettingsPlugin {
    /// Loads the stored files and registers the window updates.
    fn build(&self, app: &mut App) {
        let store = Store(
            self.persist
                .then(|| directories::ProjectDirs::from("", "", "prodigon"))
                .flatten()
                .map(|dirs| dirs.config_dir().to_path_buf()),
        );
        if self.reset_save {
            store.save(SAVE_FILE, &SaveData::default());
            store.save_guarded(
                crate::campaign::PROFILE_FILE,
                &prodigon_sim::campaign::Profile::default(),
            );
        }
        let settings: Settings = store.load(SETTINGS_FILE);
        let save: SaveData = store.load(SAVE_FILE);
        app.insert_resource(settings)
            .insert_resource(save)
            .insert_resource(store)
            .add_systems(Update, apply_window.run_if(resource_changed::<Settings>));
    }
}

/// Applies display mode, resolution and V-Sync to the window.
fn apply_window(
    settings: Res<Settings>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut applied: Local<Option<(DisplayMode, (u32, u32), bool)>>,
) {
    // Other changes must not undo a window the player resized by hand.
    let wanted = (settings.display, settings.resolution, settings.vsync);
    if *applied == Some(wanted) {
        return;
    }
    *applied = Some(wanted);
    for mut window in &mut windows {
        window.mode = match settings.display {
            DisplayMode::Windowed => WindowMode::Windowed,
            DisplayMode::Borderless => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            DisplayMode::Fullscreen => {
                WindowMode::Fullscreen(MonitorSelection::Current, VideoModeSelection::Current)
            }
        };
        if settings.display == DisplayMode::Windowed {
            let (width, height) = settings.resolution;
            window.resolution.set(width as f32, height as f32);
        }
        window.present_mode = if settings.vsync {
            PresentMode::AutoVsync
        } else {
            PresentMode::AutoNoVsync
        };
    }
}
