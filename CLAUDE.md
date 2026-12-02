# Git-Grab

Rust CLI (Windows + Linux) that archives release assets from GitHub, GitLab and
Gitea/Forgejo into
`<archive_root>/<Site>/<Project>/<tag>/<file>` (all files of each release; no OS sorting).

## Commits

- Author every commit as the repo owner: `git config user.name "murderbymodem"` and
  `git config user.email "admin@murderbymodem.net"` (set them in the clone before committing).
- End every commit message with Claude's co-author trailer, so both accounts are credited:
  `Co-Authored-By: Claude <noreply@anthropic.com>` (keep the model name if the session supplies one).
- When squash-merging a PR, keep the `Co-Authored-By` trailer in the final message.
- Committing and pushing directly to `main` is allowed; no feature branch or PR is needed.
- Cloud sessions can't push tags. Releases are made from GitHub's Releases page, which
  creates the tag and triggers `.github/workflows/release.yml` to build the binaries.
  Don't build release binaries locally; let the workflow do it.

## Commands

- Build: `cargo build`
- Test: `cargo test`
- Lint: `cargo clippy --all-targets -- -D warnings` (CI fails on warnings)
- Windows check from Linux: `cargo clippy --all-targets --target x86_64-pc-windows-gnu`
  (needs `rustup target add x86_64-pc-windows-gnu` and the `gcc-mingw-w64-x86-64` package)

## Layout

- `src/main.rs`: CLI (clap) and command handlers
- `src/config.rs`: TOML config, option merging, unknown-key checks
- `src/targets.rs`: builds the repo list from `[projects]` links, `[[repo]]`, `[[account]]` and GitHub/GitLab star lists; one connection per site
- `src/archive.rs`: download and sort logic, per-project state file, retention
- `src/mirror.rs`: copies project folders from archive_root to the `mirrors` folders
- `src/forge.rs`: site kinds (GitHub, GitLab, Gitea/Forgejo), repo/account address parsing,
  site detection, and the GitLab and Gitea APIs mapped to one Release shape
- `src/github.rs`: shared HTTP client (ETag cache, per-site auth header, downloads) and the GitHub API
- `src/auth.rs`: login (token paste or OAuth device flow), per-site token files (DPAPI on Windows)
- `src/paths.rs`: portable file locations (log, cache, logins next to the config; config next to the exe)
- `src/setup.rs`: interactive setup wizard and menu (runs when the .exe is double-clicked)
- `src/wintask.rs`: Windows Task Scheduler XML and `schtasks.exe` calls
- `config.example.toml`: documented example config, also used by `init` and by tests

## Conventions

- State files and logs name a repo by `Location::id()`: "owner/name" on github.com (as before),
  "host/path" elsewhere. Don't change that format; existing archives depend on it.
- Tokens are only sent to their own site's host (`Client::request`); keep it that way.

- Every config key must be added to the key lists in `config.rs` (`TOP_KEYS` etc.),
  or it will be rejected as unknown, and documented in `config.example.toml`.
- Never delete files under `archive_root` that the state file doesn't record.
- The app is portable: everything it keeps (other than the archive) goes in `paths::data_dir()`,
  the config file's folder (next to the exe by default). Never use %APPDATA%, ~/.config, the
  registry or Credential Manager. Saved tokens are files there, DPAPI-encrypted on Windows.
- No compatibility code for earlier releases (old names, layouts, settings): there are no
  installs to migrate. Make breaking changes cleanly.
- Keep platform-specific code behind `cfg(windows)` / `cfg(not(windows))`; the rest must
  compile and be unit-testable on Linux.
