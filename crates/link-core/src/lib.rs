//! Core of Tacticus Planner Link: where the game keeps its files, which of them may be served, and the
//! read-only endpoint on `127.0.0.1` that hands them to the Tacticus Planner web app.
//!
//! Link never reads the game's credentials file and never calls any server; see `files` and `server`.

pub mod files;
pub mod game_version;
pub mod i18n;
pub mod paths;
pub mod server;

/// The Link version reported by `/v1/status`.
pub const LINK_VERSION: &str = env!("CARGO_PKG_VERSION");
