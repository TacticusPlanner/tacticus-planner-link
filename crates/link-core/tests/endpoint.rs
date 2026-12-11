//! End-to-end checks of the endpoint over a real loopback socket.

use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;

use link_core::server::{self, ServerConfig};

const ORIGIN: &str = "https://new.tacticusplanner.app";

fn start(game_dir: &Path) -> server::RunningServer {
    let mut config = ServerConfig::new(Some(game_dir.to_path_buf()));
    config.ports = vec![0];
    server::start(config).expect("server starts")
}

fn request(
    port: u16,
    method: &str,
    path: &str,
    host: Option<&str>,
    origin: Option<&str>,
) -> (u16, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let mut raw = format!("{method} {path} HTTP/1.1\r\nConnection: close\r\n");
    if let Some(host) = host {
        raw.push_str(&format!("Host: {host}\r\n"));
    }
    if let Some(origin) = origin {
        raw.push_str(&format!("Origin: {origin}\r\n"));
    }
    raw.push_str("\r\n");
    stream.write_all(raw.as_bytes()).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    let status = response
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok())
        .unwrap_or(0);
    (status, response)
}

fn game_dir_with_files() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("user_progression.json"),
        br#"{"player":{}}"#,
    )
    .unwrap();
    fs::write(
        dir.path().join("live-loki_user_data.json"),
        br#"{"clientSecret":"SECRET"}"#,
    )
    .unwrap();
    dir
}

#[test]
fn serves_the_progress_file_to_the_planner() {
    let dir = game_dir_with_files();
    let server = start(dir.path());
    let host = format!("127.0.0.1:{}", server.port);
    let (status, response) = request(
        server.port,
        "GET",
        "/v1/files/user-progression",
        Some(&host),
        Some(ORIGIN),
    );
    assert_eq!(status, 200);
    assert!(response.contains(r#"{"player":{}}"#));
    assert!(response.contains(&format!("Access-Control-Allow-Origin: {ORIGIN}")));
    assert!(response.contains("X-File-Modified-At:"));
    // A cross-origin page can read these headers only when they are exposed.
    assert!(response.contains("Access-Control-Expose-Headers: X-File-Modified-At, X-Link-Version"));
    server.stop();
}

#[test]
fn status_reports_the_file() {
    let dir = game_dir_with_files();
    let server = start(dir.path());
    let host = format!("localhost:{}", server.port);
    let (status, response) = request(server.port, "GET", "/v1/status", Some(&host), Some(ORIGIN));
    assert_eq!(status, 200);
    assert!(response.contains(r#""gameFolderFound":true"#));
    assert!(response.contains(r#""sha256":""#));
    assert!(response.contains(r#""linkVersion":""#));
    server.stop();
}

#[test]
fn the_credentials_file_cannot_be_read() {
    let dir = game_dir_with_files();
    let server = start(dir.path());
    let host = format!("127.0.0.1:{}", server.port);
    for path in [
        "/v1/files/live-loki_user_data.json",
        "/v1/files/live-loki-user-data",
        "/v1/files/../live-loki_user_data.json",
        "/v1/files/%2e%2e%2flive-loki_user_data.json",
        "/live-loki_user_data.json",
    ] {
        let (status, response) = request(server.port, "GET", path, Some(&host), Some(ORIGIN));
        assert_eq!(status, 404, "{path}");
        assert!(!response.contains("SECRET"), "{path}");
    }
    server.stop();
}

#[test]
fn a_foreign_origin_gets_403() {
    let dir = game_dir_with_files();
    let server = start(dir.path());
    let host = format!("127.0.0.1:{}", server.port);
    let (status, response) = request(
        server.port,
        "GET",
        "/v1/files/user-progression",
        Some(&host),
        Some("https://evil.example"),
    );
    assert_eq!(status, 403);
    assert!(!response.contains("player"));
    let (status, _) = request(server.port, "GET", "/v1/status", Some(&host), None);
    assert_eq!(status, 403);
    server.stop();
}

#[test]
fn a_foreign_host_gets_403() {
    let dir = game_dir_with_files();
    let server = start(dir.path());
    let (status, response) = request(
        server.port,
        "GET",
        "/v1/files/user-progression",
        Some("rebind.evil.example"),
        Some(ORIGIN),
    );
    assert_eq!(status, 403);
    assert!(!response.contains("player"));
    server.stop();
}

#[test]
fn preflight_allows_private_network_access() {
    let dir = game_dir_with_files();
    let server = start(dir.path());
    let host = format!("127.0.0.1:{}", server.port);
    let (status, response) = request(
        server.port,
        "OPTIONS",
        "/v1/status",
        Some(&host),
        Some(ORIGIN),
    );
    assert_eq!(status, 204);
    assert!(response.contains("Access-Control-Allow-Private-Network: true"));
    server.stop();
}

#[test]
fn writes_are_refused() {
    let dir = game_dir_with_files();
    let server = start(dir.path());
    let host = format!("127.0.0.1:{}", server.port);
    let (status, _) = request(
        server.port,
        "POST",
        "/v1/files/user-progression",
        Some(&host),
        Some(ORIGIN),
    );
    assert_eq!(status, 405);
    server.stop();
}

#[test]
fn a_missing_file_is_404_and_status_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let host = format!("127.0.0.1:{}", server.port);
    let (status, _) = request(
        server.port,
        "GET",
        "/v1/files/user-progression",
        Some(&host),
        Some(ORIGIN),
    );
    assert_eq!(status, 404);
    let (_, response) = request(server.port, "GET", "/v1/status", Some(&host), Some(ORIGIN));
    assert!(response.contains(r#""userProgression":null"#));
    server.stop();
}
