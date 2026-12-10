//! The read-only endpoint on `127.0.0.1`.
//!
//! - Listens on the loopback address only, so other machines cannot reach it.
//! - Answers only the Tacticus Planner's origins (Origin check and CORS) and loopback hosts (Host check
//!   against DNS rebinding).
//! - Has fixed GET routes, none of which takes a path: `/v1/status` and `/v1/files/<slug>` for the
//!   allowlisted files.

use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

use crate::files::{self, AllowedFile, FileStatus};
use crate::LINK_VERSION;

/// The fixed port and its two fallbacks, away from common development ports.
pub const DEFAULT_PORTS: [u16; 3] = [47823, 47824, 47825];

/// The web app origins allowed to call Link.
pub const DEFAULT_ALLOWED_ORIGINS: [&str; 3] = [
    "https://new.tacticusplanner.app",
    "https://staging.tacticusplanner.app",
    "http://localhost:5173",
];

/// What the endpoint serves and to whom.
#[derive(Clone, Debug)]
pub struct ServerConfig {
    /// Ports tried in order; the first free one is used.
    pub ports: Vec<u16>,
    pub allowed_origins: Vec<String>,
    /// The game folder, or `None` when this platform has none.
    pub game_dir: Option<PathBuf>,
}

impl ServerConfig {
    pub fn new(game_dir: Option<PathBuf>) -> Self {
        Self {
            ports: DEFAULT_PORTS.to_vec(),
            allowed_origins: DEFAULT_ALLOWED_ORIGINS
                .iter()
                .map(|origin| origin.to_string())
                .collect(),
            game_dir,
        }
    }
}

/// A started endpoint. Dropping it does not stop it; call `stop`.
pub struct RunningServer {
    pub port: u16,
    server: Arc<Server>,
    worker: Option<JoinHandle<()>>,
}

impl RunningServer {
    /// Stops accepting requests and waits for the worker to finish.
    pub fn stop(mut self) {
        self.server.unblock();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

/// Binds the first free port of `config.ports` on `127.0.0.1` and serves requests on a background thread.
pub fn start(config: ServerConfig) -> io::Result<RunningServer> {
    let mut last_error = None;
    for &port in &config.ports {
        match Server::http(("127.0.0.1", port)) {
            Ok(server) => {
                let port = server
                    .server_addr()
                    .to_ip()
                    .map(|address| address.port())
                    .unwrap_or(port);
                let server = Arc::new(server);
                let worker_server = Arc::clone(&server);
                let worker_config = config.clone();
                let worker =
                    thread::Builder::new()
                        .name("link-endpoint".into())
                        .spawn(move || {
                            for request in worker_server.incoming_requests() {
                                handle(request, &worker_config, port);
                            }
                        })?;
                return Ok(RunningServer {
                    port,
                    server,
                    worker: Some(worker),
                });
            }
            Err(error) => last_error = Some(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AddrInUse,
        format!(
            "no free port in {:?}: {}",
            config.ports,
            last_error
                .map(|error| error.to_string())
                .unwrap_or_default()
        ),
    ))
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct StatusBody {
    link_version: &'static str,
    game_folder_found: bool,
    user_progression: Option<FileStatus>,
}

fn handle(request: Request, config: &ServerConfig, port: u16) {
    let origin = header(&request, "Origin");
    if !host_allowed(header(&request, "Host").as_deref(), port) {
        let _ = request.respond(text(403, "host not allowed"));
        return;
    }
    let origin = match origin {
        Some(origin) if config.allowed_origins.contains(&origin) => origin,
        _ => {
            let _ = request.respond(text(403, "origin not allowed"));
            return;
        }
    };

    let response = match (request.method(), request.url()) {
        (Method::Options, _) => preflight(),
        (Method::Get, "/v1/status") => status(config),
        (Method::Get, url) => match url
            .strip_prefix("/v1/files/")
            .and_then(AllowedFile::from_slug)
        {
            Some(file) => serve_file(config, file),
            None => text(404, "not found"),
        },
        _ => text(405, "method not allowed"),
    };
    let _ = request.respond(with_cors(response, &origin));
}

fn status(config: &ServerConfig) -> Response<io::Cursor<Vec<u8>>> {
    let user_progression = config.game_dir.as_deref().and_then(|dir| {
        files::file_status(dir, AllowedFile::UserProgression)
            .ok()
            .flatten()
    });
    let body = StatusBody {
        link_version: LINK_VERSION,
        game_folder_found: config.game_dir.as_deref().is_some_and(|dir| dir.is_dir()),
        user_progression,
    };
    json(200, serde_json::to_vec(&body).unwrap_or_default())
}

fn serve_file(config: &ServerConfig, file: AllowedFile) -> Response<io::Cursor<Vec<u8>>> {
    let Some(dir) = config.game_dir.as_deref() else {
        return text(404, "game folder not found");
    };
    match files::read_allowed(dir, file) {
        Ok(Some(contents)) => {
            let mut response = json(200, contents.bytes);
            if let Some(modified_at) = contents.modified_at {
                response.add_header(raw_header("X-File-Modified-At", &modified_at));
            }
            response.add_header(raw_header("X-Link-Version", LINK_VERSION));
            response
        }
        Ok(None) => text(404, "file not found"),
        Err(_) => text(500, "file could not be read"),
    }
}

fn preflight() -> Response<io::Cursor<Vec<u8>>> {
    let mut response = Response::from_data(Vec::new()).with_status_code(StatusCode(204));
    response.add_header(raw_header("Access-Control-Allow-Methods", "GET, OPTIONS"));
    response.add_header(raw_header("Access-Control-Max-Age", "600"));
    // Chrome's Private Network Access preflight for a public page calling a loopback address.
    response.add_header(raw_header("Access-Control-Allow-Private-Network", "true"));
    response
}

/// `Host` must name the loopback address this endpoint listens on; anything else (a rebinding domain)
/// is refused.
pub fn host_allowed(host: Option<&str>, port: u16) -> bool {
    let Some(host) = host else {
        return false;
    };
    let host = host.trim().to_ascii_lowercase();
    let (name, host_port) = match host.rsplit_once(':') {
        Some((name, host_port)) => (name, host_port.parse::<u16>().ok()),
        None => (host.as_str(), None),
    };
    matches!(name, "127.0.0.1" | "localhost") && host_port.is_none_or(|value| value == port)
}

fn header(request: &Request, name: &'static str) -> Option<String> {
    request
        .headers()
        .iter()
        .find(|header| header.field.equiv(name))
        .map(|header| header.value.as_str().to_string())
}

fn with_cors(
    mut response: Response<io::Cursor<Vec<u8>>>,
    origin: &str,
) -> Response<io::Cursor<Vec<u8>>> {
    response.add_header(raw_header("Access-Control-Allow-Origin", origin));
    response.add_header(raw_header(
        "Access-Control-Expose-Headers",
        "X-File-Modified-At, X-Link-Version",
    ));
    response.add_header(raw_header("Vary", "Origin"));
    response.add_header(raw_header("Cache-Control", "no-store"));
    response
}

fn json(status: u16, body: Vec<u8>) -> Response<io::Cursor<Vec<u8>>> {
    Response::from_data(body)
        .with_status_code(StatusCode(status))
        .with_header(raw_header("Content-Type", "application/json"))
}

fn text(status: u16, message: &str) -> Response<io::Cursor<Vec<u8>>> {
    Response::from_data(message.as_bytes().to_vec())
        .with_status_code(StatusCode(status))
        .with_header(raw_header("Content-Type", "text/plain; charset=utf-8"))
}

fn raw_header(name: &str, value: &str) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes()).expect("static header names are valid")
}

#[cfg(test)]
mod tests {
    use super::host_allowed;

    #[test]
    fn loopback_hosts_are_allowed() {
        assert!(host_allowed(Some("127.0.0.1:47823"), 47823));
        assert!(host_allowed(Some("localhost:47823"), 47823));
        assert!(host_allowed(Some("LOCALHOST"), 47823));
    }

    #[test]
    fn other_hosts_are_refused() {
        assert!(!host_allowed(None, 47823));
        assert!(!host_allowed(Some("evil.example:47823"), 47823));
        assert!(!host_allowed(Some("127.0.0.1.evil.example:47823"), 47823));
        assert!(!host_allowed(Some("127.0.0.1:1234"), 47823));
        assert!(!host_allowed(Some("0.0.0.0:47823"), 47823));
    }
}
