# Phase 37 Authoritative Interface Reference

**Phase goal:** Upgrade `toml` (`1.2`), `ron` (`0.12`), and `Cargo.lock` with `RbError` size and parity guards; align external editor resolution to `$VISUAL` -> `$EDITOR` -> `nano` with zero `vi`/`vim`/`nvim` references; automate `CHANGELOG.md` release-body extraction in `.github/workflows/release.yml` and switch `.github/workflows/ci.yml` to `main`; refactor `README.md` into categorized `docs/` guides with operational clarity, factual `Cargo.toml` description, and `.rocket/components/docs.toml` registration; bump release `0.1.2`; and gate GitHub/branch/release cutover on `[USER] 37F`.
**Scope:** `rocket_bench`, `rocket_bench_model`, `rocket_bench_tui`, `docs` (`Cargo.toml`, `Cargo.lock`, `src/error.rs`, `src/theme.rs`, `src/tui/terminal.rs`, `src/tui/app/actions.rs`, `src/tui/app/mod.rs`, `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `tests/ci_parity.rs`, `README.md`, `CHANGELOG.md`, `docs/{cli,tui,workspace-and-themes,adapters}.md`, `.rocket/components/docs.{toml,md}`).

## §1 Shared Types, Error Contracts & Dependency Floors (`STEP 37A`)

### §1.1 `RbError::RonParse` Boxing (`src/error.rs`, `src/theme.rs`)
- In `src/error.rs`, `RbError::RonParse` boxes its `ron::error::SpannedError` source to mirror `RbError::TomlParse`:
  ```rust
  #[error("RON parse error in {path}: {source}")]
  RonParse {
      path: PathBuf,
      #[source]
      source: Box<ron::error::SpannedError>,
  },
  ```
- `RbError` invariants:
  - `std::mem::size_of::<RbError>() < 128` must hold across Linux, macOS, and Windows x64 (`rb_error_size_is_below_clippy_large_err_threshold`).
  - `Display` formatting (`"RON parse error in <path>: ..."`) and `std::error::Error::source(&rb_err).is_some()` must be preserved (`ron_parse_error_preserves_display_and_source`).
- In `src/theme.rs`, `default_theme` and `load_theme_file` construct `RbError::RonParse` with `source: Box::new(source)`. All existing `RbError::RonParse { .. }` matches remain compatible.

### §1.2 Direct Dependency & Lockfile Floors (`Cargo.toml`, `Cargo.lock`, `tests/ci_parity.rs`)
- `Cargo.toml` `[dependencies]` floors (latest stable releases within `rust-version = "1.88"`):
  - `toml = "1.2"` (resolving `1.2.x+spec-1.1.0` or newer compatible `1.x`, MSRV `1.85 <= 1.88`)
  - `ron = "0.12"` (resolving `0.12.3` or newer compatible `0.12.x`, MSRV `1.64 <= 1.88`)
  - Preserved floors: `serde = { version = "1.0.230", features = ["derive"] }`, `serde_json = "1.0.157"`, `ratatui = { version = "0.30", default-features = false, features = ["crossterm"] }`, `crossterm = "0.29"`, `thiserror = "2"`, `clap = { version = "4", features = ["derive"] }`, dev `tempfile = "3"`.
- `Cargo.lock`: refreshed via `cargo update` so `toml >= 1.2.0` (accepting SemVer `+spec-*` build metadata) and `ron >= 0.12.0`, while maintaining `serde`/`serde_core`/`serde_derive >= 1.0.230`, `serde_json >= 1.0.157`, `ratatui` `0.30.*`, `crossterm` `0.29.*`, `paste` absent, and `lru >= 0.18.2`. `STEP 37A` leaves `rocket-bench` package version at `"0.1.1"`.
- `tests/ci_parity.rs` helpers & tests:
  - Keep strict 3-component `is_semver_at_least(version: &str, min_stable: (u64, u64, u64)) -> bool` for `Cargo.lock` entries (already strips `+build` metadata and enforces SemVer 2.0.0 pre-release precedence).
  - Extend `ci_parity_cargo_lock_excludes_flagged_rustsec_crates` to require `saw_toml` with every `"toml"` package `is_semver_at_least(version, (1, 2, 0))` and `saw_ron` with every `"ron"` package `is_semver_at_least(version, (0, 12, 0))`.
  - Add `is_manifest_semver_at_least(spec: &str, min_stable: (u64, u64, u64)) -> bool` that strips a single optional leading `^` or `>=` comparator, supports both 2-part (`MAJOR.MINOR` normalized as `(major, minor, 0)`) and 3-part (`MAJOR.MINOR.PATCH`) specs (rejecting malformed components or pre-releases below `min_stable`), and test it in `ci_parity_cargo_toml_requires_modern_toml_and_ron` (asserting `toml >= (1, 2, 0)` and `ron >= (0, 12, 0)` plus helper unit cases).

## §2 External Editor Resolution Contract (`STEP 37B`)

### §2.1 Resolution Order & Parsing (`src/tui/terminal.rs`)
- Module-private pure helper:
  ```rust
  fn resolve_editor_command(visual: Option<&str>, editor: Option<&str>) -> (String, Vec<String>)
  ```
- Precedence per `editor-policy.md`:
  1. `visual` (`$VISUAL`): if `Some(raw)` parses via quote/escape-aware tokenization (`'...'`, `"..."` with `\"`/`\\` escapes, unquoted `\x` escapes) with no unclosed quotes and yields a non-empty `program`, return `(program, args)`.
  2. `editor` (`$EDITOR`): if `visual` was `None`, empty (`""`), whitespace-only, empty-quoted (`""`/`''`), or had unclosed quotes, evaluate `editor` with the same parser; if valid with non-empty `program`, return `(program, args)`.
  3. Default fallback: return `("nano".to_string(), Vec::new())`.
- `fn parse_editor_command(editor_value: Option<&str>) -> (String, Vec<String>)` delegates to `resolve_editor_command(None, editor_value)` so existing single-input unit tests remain valid.
- `pub fn suspend_for_editor(terminal: &mut TuiTerminal, file_path: &Path) -> RbResult<()>` reads `std::env::var("VISUAL").ok()` and `std::env::var("EDITOR").ok()` and resolves via `resolve_editor_command(visual_env.as_deref(), editor_env.as_deref())`. Terminal suspend/restore and error handling semantics remain unchanged.

### §2.2 Status Messages & Ban on `vi`/`vim`/`nvim` (`src/tui/terminal.rs`, `src/tui/app/actions.rs`, `src/tui/app/mod.rs`)
- In `src/tui/app/actions.rs` (`KeyCode::Char('v')` in `InputMode::Navigate`):
  - Component selected: `status_message = format!("Opening {name} in external editor...")`.
  - No component selected: `status_message = "No component selected to open in external editor".to_string()`.
- In `src/tui/terminal.rs` tests and `src/tui/app/mod.rs` comments:
  - Replace banned `"nvim"` test fixture (`src/tui/terminal.rs:631-635`) with an approved editor (`"  micro   -softwrap  true  "` -> `("micro", vec!["-softwrap", "true"])`).
  - Update `$EDITOR`-only comment in `src/tui/app/mod.rs:639` to reference external editor (`$VISUAL`/`$EDITOR`).
  - Zero standalone `vi`, `vim`, or `nvim` invocations, fallbacks, or test examples remain in `src/` or `tests/`.

## §3 CI, Release Notes Automation & `main` Cutover Contract (`STEP 37C`)

### §3.1 `.github/workflows/ci.yml`
- Under `on.push.branches`, replace `- master` / `- main` with `- main` only (zero `master` branch trigger).
- Preserve `on.pull_request:` (unfiltered), `on.workflow_dispatch:`, `on.schedule: - cron: "37 11 * * 1"`, top-level `permissions: contents: read`, all 3 jobs (`check` across `[ubuntu-latest, macos-latest, windows-latest]`, `security-and-scripts`, `linux-git-build`), and all 40-char pinned action SHAs.

### §3.2 `.github/workflows/release.yml` (`publish:` Job)
- Preserve top-level `permissions: contents: read`, `build:` matrix job, and `publish:` job attributes (`needs: build`, `if: startsWith(github.ref, 'refs/tags/v')`, `runs-on: ubuntu-latest`, `permissions: contents: write`).
- Required step order inside `publish:`:
  1. `Checkout`: `uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2` (required so `CHANGELOG.md` is available in `publish`).
  2. `Download build artifacts`: `uses: actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093 # v4.3.0` (`pattern: release-*`, `merge-multiple: true`, `path: dist`).
  3. `Extract release notes from CHANGELOG.md` (`shell: bash`):
     - Derives `VERSION="${GITHUB_REF_NAME#v}"` and output path `NOTES_FILE="${RUNNER_TEMP}/release-notes.md"`.
     - Uses strictly POSIX `awk` (no GNU-only `gawk` features such as 3-arg `match()`, `gensub()`, or `\s`; strips trailing `\r` via `sub(/\r$/, "")` for CRLF safety).
     - Matches `## [<VERSION>]` at column 0 using literal string comparison (e.g., `substr` / `index`, never unescaped regex interpolation of `<VERSION>` so `.` cannot match arbitrary characters) where `[<VERSION>]` is followed immediately by end-of-line or whitespace (exact version match so `0.1.0` never matches `0.1.0-rc.1`).
     - Captures lines after the matching heading until (excluding) the next `## [` heading or markdown link-reference definition line matching `^\[[^]]+\]:` (e.g., `[0.1.1]: https://...`), trimming leading and trailing blank lines.
     - Fails non-zero (`exit 1`) with an explicit error message to stderr if `CHANGELOG.md` is missing, the `## [<VERSION>]` heading is not found, or the extracted body contains no non-whitespace characters.
  4. `Publish GitHub Release`: `uses: softprops/action-gh-release@da05d552573ad5aba039eaac05058a918a7bf631 # v2.2.2` with:
     - `body_path: ${{ runner.temp }}/release-notes.md`
     - `files: dist/*`
     - Must **not** set `generate_release_notes: true`.

### §3.3 `tests/ci_parity.rs` Guards
- Keep `assert_release_workflow_invariants` compatible with existing synthetic `publish:` unit tests.
- Add `assert_ci_default_branch_is_main(workflow_path: &Path, content: &str)` (called from `ci_parity_workflows_pin_shas_and_define_required_jobs` + dedicated positive/negative tests): parses `on:` -> `push:` -> `branches:` (comment-stripped, LF/CRLF-safe) and asserts `main` is present and `master` is absent.
- Add `assert_release_notes_workflow_invariants(workflow_path: &Path, content: &str)` (called from `ci_parity_workflows_pin_shas_and_define_required_jobs` and `ci_parity_release_workflow_check_handles_crlf_line_endings` + dedicated negative tests): verifies inside `publish:` (in strict order) a 40-char SHA-pinned `actions/checkout`, a `bash` step invoking `awk` on `CHANGELOG.md` writing `${RUNNER_TEMP}/release-notes.md`, and `softprops/action-gh-release` declaring `body_path: ${{ runner.temp }}/release-notes.md` and `files: dist/*` without `generate_release_notes`.
- Add `#[cfg(unix)]` test `ci_parity_release_changelog_extractor_matches_tags_and_rejects_missing`: extracts the actual `run:` script from `.github/workflows/release.yml`'s `Extract release notes from CHANGELOG.md` step and executes it under `bash` against:
  - Real `CHANGELOG.md` for `v<CARGO_PKG_VERSION>`, `v0.1.1`, and `v0.1.0` (non-empty body, no trailing `[0.1.1]:` link lines).
  - Synthetic CRLF `CHANGELOG.md`, `v0.1.0` vs `## [0.1.0-rc.1]` disambiguation, missing version (non-zero exit), and empty section (non-zero exit).

## §4 Documentation, Metadata, `.rocket/` & Release `0.1.2` Contract (`STEP 37D`, `STEP 37E`, `[USER] 37F`)

### §4.1 `Cargo.toml` Metadata & `README.md` / `docs/` Structure (`STEP 37D`)
- `Cargo.toml`: update `[package] description` to `"Terminal UI and CLI workbench for planning application architectures in .rocket/ workspaces"` (factual, zero sales/gimmick copy). Preserve `version = "0.1.1"`, `readme = "README.md"`, `exclude` (retaining `"docs/**"`), `rust-version = "1.88"`, and all dependencies from `STEP 37A`.
- `README.md` (concise entry point per `documentation-policy.md`):
  - Direct factual overview (no marketing copy; color palette is not a headline feature).
  - Git-browsable `## Documentation` index linking relative paths: `[CLI Reference](docs/cli.md)`, `[TUI Guide](docs/tui.md)`, `[Workspace Layout & Themes](docs/workspace-and-themes.md)`, `[External Adapters](docs/adapters.md)`, and `[Changelog](CHANGELOG.md)`.
  - Operational clarity: explicit starting directory/context before Step 1; expected end state and context transition before each subsequent step; strictly **one execution unit per code block** (split `git clone`, `cd`/`cargo install`, each `cargo` validation command, and `sha256sum -c` vs `tar -xzf`); explicit `$PATH` instructions for `~/.cargo/bin` (POSIX shell export/profile + Windows PowerShell); `main` branch references only (zero `master` references); keep `v0.1.1` version tags until `STEP 37E`.
- Categorized single-scope guides (all `(NEW)`):
  - `docs/cli.md`: global flags, all subcommands (`init`, `audit [--strict] [--fail-on-warnings]`, `export`, `push`, `pull`, `component add|edit|remove`, `connect add|remove`), exit codes, and environment variables (`RKTB_POLL_INTERVAL_SECS`, `VISUAL`, `EDITOR` with quote/escape-aware parsing and `nano` default).
  - `docs/tui.md`: 3-pane workbench, focus cycling, focus-aware `+/-` scaling (`List`/`Detail` widths and `Canvas` `Compact`/`Normal`/`Expanded` zoom), CRUD/connect modals, `v` external Markdown editing (`$VISUAL` -> `$EDITOR` -> `nano`), `s` Settings & `t` Theme switcher, `Ctrl+L`/`F5` refresh, `r`/`S` pull & `p` push, `?` help.
  - `docs/workspace-and-themes.md`: `.rocket/` layout, accurate TOML schema (`id` required, remaining fields defaulted via `#[serde(default)]` per `src/model.rs`, plus dual `parent_id` + `kind = "contains"` sub-component invariant and unique `[position]` rules), RON theme search directories and schema (styling documented factually under customization/themes).
  - `docs/adapters.md`: `adapters.toml` resolution and schema, `30s` timeout and `4 MiB` output cap (`src/adapter.rs:15-16`), `push`/`pull` JSON stdin/stdout contracts, `status` values, and reconciliation rules.
- `.rocket/components/docs.toml` & `.rocket/components/docs.md`:
  - Keep standalone top-level component `id = "docs"` (`position = { col = 2, row = 2 }`, no `parent_id`, no `contains` edge, `[[features]]` entry retained).
  - Add `"docs/cli.md"`, `"docs/tui.md"`, `"docs/workspace-and-themes.md"`, `"docs/adapters.md"`, and `"CHANGELOG.md"` to `files`, and reflect them factually in `description` and `.rocket/components/docs.md`.
  - Verify `cargo run --quiet --locked -- --path . audit --strict --fail-on-warnings` prints `No audit findings.` (zero `[ERROR]` including `HierarchyDrift`, and zero `[WARN]`), alongside `test -f` checks for all 4 new `docs/*.md` files.

### §4.2 Patch Release `0.1.2` (`STEP 37E`) & Operator Gate (`[USER] 37F`)
- `STEP 37E`:
  - `Cargo.toml`: bump `version = "0.1.1"` -> `"0.1.2"` (leaving `description` from `STEP 37D` and all dependencies from `STEP 37A` unchanged).
  - `Cargo.lock`: update only `rocket-bench` `version = "0.1.1"` -> `"0.1.2"` with zero unrelated dependency churn.
  - `CHANGELOG.md`: prepend `## [0.1.2] - 2026-12-28` above `## [0.1.1] - 2026-12-14` summarizing `STEP 37A`–`STEP 37D`, and prepend `[0.1.2]: https://github.com/TheInfoMoose/Rocket-Bench/compare/v0.1.1...v0.1.2` above `[0.1.1]: ...`, keeping `## [0.1.1]` and `## [0.1.0]` intact. `ci_parity_release_changelog_extractor_matches_tags_and_rejects_missing` dynamically validates `v0.1.2` extraction via `env!("CARGO_PKG_VERSION")`.
  - `README.md`: update every `v0.1.1` reference to `v0.1.2` (zero remaining `v0.1.1` references).
- `[USER] 37F`: host/GitHub operator actions (outside Neon scope):
  - Rename `master` -> `main` (local branch, push `origin main`, switch GitHub default branch to `main`, delete `origin/master`, update `.tracker/project.toml` `[git] branch = "main"`).
  - Verify live GitHub Actions `CI` passes green on `main` (including `Security Audit & Script Checks` `cargo audit --deny warnings` and `Check (macos-latest)`).
  - Backfill GitHub Release descriptions for `v0.1.1` and `v0.1.0` from `CHANGELOG.md`.
  - Tag and push `v0.1.2` (`git tag -a v0.1.2 -m "Release v0.1.2" && git push origin v0.1.2`) and verify the `Release` workflow publishes `v0.1.2` with extracted `CHANGELOG.md` release notes and all 6 platform assets.

### §4.3 Cross-Step Invariants & Forbidden Boundaries
- `docs/codebase-audit-report.md`, `Rocket Factory.md`, `scripts/*`, `.phased/*`, `.orrery/*`, and `STEPPED_IMPLEMENTATION_PLAN.md` are forbidden to Neon across all Phase 37 steps.
- `unsafe_code = "forbid"` and `rust-version = "1.88"` remain enforced in `Cargo.toml`.

## §5 Nebulous Traceability

| Nebulous ID | Covered By Section(s) | Planned Step(s) / `[USER]` | Notes |
| :--- | :--- | :--- | :--- |
| _(new `STEP 37A` task)_ | `§1.1`, `§1.2`, `§4.3` | `STEP 37A` | Imported into `post_production` on staging |
| _(new `STEP 37B` task)_ | `§2.1`, `§2.2`, `§4.3` | `STEP 37B` | Imported into `post_production` on staging |
| _(new `STEP 37C` task)_ | `§3.1`, `§3.2`, `§3.3`, `§4.3` | `STEP 37C` | Imported into `post_production` on staging |
| _(new `STEP 37D` task)_ | `§4.1`, `§4.3` | `STEP 37D` | Imported into `post_production` on staging |
| _(new `STEP 37E` task)_ | `§3.3`, `§4.2`, `§4.3` | `STEP 37E` | Imported into `post_production` on staging |
| _(operator release gate)_ | `§4.2` | `[USER] 37F` | Host/GitHub branch cutover, release backfill, `v0.1.2` tag |
| `BUG-0082`–`BUG-0085`, `BUG-0090`, `BUG-0096`–`BUG-0098` | — | _(parked in `backlog`)_ | 8 low-severity items remain parked in `backlog` |
