# AGENTS

Tacticus Planner Link is a Windows tray helper that serves the game's local `user_progression.json` to the Tacticus Planner web app over `127.0.0.1`. Design record: `tacticus-planner-docs` `product/features/tacticus-planner-link.md` and ADR 0012. The web app (in `tacticus-planner-apps`, change `link-sync`) parses the file and uploads it; Link only serves it.

## Hard rules

- Link serves only the files in the `files::AllowedFile` allowlist, and routes map to its entries, never to a path from the request. Never add `live-loki_user_data.json` (the game's credentials) to it (a test guards this), and never add a route that takes a path.
- No outbound network calls, no login, no tokens, no telemetry.
- This repo is public: never commit a real player file, player or guild ids, tokens or signing keys. Signing keys live in GitHub secrets only.

## Layout

- `crates/link-core`: game folder resolver (`paths`), file allowlist (`files`), tray texts in English, German, French and Spanish (`i18n`: the Windows display language picks one, English is the fallback; add a language there and to `bundle.windows.nsis.languages`), the endpoint (`server`: 127.0.0.1 only, Origin allowlist, Host check, CORS and Private Network Access preflight). Pure Rust, tested on every OS.
- `src-tauri`: the Tauri v2 tray app (no window): single instance, start with Windows on by default (first run, announced in a one-time Windows notification), a short "running in the tray" notification when the player starts Link themselves or starts it again while it runs (the startup entry passes `--autostart`, which keeps a start with Windows quiet; an older entry without it is rewritten on start), read-only Game version (from `event.clientVersion` in the game's analytics queue `ct.json`, read only for this line and never served; "unknown" when the queue is empty) and Link version lines, Open Tacticus Planner, Check for updates (opens the GitHub latest-release page in the browser; Link itself makes no network calls), Uninstall (installed builds only: runs the NSIS `uninstall.exe` next to the exe and keeps running, so a cancel leaves Link in the tray; the PREUNINSTALL hook stops Link once the player confirms), Quit; the status line rereads the file's write time every 30 s. Icons come from the Tacticus Planner logo (apps `web-app-manifest-512x512.png`; the badge without lettering, `favicon-96x96.png` cropped to 9,9-87,87 so the medallion fills the square without its outer spikes, for 16-48 px and the tray), plus the installer header and sidebar bitmaps in `src-tauri/icons`. Builds on Windows only (needs the Windows webview); the per-user NSIS installer comes from `tauri build`.
- `src-tauri/store` + `scripts/store`: the Microsoft Store (MSIX) package around the same exe. `src-tauri/src/store_package.rs` detects the package at run time: Start with Windows is the manifest's startup task there (registry writes of a packaged app are private, so the Run entry does nothing), notifications go out under the package's identity, Check for updates opens the Store's updates page and Uninstall opens Link's page in Windows Settings. The manifest lists the `i18n` languages too. CI builds a test package, installs it and checks that it reads the game file, answers on 127.0.0.1 and starts with Windows. The Store signs the real package and refuses versions that start with 0, so the first Store release must be v1.0.0 or later.

## Commands

```bash
cargo test -p link-core                       # core tests (any OS)
cargo clippy -p link-core --all-targets -- -D warnings
cargo fmt --all
npx @tauri-apps/cli@^2 build --bundles nsis   # Windows only: installer in target/release/bundle/nsis
./scripts/store/build-package.ps1 -Version 0.0.1   # Windows, after the build above: unsigned Store test package in target/release/bundle/msix
TP_LINK_GAME_DIR=/path/to/folder cargo run -p tacticus-planner-link   # Windows: serve a test folder
node --test "scripts/release/*.test.mjs"     # release version rules
```

## Endpoint

Ports 47823, then 47824, 47825. Origins: `https://new.tacticusplanner.app`, `https://staging.tacticusplanner.app`, `http://localhost:5173`.

- `GET /v1/status` → `{ linkVersion, gameFolderFound, userProgression: { modifiedAt, size, sha256 } | null }`
- `GET /v1/files/user-progression` → the file as is, with `X-File-Modified-At` and `X-Link-Version`; 404 when missing.

## Releasing

Never bump versions or push tags by hand. Run the Release workflow from `main` (Actions tab) with `patch`, `minor` or `major`: `scripts/release/plan-release.mjs` picks the next `vX.Y.Z` from the existing tags (the first `minor` is `v0.1.0`), the workflow tags the commit, stamps that version into `Cargo.toml` (the repo holds `0.0.0`; `tauri.conf.json` has no version), builds the installer and publishes the GitHub Release with player-facing notes from `scripts/release/release-notes.mjs` (feat/fix squash subjects since the previous tag, plus install/update steps; ci/docs/chore/deps are left out, so write feat/fix PR titles for players). A rerun after a failed build resumes the pushed tag. Test the rules with `node --test "scripts/release/*.test.mjs"`. Unsigned during the beta.
