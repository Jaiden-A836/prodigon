//! Gives the running game its own Dock icon. A bare binary has none of its
//! own; other desktops take theirs from a launcher.

use bevy::{ecs::system::NonSendMarker, prelude::*};
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{NSApplication, NSImage};
use objc2_foundation::NSData;

/// The icon, built into the binary.
const PNG: &[u8] = include_bytes!("../assets/icon.png");

fn dock_icon(_main_thread: NonSendMarker) {
    let Some(marker) = MainThreadMarker::new() else {
        return;
    };
    let data = NSData::with_bytes(PNG);
    let Some(image) = NSImage::initWithData(NSImage::alloc(), &data) else {
        warn!("the icon could not be read");
        return;
    };
    let app = NSApplication::sharedApplication(marker);
    // SAFETY: called on the main thread with a valid image.
    unsafe { app.setApplicationIconImage(Some(&image)) };
}

/// Sets the Dock icon once the window exists.
pub struct IconPlugin;

impl Plugin for IconPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, dock_icon);
    }
}
