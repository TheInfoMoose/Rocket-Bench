# Changelog

All notable changes to Rocket Bench (`rktb`) are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.2] - 2026-12-29

### Added

- Categorized documentation guides under `docs/` (`docs/cli.md`, `docs/tui.md`, `docs/workspace-and-themes.md`, and `docs/adapters.md`) registered in `.rocket/components/docs.toml`.
- Automated `CHANGELOG.md` release-body extraction in `.github/workflows/release.yml` using POSIX `awk` with CI parity tests covering tag matching, CRLF handling, and missing/empty sections.

### Changed

- Upgraded direct dependencies to `toml = "1.2"` and `ron = "0.12"`, refreshed `Cargo.lock`, and added manifest/lockfile floor parity checks in `tests/ci_parity.rs`.
- Aligned external Markdown editor resolution to `$VISUAL` -> `$EDITOR` -> `nano` -> `micro` -> `scriptui` default fallback chain on `NotFound` (explicitly configured `$VISUAL`/`$EDITOR` commands never fall back) with quote/escape-aware command parsing, neutral external editor status messages, and an actionable error when no default editor is installed.
- Cut over `.github/workflows/ci.yml` push triggers to `main` only.
- Refactored `README.md` into a concise, operationally clear entry point with single-unit command blocks, explicit `$PATH` setup instructions, and links to `docs/`, and updated `Cargo.toml`'s package description.

### Fixed

- Boxed `ron::error::SpannedError` inside `RbError::RonParse` to keep `RbError` below Clippy's large-error threshold while preserving `Display` and `Error::source`.
- CLI `component add` auto-expansion now avoids pre-existing out-of-bounds occupied grid cells and prunes pre-existing dangling `Contains` edges targeting the new component ID.
- CLI `component add`, `edit`, and `remove` now propagate multi-file rollback failures inside `RbError::Io` instead of silently discarding them.
- Updated `docs/cli.md` to document CLI exit code `2` for `clap` argument parse errors and `docs/adapters.md` to accurately describe multi-adapter `external_id` merge/dedup and unique-title feature linking.

## [0.1.1] - 2026-12-14

### Security

- Upgraded `serde_json` to `>= 1.0.157` (`RUSTSEC-2026-0649`, `RUSTSEC-2026-0650`, `RUSTSEC-2026-0659`) and replaced yanked `serde` / `serde_core` / `serde_derive` `1.0.229` with `>= 1.0.230`, locking both manifest and lockfile floors in `Cargo.toml` and `tests/ci_parity.rs`.

### Changed

- Staggered `.github/workflows/ci.yml`'s weekly schedule off top-of-hour Mondays (`37 11 * * 1`) to mitigate `macos-latest` arm64 runner queue contention while keeping full OS matrix coverage.

## [0.1.0] - 2026-12-06

Initial tagged release of Rocket Bench (`rktb`), a retro-futuristic Rust TUI (`ratatui`) and CLI architecture planning workbench backed by `.rocket/` TOML manifests, Markdown component specs, RON themes, and external command-based adapters.

### Added

- **Workspace Storage & Data Model (`.rocket/`)**
  - Project configuration (`.rocket/project.toml`), component manifests (`.rocket/components/<id>.toml`), and Markdown specifications (`.rocket/components/<id>.md`) with atomic write-then-rename persistence and symlink containment guards.
  - Component hierarchy (`parent_id` + `EdgeKind::Contains`), prototyping archetypes (`concept`, `interface`, `logic`, `data`, `integration`, `custom` plus backwards-compatible legacy kinds), features, and external task tracking.
- **Interactive TUI (`rktb`)**
  - Three-pane layout (Component List, Snap Grid Canvas, Component Details) with focus-aware `+/-` scaling (canvas zoom `Compact` / `Normal` / `Expanded` and canvas-protected side-pane width scaling).
  - Orthogonal connection routing with card avoidance and strictly 1-cell ASCII arrowheads.
  - Full component, sub-component, and edge lifecycle modals (`n`, `a`, `e`, `E`, `d`, `D`, `m`, `c`), transactional save rollback on disk failure, and automatic `Contains` deduplication/reparenting.
  - Sub-component expand/collapse (`Space`/`Enter`) with collision shifting, Gaps Only filter (`f`), Settings modal (`s`), RON theme switcher (`t`) with built-in `crt_amber` theme, full view/buffer refresh (`Ctrl+L` / `F5`), `$EDITOR` Markdown editing (`v`, defaulting to `nano`), and adaptive keyboard help modal (`?`).
  - Background adapter push/pull (`p`, `r`/`S`), `--auto-pull`, and optional periodic polling via `RKTB_POLL_INTERVAL_SECS`.
- **CLI Subcommands**
  - `rktb init` to scaffold a `.rocket/` workspace.
  - `rktb component add|edit|remove` and `rktb connect add|remove` for non-interactive CRUD with automatic `parent_id`, `Contains` edge, and grid bounds synchronization.
  - `rktb audit [--strict] [--fail-on-warnings]` covering missing files, broken/self-loop connections, cycles, and `HierarchyDrift` (error severity).
  - `rktb export --format <manifest|roadmap|json>` for TOML manifests, Markdown roadmaps, and JSON project exports.
  - `rktb push` and `rktb pull` for external tracker synchronization via `adapters.toml`.
- **CI, Security & Release Automation**
  - Cross-platform GitHub Actions CI (`ubuntu-latest`, `macos-latest`, `windows-latest`) running formatting, clippy (`-D warnings`), tests, rustdoc (`-D warnings`), `cargo package --locked`, `cargo audit --deny warnings`, shell script checks, and Linux git-install smoke tests.
  - Tagged release workflow (`.github/workflows/release.yml`) publishing Linux (`x86_64-unknown-linux-gnu`), macOS (`aarch64-apple-darwin`), and Windows (`x86_64-pc-windows-msvc`) release archives with `.sha256` checksums.

[0.1.2]: https://github.com/TheInfoMoose/Rocket-Bench/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/TheInfoMoose/Rocket-Bench/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/TheInfoMoose/Rocket-Bench/releases/tag/v0.1.0
