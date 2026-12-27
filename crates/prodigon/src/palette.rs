//! The restricted industrial palette shared by the world and the interface.
//! Values are sRGB.

/// An sRGB colour from the game's palette.
pub type Rgb = [u8; 3];

pub const SLATE: Rgb = [112, 118, 124];
pub const SLATE_LIGHT: Rgb = [168, 172, 176];
pub const SLATE_DARK: Rgb = [58, 62, 68];
pub const IRON: Rgb = [34, 34, 36];
pub const BLACK: Rgb = [10, 9, 9];
pub const RUST: Rgb = [128, 76, 48];
pub const RUST_DARK: Rgb = [74, 46, 32];
pub const OCHRE: Rgb = [134, 108, 58];
/// Objectives, interactables and Core Relay alerts.
pub const SULFUR: Rgb = [196, 180, 74];
/// Hazards and plating feedback.
pub const COPPER: Rgb = [86, 160, 140];
/// Base health damage.
pub const BLOOD: Rgb = [150, 52, 40];
/// The browns and brass the interface is made of.
pub const STONE_DARK: Rgb = [30, 23, 17];
pub const STONE: Rgb = [56, 43, 31];
pub const STONE_LIGHT: Rgb = [104, 82, 56];
/// Readable body text on stone.
pub const PARCHMENT: Rgb = [198, 170, 128];
pub const BRONZE: Rgb = [156, 112, 60];
pub const GOLD: Rgb = [214, 172, 92];
pub const BONE: Rgb = [208, 204, 190];
