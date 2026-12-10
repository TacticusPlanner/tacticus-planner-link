//! The files Link may serve. Everything else in the game folder is off limits, the credentials file
//! above all.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use sha2::{Digest, Sha256};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

/// The game's credentials file (user id, client secret). Link must never read it.
pub const DENIED_FILE: &str = "live-loki_user_data.json";

/// A file on the allowlist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AllowedFile {
    /// The player's own progress cache, rewritten by the game at launch.
    UserProgression,
}

impl AllowedFile {
    /// The file's name in the game folder.
    pub fn file_name(self) -> &'static str {
        match self {
            AllowedFile::UserProgression => "user_progression.json",
        }
    }

    /// The route segment the file is served under (`/v1/files/<slug>`).
    pub fn slug(self) -> &'static str {
        match self {
            AllowedFile::UserProgression => "user-progression",
        }
    }

    /// Every allowed file.
    pub fn all() -> &'static [AllowedFile] {
        &[AllowedFile::UserProgression]
    }

    /// The allowed file served under `slug`, if any.
    pub fn from_slug(slug: &str) -> Option<AllowedFile> {
        Self::all().iter().copied().find(|file| file.slug() == slug)
    }
}

/// The path of an allowed file inside `game_dir`. Refuses the credentials file even if it were ever
/// added to the allowlist by mistake.
pub fn allowed_path(game_dir: &Path, file: AllowedFile) -> io::Result<PathBuf> {
    let name = file.file_name();
    if name.eq_ignore_ascii_case(DENIED_FILE) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "the credentials file is never read",
        ));
    }
    Ok(game_dir.join(name))
}

/// What `/v1/status` reports about a file.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileStatus {
    pub modified_at: Option<String>,
    pub size: u64,
    pub sha256: String,
}

/// An allowed file's bytes with its modified time.
pub struct FileContents {
    pub bytes: Vec<u8>,
    pub modified_at: Option<String>,
}

/// Reads an allowed file. `Ok(None)` when it does not exist.
pub fn read_allowed(game_dir: &Path, file: AllowedFile) -> io::Result<Option<FileContents>> {
    let path = allowed_path(game_dir, file)?;
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let modified_at = fs::metadata(&path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(format_time);
    Ok(Some(FileContents { bytes, modified_at }))
}

/// The status of an allowed file. `Ok(None)` when it does not exist.
pub fn file_status(game_dir: &Path, file: AllowedFile) -> io::Result<Option<FileStatus>> {
    Ok(read_allowed(game_dir, file)?.map(|contents| FileStatus {
        size: contents.bytes.len() as u64,
        sha256: hex::encode(Sha256::digest(&contents.bytes)),
        modified_at: contents.modified_at,
    }))
}

fn format_time(time: SystemTime) -> Option<String> {
    OffsetDateTime::from(time).format(&Rfc3339).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_allowed_file_is_the_credentials_file() {
        for file in AllowedFile::all() {
            assert!(!file.file_name().eq_ignore_ascii_case(DENIED_FILE));
            assert!(AllowedFile::from_slug(file.slug()).is_some());
        }
    }

    #[test]
    fn unknown_slugs_are_not_allowed() {
        assert_eq!(AllowedFile::from_slug("live-loki-user-data"), None);
        assert_eq!(AllowedFile::from_slug(DENIED_FILE), None);
        assert_eq!(AllowedFile::from_slug("../user_progression.json"), None);
    }

    #[test]
    fn status_hashes_the_file() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("user_progression.json"), b"{}").unwrap();
        let status = file_status(dir.path(), AllowedFile::UserProgression)
            .unwrap()
            .unwrap();
        assert_eq!(status.size, 2);
        assert_eq!(
            status.sha256,
            "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a"
        );
        assert!(status.modified_at.is_some());
    }

    #[test]
    fn missing_file_is_none() {
        let dir = tempfile::tempdir().unwrap();
        assert!(file_status(dir.path(), AllowedFile::UserProgression)
            .unwrap()
            .is_none());
    }
}
