//! The installed game's version, for the tray menu only (never served).
//!
//! The game queues its analytics events in `ct.json` (one JSON object per line), and each event
//! carries `event.clientVersion`, such as `1.44.648.3152`. Link reads only that field. The queue can
//! be empty right after the game sends it, so the version is not always there.

use std::fs;
use std::path::Path;

use serde::Deserialize;

/// The game's analytics queue, in the game data folder.
pub const ANALYTICS_QUEUE_FILE: &str = "ct.json";

/// Larger files are skipped: the queue is normally a few KB.
const MAX_QUEUE_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Deserialize)]
struct QueuedEvent {
    event: Option<EventBody>,
}

#[derive(Deserialize)]
struct EventBody {
    #[serde(rename = "clientVersion")]
    client_version: Option<String>,
}

/// The game version from the newest queued event, or `None` when the queue has none.
pub fn game_version(game_dir: &Path) -> Option<String> {
    let path = game_dir.join(ANALYTICS_QUEUE_FILE);
    if fs::metadata(&path).ok()?.len() > MAX_QUEUE_BYTES {
        return None;
    }
    let text = fs::read_to_string(path).ok()?;
    version_from_queue(&text)
}

fn version_from_queue(text: &str) -> Option<String> {
    text.lines().rev().find_map(|line| {
        let event: QueuedEvent = serde_json::from_str(line.trim()).ok()?;
        let version = event.event?.client_version?;
        is_version(&version).then_some(version)
    })
}

/// Digits separated by single dots, like `1.44.648.3152`.
fn is_version(value: &str) -> bool {
    value.len() <= 32
        && value.split('.').count() >= 2
        && value
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUEUE: &str = concat!(
        r#"{"type":"SessionEnded","event":{"userId":"u","clientVersion":"1.44.647.3001","data":{"duration":30}}}"#,
        "\n",
        r#"{"type":"AppQuit","event":{"userId":"u","clientVersion":"1.44.648.3152"}}"#,
        "\n"
    );

    #[test]
    fn reads_the_newest_events_client_version() {
        assert_eq!(version_from_queue(QUEUE).as_deref(), Some("1.44.648.3152"));
    }

    #[test]
    fn skips_lines_without_a_valid_version() {
        let queue = concat!(
            r#"{"type":"A","event":{"clientVersion":"1.44.648.3152"}}"#,
            "\n",
            r#"{"type":"B","event":{"clientVersion":"<b>hi</b>"}}"#,
            "\n",
            r#"{"type":"C","event":{}}"#,
            "\n",
            "not json\n"
        );
        assert_eq!(version_from_queue(queue).as_deref(), Some("1.44.648.3152"));
    }

    #[test]
    fn empty_or_missing_queue_has_no_version() {
        assert_eq!(version_from_queue(""), None);
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(game_version(dir.path()), None);
        fs::write(dir.path().join(ANALYTICS_QUEUE_FILE), QUEUE).unwrap();
        assert_eq!(game_version(dir.path()).as_deref(), Some("1.44.648.3152"));
    }
}
