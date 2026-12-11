//! Where the game keeps its local files.

use std::env;
use std::path::PathBuf;

/// Overrides the game folder (development and tests only).
pub const GAME_DIR_ENV: &str = "TP_LINK_GAME_DIR";

/// The game's local data folder for the current user, if this platform has a known one.
///
/// Windows: `%USERPROFILE%\AppData\LocalLow\Snowprint\Warhammer 40,000_ Tacticus`.
/// macOS is not supported yet (the folder is not verified on a Mac).
pub fn game_data_dir() -> Option<PathBuf> {
    if let Some(dir) = env::var_os(GAME_DIR_ENV) {
        return Some(PathBuf::from(dir));
    }
    platform_game_data_dir()
}

#[cfg(windows)]
fn platform_game_data_dir() -> Option<PathBuf> {
    let profile = env::var_os("USERPROFILE")?;
    Some(
        PathBuf::from(profile)
            .join("AppData")
            .join("LocalLow")
            .join("Snowprint")
            .join("Warhammer 40,000_ Tacticus"),
    )
}

#[cfg(not(windows))]
fn platform_game_data_dir() -> Option<PathBuf> {
    // Mac support is a later build: the folder (likely
    // ~/Library/Application Support/com.snowprintstudios.tacticus) still needs a Mac to verify.
    None
}
