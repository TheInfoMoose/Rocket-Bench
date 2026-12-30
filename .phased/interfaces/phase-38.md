# Phase 38 Authoritative Interface Reference

**Phase goal:** Resolve all 6 targeted backlog defects (`BUG-0096`, `BUG-0097`, `BUG-0098` in `rocket_bench`; `BUG-0090` in `rocket_bench_tui`; `BUG-0099`, `BUG-0100` in `docs`) while strictly enforcing `editor-policy.md`, fold the fixes into unreleased `v0.1.2` `CHANGELOG.md` notes with automated `ci_parity` verification, and gate final `main` push, live CI confirmation, `v0.1.1`/`v0.1.0` release backfills, and `v0.1.2` tag push on `[USER] 38E`.
**Scope:** `rocket_bench` (`src/cli.rs`, `tests/e2e.rs`), `rocket_bench_tui` (`src/tui/terminal.rs`), and `docs` (`docs/cli.md`, `docs/adapters.md`, `docs/tui.md`, `CHANGELOG.md`, `tests/ci_parity.rs`).

## §1 CLI Component CRUD Hardening (`src/cli.rs` — `BUG-0096`, `BUG-0097`, `BUG-0098`)

### §1.1 `resolve_add_grid_pos` Auto-Expansion Collision Avoidance (`BUG-0096`)
- Existing private signature retained:
  ```rust
  fn resolve_add_grid_pos(
      grid: &mut GridConfig,
      occupied: &HashSet<GridPos>,
      explicit_pos: Option<GridPos>,
      parent_pos: Option<GridPos>,
  ) -> RbResult<GridPos>
  ```
- **Explicit position (`explicit_pos == Some(pos)`):** Unchanged — rejects `occupied.contains(&pos)` with `RbError::Validation("grid position ({col}, {row}) is already occupied")` and expands `grid.cols`/`grid.rows` with `checked_add(1)` overflow checks (`"grid column limit reached"` / `"grid row limit reached"`).
- **Auto-placement in-bounds scan (`explicit_pos == None`):** Unchanged — ensures `grid.cols = grid.cols.max(1)`; if `parent_pos == Some(p_pos)`, selects the unoccupied in-bounds cell minimizing `(manhattan_dist, row, col)`; otherwise selects the first unoccupied in-bounds cell in row-major order (`0..grid.rows`, `0..grid.cols`).
- **Auto-expansion when all in-bounds cells are occupied:**
  - Must NEVER return a position present in `occupied` (including positions occupied by pre-existing out-of-bounds components at `row >= grid.rows`).
  - Iteratively expand `grid.rows`:
    1. `old_rows = grid.rows`; `grid.rows = old_rows.checked_add(1).ok_or_else(|| RbError::Validation("grid row limit reached".into()))?`.
    2. If `parent_pos == Some(p_pos)`: scan `c in 0..grid.cols` for `cand = GridPos { col: c, row: old_rows }` where `!occupied.contains(&cand)`, picking the cell minimizing `(c.abs_diff(p_pos.col), c)` (which picks `p_pos.col.min(grid.cols - 1)` first whenever unoccupied). If found, return `Ok(cand)`; if every column in `old_rows` is occupied, continue to the next expanded row.
    3. If `parent_pos == None`: scan `c in 0..grid.cols` in ascending order for the first `cand = GridPos { col: c, row: old_rows }` where `!occupied.contains(&cand)`. If found, return `Ok(cand)`; if every column in `old_rows` is occupied, continue to the next expanded row.
- **Postcondition invariant:** Every `Ok(pos)` returned satisfies `!occupied.contains(&pos)`, `pos.col < grid.cols`, and `pos.row < grid.rows`.

### §1.2 `ComponentCommand::Add` Dangling `Contains` Pruning (`BUG-0098`)
- Before constructing/persisting `candidate_config` in `ComponentCommand::Add`:
  - When `parent == Some(pid)`:
    - Remove all pre-existing `Connection` entries in `candidate_config.connections` where `c.kind == EdgeKind::Contains && c.to == id && c.from != *pid`.
    - Deduplicate any pre-existing duplicate `(from == *pid, to == id, kind == EdgeKind::Contains)` edges so **exactly one** `(pid -> id, EdgeKind::Contains)` edge exists in `candidate_config.connections` (adding one with `label: None` if absent).
  - When `parent == None`:
    - Remove all pre-existing `Connection` entries in `candidate_config.connections` where `c.kind == EdgeKind::Contains && c.to == id`.
  - Preserve all non-`Contains` connections targeting or originating from `id` untouched.
  - Existing `config_changed = candidate_config != project.config` check persists the pruned config whenever any dangling `Contains` edge was removed, preventing `FindingKind::HierarchyDrift` (`[ERROR]`) after `Add`.

### §1.3 `ComponentCommand::{Add, Edit, Remove}` Rollback Failure Propagation (`BUG-0097`)
- Replace all `let _ = ...` ignored rollback calls in `ComponentCommand::Add`, `ComponentCommand::Edit`, and `ComponentCommand::Remove` with explicit rollback error capture matching `ConnectCommand::{Add, Remove}` (`src/cli.rs:880-887,950-957`) and `src/tui/app/actions.rs:732-751`.
- Extract private persistence helpers taking injectable closures (so unit tests can deterministically verify both rollback-succeeds and rollback-fails branches across Linux, macOS, and Windows without OS-specific permission hacks):
  - `Add` rollback failure (when `save_project_config` fails with `err` and rollback `delete_component` fails with `rb_err`):
    - Return `RbError::Io { path: root.join(".rocket").join("components").join(format!("{}.toml", comp.id)), source: std::io::Error::other(format!("failed to save project config after adding component {}: {err} (rollback failed: {rb_err})", comp.id)) }`.
    - If rollback succeeds, return the original `Err(err)`.
  - `Edit` rollback failure (when `save_project_config` fails with `err` and rollback `save_component(&previous)` fails with `rb_err`):
    - Return `RbError::Io { path: root.join(".rocket").join("components").join(format!("{}.toml", previous.id)), source: std::io::Error::other(format!("failed to save project config after editing component {}: {err} (rollback failed: {rb_err})", previous.id)) }`.
    - If rollback succeeds, return the original `Err(err)`.
  - `Remove` rollback failures (collecting every failed rollback into `rollback_errs: Vec<String>` and joining with `"; "`):
    - **Child detach `save_component` failure (`err`)**: roll back all previously written children in reverse order; each failure appends `format!("restore {}: {rb_err}", previous.id)`. If `!rollback_errs.is_empty()`, return `RbError::Io { path: root.join(".rocket").join("components"), source: std::io::Error::other(format!("failed to detach child component {}: {err} (rollback failed: {})", detached.id, rollback_errs.join("; "))) }`; else return `Err(err)`.
    - **`save_project_config` failure (`err`)**: roll back all written children in reverse order; each failure appends `format!("restore {}: {rb_err}", previous.id)`. If `!rollback_errs.is_empty()`, return `RbError::Io { path: root.join(".rocket").join("project.toml"), source: std::io::Error::other(format!("failed to save project config while removing component {id}: {err} (rollback failed: {})", rollback_errs.join("; "))) }`; else return `Err(err)`.
    - **`delete_component` failure (`err`)**: if `config_changed`, attempt `save_project_config(root, &project.config)` (on failure append `format!("restore config: {rb_err}")`); then roll back all written children in reverse order (each failure appends `format!("restore {}: {rb_err}", previous.id)`). If `!rollback_errs.is_empty()`, return `RbError::Io { path: root.join(".rocket").join("components").join(format!("{id}.toml")), source: std::io::Error::other(format!("failed to delete component {id}: {err} (rollback failed: {})", rollback_errs.join("; "))) }`; else return `Err(err)`.
- **Error size invariant:** `std::mem::size_of::<RbError>() < 128` remains unchanged (no new `RbError` variants).

## §2 TUI Default Editor Fallback Chain (`src/tui/terminal.rs` — `BUG-0090`)

### §2.1 Approved Default Candidates & Policy Invariant
- Define in `src/tui/terminal.rs`:
  ```rust
  const DEFAULT_EDITOR_CANDIDATES: [&str; 3] = ["nano", "micro", "scriptui"];
  ```
- **Permanent `editor-policy.md` constraint:** Zero `vi`, `vim`, or `nvim` binary names, fallbacks, comments, or test inputs anywhere in `src/`, `tests/`, or user-facing `docs/`.

### §2.2 Resolution & Execution Contract
- Public signature preserved unchanged:
  ```rust
  pub fn suspend_for_editor(terminal: &mut TuiTerminal, file_path: &Path) -> RbResult<()>
  ```
- Existing internal test helpers preserved for callers/tests (mark `resolve_editor_command` `#[cfg(test)]` since `suspend_for_editor` now delegates to `run_editor_with` and `resolve_editor_command` is private — avoiding `dead_code` warnings under `-D warnings`):
  ```rust
  #[cfg(test)]
  fn resolve_editor_command(visual: Option<&str>, editor: Option<&str>) -> (String, Vec<String>)
  #[cfg(test)]
  fn parse_editor_command(editor_value: Option<&str>) -> (String, Vec<String>)
  ```
  (`resolve_editor_command` delegates to `select_editor` and continues to return `("nano".to_string(), Vec::new())` when neither `visual` nor `editor` parses to a valid command.)
- Add private selection + portable execution helpers in `src/tui/terminal.rs`:
  - `enum EditorSelection { Configured { program: String, args: Vec<String> }, DefaultFallback }`
  - `enum EditorExit { Success, NonZero(String) }`
  - `fn select_editor(visual: Option<&str>, editor: Option<&str>) -> EditorSelection`
    - Returns `EditorSelection::Configured { program, args }` from the first valid `try_parse_editor_command` in order `$VISUAL` -> `$EDITOR`.
    - Returns `EditorSelection::DefaultFallback` when neither parses to a valid command (unset, empty, whitespace-only, empty-quoted, or unclosed quotes).
  - `fn run_editor_with<F>(visual: Option<&str>, editor: Option<&str>, file_path: &Path, spawn: F) -> RbResult<()>` where `F: FnMut(&str, &[String], &Path) -> io::Result<EditorExit>`
    - **If `Configured { program, args }`:** calls `spawn(&program, &args, file_path)` **exactly once** (never falls back to `DEFAULT_EDITOR_CANDIDATES`, even on `ErrorKind::NotFound`).
      - `Ok(EditorExit::Success)` -> `Ok(())`.
      - `Ok(EditorExit::NonZero(status))` -> `Err(RbError::Io { path: file_path.to_path_buf(), source: io::Error::other(format!("editor '{program}' exited with status {status}")) })`.
      - `Err(source)` -> `Err(RbError::Io { path: file_path.to_path_buf(), source })`.
    - **If `DefaultFallback`:** iterates `candidate` over `DEFAULT_EDITOR_CANDIDATES` (`"nano"`, `"micro"`, `"scriptui"`) calling `spawn(candidate, &[], file_path)`:
      - `Ok(EditorExit::Success)` -> `Ok(())` (stops immediately).
      - `Ok(EditorExit::NonZero(status))` -> stops immediately (no fallback) and returns `Err(RbError::Io { path: file_path.to_path_buf(), source: io::Error::other(format!("editor '{candidate}' exited with status {status}")) })`.
      - `Err(err)` if `err.kind() == io::ErrorKind::NotFound` -> tries the next candidate.
      - `Err(err)` for any other `ErrorKind` (e.g., `PermissionDenied`) -> stops immediately (no fallback) and returns `Err(RbError::Io { path: file_path.to_path_buf(), source: err })`.
      - If all 3 candidates return `ErrorKind::NotFound`, returns:
        ```rust
        Err(RbError::Io {
            path: file_path.to_path_buf(),
            source: io::Error::new(
                io::ErrorKind::NotFound,
                "no default editor found (tried nano, micro, scriptui); install nano or set $VISUAL/$EDITOR",
            ),
        })
        ```
- **`suspend_for_editor` terminal safety invariant:** `restore_terminal(terminal)?` runs before `run_editor_with(...)`, and `enable_raw_mode` + `EnterAlternateScreen` + `terminal.clear()` ALWAYS execute before returning any `Err` from `run_editor_with(...)`.

## §3 Documentation Precision & E2E Exit-Code Contracts (`BUG-0099`, `BUG-0100`, `BUG-0090`)

### §3.1 `docs/cli.md` (`BUG-0099` + `BUG-0090` env table)
- `## Exit Codes` table must document all 3 exit codes matching `src/main.rs:7-28`:
  - `0`: Command succeeded (or `audit` completed without failing `--strict` / `--fail-on-warnings`, or `--help` / `--version`).
  - `1`: Runtime failure (post-parse `RbError::InvalidArgument`, I/O or validation error, adapter failure, or `audit` failed under `--strict` / `--fail-on-warnings`).
  - `2`: CLI argument parsing error from `clap` (unknown flag, missing required option/subcommand, or invalid flag value syntax).
- `## Environment Variables` `EDITOR` row must document that when neither `VISUAL` nor `EDITOR` resolves to a valid command, Rocket Bench tries `nano`, then `micro`, then `scriptui` on `NotFound` (reporting an actionable error if none are installed; explicitly configured `VISUAL`/`EDITOR` commands never fall back).

### §3.2 `docs/adapters.md` (`BUG-0100`)
- `## Task Statuses & Reconciliation Rules` must match `reconcile_status_batch` (`src/adapter.rs:160-230`):
  1. Across all active adapters, responses are merged per component ID (unknown component IDs are ignored) and deduplicated by `external_id` (later entries overwrite earlier ones). Only components present in at least one adapter response have their `external_tasks` list replaced; omitted components retain their existing `external_tasks`.
  2. Each component feature is linked (`pushed = true` and `external_id` populated) when a merged task matches the feature's existing `external_id`, or — if `external_id` is unset — when **exactly one** merged task matches the feature's exact `title` (ambiguous duplicate task titles are skipped and left unlinked).
  3. Updated component manifests are persisted to `.rocket/components/<id>.toml`.

### §3.3 `docs/tui.md` (`BUG-0090` doc sync)
- `## External Markdown Editing (\`v\`)` item 3 must document the default fallback chain `nano` -> `micro` -> `scriptui` on `NotFound` (used only when neither `$VISUAL` nor `$EDITOR` resolves to a valid command; explicitly configured commands never fall back) and that an actionable error is shown in the status bar if none of the three are installed.

### §3.4 `tests/e2e.rs` Exit Code Parity
- Verify `CARGO_BIN_EXE_rktb` returns `output.status.code() == Some(2)` for `clap` parse errors (unknown flag `--no-such-flag`, invalid enum value `export --format invalid`, missing required option `component add --name "Missing Id"`) and `output.status.code() == Some(1)` for runtime error cases in `e2e_cli_binary_error_and_invalid_flag_exit_codes`.

## §4 `v0.1.2` Release Notes Update & CI Parity Guard (`CHANGELOG.md`, `tests/ci_parity.rs`)

### §4.1 `CHANGELOG.md` (`0.1.2` Roll-In)
- Crate version remains `0.1.2` (`Cargo.toml`, `Cargo.lock`, and `README.md` are already at `0.1.2`/`v0.1.2` and `v0.1.2` is not yet tagged).
- Update `## [0.1.2] - 2026-12-29` in `CHANGELOG.md`:
  - Keep existing Phase 37 items intact, updating the external Markdown editor bullet under `### Changed` to document the `$VISUAL` -> `$EDITOR` -> `nano` -> `micro` -> `scriptui` fallback chain and actionable missing-editor error.
  - Add `### Fixed` bullets for:
    - CLI `component add` auto-expansion avoiding pre-existing out-of-bounds occupied grid cells and pruning pre-existing dangling `Contains` edges targeting the new component ID.
    - CLI `component add`/`edit`/`remove` propagating multi-file rollback failures inside `RbError::Io` instead of silently discarding them.
    - Documentation accuracy for CLI exit code `2` (`docs/cli.md`) and multi-adapter `external_id` merge/dedup plus unique-title feature linking (`docs/adapters.md`).
  - Preserve `[0.1.2]: https://github.com/TheInfoMoose/Rocket-Bench/compare/v0.1.1...v0.1.2` and `.github/workflows/release.yml` POSIX `awk` compatibility (`## [0.1.2] - ...` at col 0, non-empty body, no compare links inside body).

### §4.2 `tests/ci_parity.rs` Editor Policy Guard
- Add test `ci_parity_no_banned_editor_references_in_src_workflows_or_user_docs` scanning all `.rs` files under `src/`, `README.md`, `CHANGELOG.md`, `.github/workflows/*.yml`, and all user-facing `docs/*.md` files **excluding** the historical `docs/codebase-audit-report.md`:
  - Checks standalone case-insensitive word tokens (bounded by non-alphanumeric, non-`_` characters) against the 3 banned editor names (constructed without raw literals, e.g., `concat!('v', 'i')`, `concat!('v', 'i', 'm')`, `concat!('n', 'v', 'i', 'm')`) so English words like `via`, `view`, `visible` never false-positive and naive grep checks remain clean.
  - Includes a unit-level self-check inside the test verifying the token scanner flags standalone banned tokens while ignoring `via`/`view`/`visible`.
- Existing `ci_parity_release_changelog_extractor_matches_tags_and_rejects_missing` must pass on the updated `## [0.1.2]` section.

## §5 Cross-Step Invariants & Nebulous Traceability

### §5.1 Ownership & `.rocket/` Boundaries
- `.rocket/project.toml` and `.rocket/components/*.toml` require zero structural changes in Phase 38; `rktb --path . audit --strict --fail-on-warnings` must continue exiting `0` with `No audit findings.`.
- `**Nebulous stage:**` stays `post_production`; `BUG-0082`–`BUG-0085` remain parked in `backlog/docs`.
- `scripts/*` and `docs/codebase-audit-report.md` stay in `**Forbidden paths:**`.
- `[USER] 38E` supersedes `[USER] 37F` for final `main` push, live CI confirmation, `v0.1.1`/`v0.1.0` GitHub Release backfills, and `v0.1.2` tag creation/push.

### §5.2 Nebulous Traceability
| Nebulous ID | Covered By Section(s) | Planned Step(s) / `[USER]` |
| :--- | :--- | :--- |
| `BUG-0096` | `§1.1`, `§4.1` | `STEP 38A`, `STEP 38D` |
| `BUG-0097` | `§1.3`, `§4.1` | `STEP 38A`, `STEP 38D` |
| `BUG-0098` | `§1.2`, `§4.1` | `STEP 38A`, `STEP 38D` |
| `BUG-0090` | `§2.1`, `§2.2`, `§3.1`, `§3.3`, `§4.1`, `§4.2` | `STEP 38B`, `STEP 38C`, `STEP 38D` |
| `BUG-0099` | `§3.1`, `§3.4`, `§4.1` | `STEP 38C`, `STEP 38D` |
| `BUG-0100` | `§3.2`, `§4.1` | `STEP 38C`, `STEP 38D` |
| Release cut (`v0.1.2`) | `§4.1`, `§5.1` | `STEP 38D`, `[USER] 38E` |
