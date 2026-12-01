# Rocket Factory — Full-Scope Codebase Audit Report

**Repository:** `Rocket-Factory` (`master` @ `e8b54d0`)  
**Audit Scope:** Full repository (`src/`, `tests/`, `scripts/`, `.github/workflows/`, `Cargo.toml`, `Cargo.lock`, `LICENSE`, `.gitignore`, `README.md`, `Rocket Factory.md`, `STEPPED_IMPLEMENTATION_PLAN.md`, `.phased/`, `.orrery/`, `.tracker/`)  
**Toolchain Verified:** `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `cargo 1.99.1 (5f94df478 2026-08-27)`  
**Audit Mode:** Read-only, static + non-mutating build/lint/test verification (`0` tracked files modified)

---

## 1. Executive Summary & Release Readiness Assessment

### 1.1 Verdicts

| Assessment Dimension | Verdict | Rationale |
|---|---|---|
| **Continued Development Health** | **Good (with targeted tech-debt cleanup needed)** | All workspace static gates pass with zero warnings (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` 131/131), and production Rust code contains **0 `unsafe` blocks**, **0 `#[allow(...)]` attributes**, and **0 `.unwrap()`/`.expect()`/`panic!()`** calls. However, `src/tui/app.rs` (`3,517` lines) has grown into a monolith with duplicated persistence/grid/path logic, post-Phase-14 tracker/plan metadata is out of sync, and `scripts/phased-step.sh` has two High-severity workflow-gate bugs. |
| **Security Posture** | **Conditional Pass (2 High risks require remediation)** | Core input validation (`validate_component_id`, `validate_theme_name`) and `$EDITOR` invocation (`Command::new` without shell) are solid, and git-tracked files contain **0 secrets or local paths**. Two High risks must be fixed before running `rf` on untrusted workspaces or large projects: (1) `default_adapters_path()` falls back to CWD-relative `.rocket/adapters.toml` when `HOME` is unset/empty while `run_tui` auto-executes `sync_pull` on startup; (2) `run_command_with_stdin` risks a >64 KiB pipe deadlock and executes adapters with no timeout or output bounds. |
| **Release Readiness (`crates.io` / git / binary)** | **Not Ready (P0 blockers present)** | `cargo package --locked` and `cargo build --release --locked` succeed cleanly on Linux and all 108 transitive crates carry permissive licenses. However, release distribution is blocked by: missing `docs/**` exclusion in `Cargo.toml` (creating this report would otherwise ship in `.crate`), unset `rust-version` (MSRV) despite Rust `1.88.0` transitive dependencies, `BUG-01` (component list panel never scrolls on overflow), zero automated `CARGO_BIN_EXE_rf` CLI binary tests, and absence of a tag-triggered release workflow or cross-platform CI matrix. |

### 1.2 Severity Breakdown Across All Findings

| Severity | Count | Finding IDs |
|---|---:|---|
| **Critical** | 0 | — |
| **High** | 6 | `SEC-01`, `SEC-02`, `BUG-01`, `SCR-01`, `SCR-02`, `TEST-01` |
| **Medium** | 32 | `ARCH-01`–`ARCH-03`, `BUG-02`–`BUG-16`, `SCR-03`–`SCR-04`, `SEC-03`, `CI-01`–`CI-03`, `PKG-01`–`PKG-02`, `TEST-02`–`TEST-03`, `PERF-01`–`PERF-03`, `META-01` |
| **Low** | 24 | `ARCH-04`–`ARCH-05`, `BUG-17`–`BUG-23`, `SCR-05`–`SCR-07`, `SEC-04`–`SEC-06`, `PERF-04`, `CI-04`–`CI-05`, `PKG-03`, `TEST-04`–`TEST-05`, `DOC-01`–`DOC-02`, `META-02` |
| **Info** | 4 | `ARCH-06`, `ARCH-07`, `PKG-04`, `SEC-07` |
| **Total** | **66** | 62 actionable findings (`High`/`Medium`/`Low`) + 4 informational/baseline entries |

---

## 2. Repository Scope, Architecture & Baseline Verification

### 2.1 Complete Repository Inventory

Line counts below are reconciled using POSIX newline counts (`wc -l`) alongside production vs. `#[cfg(test)]` splits for Rust sources (1-based line numbers in editors show `N + 1` when a file ends with a trailing newline).

#### Rust Source (`src/` — 18 files, `10,860` lines: `5,921` prod / `4,939` test)

| File | Total (`wc -l`) | Prod Lines | Test Lines | Role |
|---|---:|---:|---:|---|
| `src/lib.rs` | 12 | 12 | 0 | Crate root; exports all 10 modules `pub` and re-exports `RfError`, `RfResult` |
| `src/main.rs` | 49 | 49 | 0 | `rf` binary entrypoint; parses `Cli`, reads `RF_POLL_INTERVAL_SECS`, dispatches CLI or `run_tui` |
| `src/error.rs` | 48 | 48 | 0 | `RfError` (`thiserror::Error`, **10 variants**) and `RfResult<T>` |
| `src/model.rs` | 345 | 144 | 201 | Domain schema (`Project`, `ProjectConfig`, `GridConfig`, `Component`, `ComponentKind`, `Connection`, `EdgeKind`, `FeatureItem`, `ExternalTaskRef`, `TaskStatus`, `CardStatus`, `GridPos`) |
| `src/archetype.rs` | 202 | 128 | 74 | `ARCHETYPES` specs, `archetype_for`, `scaffold_component`, `scaffold_sub_component` |
| `src/theme.rs` | 266 | 163 | 103 | RON `Theme`/`ThemePalette` (16 RGB fields), embedded `crt_amber`, `resolve_theme`, `list_available_themes` |
| `src/export.rs` | 220 | 119 | 101 | Read-only formatters: manifest TOML, roadmap Markdown, project JSON, `map_component_type` |
| `src/storage.rs` | 348 | 285 | 63 | `.rocket/` persistence (`init_workspace`, `load_project`, `save_project_config`, `save_component`, `delete_component`), `validate_component_id`, `atomic_write`, `ensure_contained` |
| `src/audit.rs` | 297 | 136 | 161 | `compute_card_status`, `task_progress`, `audit_project` |
| `src/adapter.rs` | 630 | 333 | 297 | `AdaptersFile`, subprocess IPC (`run_command_with_stdin`, `run_push_*`, `run_pull_status`), `push_unpushed_features`, `reconcile_status` |
| `src/cli.rs` | 400 | 221 | 179 | `clap` CLI (`Cli`, `Command`, `ExportKind`), `default_adapters_path`, `execute_command` |
| `src/tui/mod.rs` | 9 | 9 | 0 | Exports all 6 TUI submodules `pub` + re-exports (`App`, `run_tui`, `suspend_for_editor`, etc.) |
| `src/tui/style.rs` | 118 | 83 | 35 | Theme-to-ratatui styles, `status_glyph`, `markdown_line_style` |
| `src/tui/modal.rs` | 976 | 612 | 364 | `ModalState` / `ModalAction` state machine and modal key handlers |
| `src/tui/canvas.rs` | 1,366 | 763 | 603 | `ZoomLevel`, `CanvasViewport`, `card_rect`, `route_orthogonal_edge`, `compute_label_pos`, `render_canvas` |
| `src/tui/ui.rs` | 1,556 | 875 | 681 | 3-column layout, header, component list, detail panel, footer, modal overlay rendering |
| `src/tui/terminal.rs` | 501 | 258 | 243 | Terminal raw-mode/alt-screen lifecycle, `$EDITOR` suspension, `run_tui`, `run_event_loop` |
| `src/tui/app.rs` | 3,517 | 1,683 | 1,834 | Central `App` state, key routing, modal persistence/rollback, grid/collision math, adapter sync |
| **Subtotal (`src/`)** | **10,860** | **5,921** | **4,939** | **54.5% production / 45.5% inline unit tests** |

#### Tests, Build Config, Scripts, CI, Docs & Workflow Metadata

| Path | Scope / Size (`wc -l`) | Git-Tracked | Notes |
|---|---:|---:|---|
| `tests/e2e.rs` | 1,445 lines | 1 | 13 integration/E2E tests (library + `TestBackend`, no `rf` binary invocations) |
| `Cargo.toml` / `Cargo.lock` | 42 lines / v4 lock | 2 | `rocket-factory` v0.1.0, edition 2021; 108 non-root resolved packages |
| `scripts/neon-dispatch` | 51 lines | 1 | Headless `agy` CLI launcher for Neon phased steps |
| `scripts/phased-step.sh` | 616 lines | 1 | Phased workflow gate (`pregate`, `start`, `check`, `commit`, `defer`, `status`, `new-phase`) |
| `.github/workflows/ci.yml` | 77 lines | 1 | `check` + `linux-git-build` jobs on `ubuntu-latest` |
| `README.md` | 312 lines (12,606 B) | 1 | User/CLI/TUI/Theme/Adapter guide (packaged in crate) |
| `Rocket Factory.md` | 25 lines (1,467 B) | 1 | Early design note (excluded in `Cargo.toml:19`) |
| `STEPPED_IMPLEMENTATION_PLAN.md` | 3,469 lines (256,776 B) | 1 | Phased plan covering Phases 1–14 (excluded in `Cargo.toml:20`) |
| `LICENSE` / `.gitignore` | 21 lines / 4 lines | 2 | MIT License (`Copyright (c) 2026 Rocket Factory Contributors`); minimal ignore file |
| `.phased/` | 10 files (141 lines) | 10 | `.gitkeep`, 7 deferred notes (`8B`–`8D`, `11A`–`11D`), 2 reviews (`phase-13.md`, `phase-14.md`) |
| `.orrery/` | 48 disk / 11 tracked | 11 | Tracked configs/roles/skills; 37 gitignored runtime files (`logs/`, `agent_io/`, `checkpoints/`) |
| `.tracker/` | 195 disk / 194 tracked | 194 | `project.toml`, 3 phase dirs, 90 items (`item.toml` + `desc.md` each; 90/90 `closed`), gitignored `.lock` |

### 2.2 Verbatim Non-Mutating Verification Results

All checks below were executed directly on `master` @ `e8b54d0` without modifying tracked repository files:

| Command | Exit | Observed Output / Summary |
|---|---:|---|
| `cargo check --workspace --all-targets` | 0 | `Finished dev profile [unoptimized + debuginfo] target(s)` — 0 errors, 0 warnings |
| `cargo fmt --all -- --check` | 0 | Empty stdout — 0 formatting diffs |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | `Finished dev profile [unoptimized + debuginfo] target(s)` — 0 warnings |
| `cargo test --workspace` | 0 | **131 passed; 0 failed; 0 ignored**: `src/lib.rs` `118 passed` (0.05s), `src/main.rs` `0 passed` (0.00s), `tests/e2e.rs` `13 passed` (0.08s), doc-tests `0 passed` (0.00s). (`cargo test --lib tui`: `86 passed; 0 failed; 32 filtered out`). |
| `bash -n scripts/neon-dispatch scripts/phased-step.sh` | 0 | Empty stdout (`shellcheck` not installed in environment) |
| `cargo metadata --format-version 1 --locked` | 0 | **108** non-root resolved packages; **0** missing licenses; `rust_version: None` on root; transitive `rust-version = "1.88.0"` (`darling*`) / `"1.88"` (`instability`) |
| `cargo tree -d` | 0 | 4 duplicate transitive families: `hashbrown` (`0.15.5`, `0.17.1`), `linux-raw-sys` (`0.4.15`, `0.12.1`) + `rustix` (`0.38.44`, `1.1.6`), `syn` (`2.0.119`, `3.0.10`), `unicode-width` (`0.1.14`, `0.2.0`) |
| `git status --short` | 0 | `?? .agents/teamwork/` (before creating `docs/codebase-audit-report.md`); zero modified or deleted tracked files |

---

## 3. Architecture & Maintainability

### ARCH-01 [Medium] — Monolithic `src/tui/app.rs` & Duplicated Grid/Path Logic
- **Evidence:** `src/tui/app.rs` spans `3,517` lines (`1,683` prod / `1,834` test) and concentrates UI state (`61–81`), adapter sync (`167–275`), tree visibility (`285–395`), grid placement & collision shifting (`504–608, 689–869`), modal persistence/rollback (`948–1458`), and key routing (`1460–1681`).
  - **Duplicated grid expansion:** Inline `cols`/`rows` expansion checks appear in `move_selected_card` (`app.rs:569–576`), `CreateComponent` sub-component (`986–993`) and top-level (`1012–1019`) branches, and `UpdateComponent` (`1137–1144`), despite `App::ensure_grid_contains` existing at `app.rs:814–825`.
  - **Duplicated path-containment:** Canonicalize-and-`starts_with` containment logic is duplicated across 4 locations: `storage::ensure_contained` (`src/storage.rs:70–105`), `theme::resolve_theme` / `list_available_themes` (`src/theme.rs:105–116, 131–156`), `App::reload_component_markdown` (`src/tui/app.rs:138–148`), and `terminal::process_pending_editor_with` (`src/tui/terminal.rs:134–154`).
- **Recommendation:** Split `src/tui/app.rs` into focused submodules (`state`, `grid`, `actions`, `sync`), reuse `ensure_grid_contains` consistently, and expose a single hardened `ensure_contained` helper from `src/storage.rs`.

### ARCH-02 [Medium] — Duplicated CLI vs. TUI Sync Orchestration & Discarded `PushResponse`
- **Evidence:** `cli::execute_command` (`src/cli.rs:133–218`) and `App::sync_pull` / `App::sync_push_selected` (`src/tui/app.rs:167–275`) re-implement adapter sync loops with divergent semantics:
  1. `cli.rs:195–209` (`Pull`) mutates `project` in place and calls `save_component` inside each adapter iteration without deduplication (partial writes persist if adapter #2 fails); `App::sync_pull` (`app.rs:178–208`) clones into `candidate`, deduplicates `updated_ids`, and writes only after all adapters succeed.
  2. `cli.rs:156–171` (`Push`) persists each component inside the outer component loop, causing partial disk state if a later component fails.
  3. Empty `active_adapters` short-circuits in `App` (`app.rs:168–172, 229–233`), whereas `cli.rs:173–179, 211–217` reports `"0 component(s)... across 0 adapter(s)."`.
  4. Both `src/cli.rs:159` and `src/tui/app.rs:248` discard the `PushResponse` (`external_id`, `message`) returned by `adapter::run_push_component`.
- **Recommendation:** Consolidate sync orchestration into `src/adapter.rs` with staged persistence and surface `PushResponse` metadata.

### ARCH-03 [Medium] — Legacy `ComponentKind` Coercion on TUI Edit
- **Evidence:** `ModalState::edit_component` (`src/tui/modal.rs:251–256`) normalizes `comp.kind` via `archetype_for(comp.kind).kind` (`src/archetype.rs:65–74`), mapping legacy variants (`UiView`, `DataStream`, `ServiceCore`, `CliTool`, `Storage` in `src/model.rs:11–24`) to broad archetypes (`Interface`, `Logic`, `Data`). Submitting `EditComponent` writes `candidate.kind = kind;` (`src/tui/modal.rs:491`, `src/tui/app.rs:1111`), silently changing future `export::map_component_type` output (`src/export.rs:29–43`, e.g., `"ui_crate"` → `"interface"`, `"rust_crate"` → `"logic"`/`"data"`).
- **Recommendation:** Preserve original `ComponentKind` unless the user explicitly changes the archetype field.

### ARCH-04 [Low] — `RfError` Overloading (10 Variants)
- **Evidence:** `src/error.rs:4–46` defines 10 variants (`Io`, `InvalidComponentId`, `PathEscape`, `TomlParse`, `TomlSerialize`, `JsonSerialize`, `RonParse`, `NotFound`, `AlreadyExists`, `Adapter`). `RfError::NotFound` is reused for missing CLI flags (`src/cli.rs:118`), `RfError::PathEscape` is reused for theme-name syntax errors (`src/theme.rs:90`), and `RfError::JsonSerialize(#[from] serde_json::Error)` (`src/error.rs:28–29`) labels JSON deserialization failures as serialization errors if propagated with `?`.
- **Recommendation:** Add an `InvalidArgument(String)` / `Validation(String)` variant and rename `JsonSerialize` to `Json` (or drop `#[from]` on serialization-only variants).

### ARCH-05 [Low] — Over-Exposed `pub` Crate Surface & Unused Public Exports
- **Evidence:** `src/lib.rs:1–12` exposes all 10 modules `pub`; `src/tui/mod.rs:1–9` exports all 6 TUI submodules `pub` plus `suspend_for_editor` (only called in `src/tui/terminal.rs:234`). Additionally, `src/tui/canvas.rs:19–20` (`pub const CELL_STRIDE_X`, `CELL_STRIDE_Y`) and `src/tui/canvas.rs:204–206` (`pub fn visible_grid_capacity`) have zero callers anywhere in `src/` or `tests/`. Internal symbols in `src/tui/terminal.rs:19, 38, 47, 61, 79` (`TuiTerminal`, `install_panic_hook`, `enter_terminal`, `restore_terminal`) and `src/tui/app.rs:55–81` (`SyncRequest`, internal `App` fields) are also unnecessarily `pub`.
- **Recommendation:** Narrow internal modules/items to `pub(crate)` before stabilizing `0.x` APIs, and remove dead exports.

### ARCH-06 [Info] — Render-Pass Viewport State Mutation (`src/tui/ui.rs`)
- **Evidence:** `ui::render(frame: &mut Frame, app: &mut App)` (`src/tui/ui.rs:34, 49–78`) sets `app.last_canvas_capacity`, clamps `app.viewport`, and calls `ensure_visible` during rendering. `App::first_unoccupied_grid_pos` (`src/tui/app.rs:694–697`) depends on a prior render having populated `last_canvas_capacity`. This is idiomatic in immediate-mode ratatui apps, though headless callers/tests must render before capacity-dependent placement.

### ARCH-07 [Info] — Dormant `starter_features` Scaffolding Code (`src/archetype.rs`)
- **Evidence:** `ARCHETYPES` (`src/archetype.rs:13–63`) sets `starter_features: &[]` for every entry, leaving the feature-scaffolding loop in `scaffold_component` (`83–93`) dormant.

---

## 4. Correctness, Error Handling & Bugs

### 4.1 TUI Bugs (`src/tui/`)

| ID | Severity | Location | Defect & Impact |
|---|---|---|---|
| **BUG-01** | **High** | `src/tui/ui.rs:190–260` | **`render_component_list` uses stateless `List` without `ListState`:** Builds `Vec<ListItem>` for all visible rows (`215–254`), styles `row_idx == app.selected_index`, and calls `frame.render_widget(list, area)` (`259`). `ListState` is unused across `src/`. When visible items exceed `area.height.saturating_sub(2)`, moving selection below the fold highlights off-screen rows without scrolling. **Fix:** Use `render_stateful_widget` with `ListState`. |
| **BUG-02** | **Medium** | `src/tui/app.rs:801–811` | **`find_proximity_grid_pos` infinite loop at `u16::MAX`:** When the current grid is full, `extra_col = extra_col.saturating_add(1)` inside `loop` (`802–811`) stalls forever at `u16::MAX` if `cols == u16::MAX` or all columns on `anchor.row` up to `u16::MAX` are occupied. **Fix:** Use `checked_add(1)`, scan fallback rows, or return `Option<GridPos>`. |
| **BUG-03** | **Medium** | `src/tui/app.rs:1158–1209` | **`UpdateComponent` partial disk write lacks rollback:** Persists `candidate` (`1159`), optional `sub_comp` (`1161`), and optional `cfg` (`1164`). If `sub_comp` or `cfg` fails after `candidate` succeeds, the `Err` branch (`1199–1208`) leaves `self.project` unchanged in memory without rolling back `candidate` (or deleting `sub_comp`) on disk. **Fix:** Restore previous component and delete `sub_comp` on partial failure. |
| **BUG-04** | **Medium** | `src/tui/app.rs:1088–1212` | **`UpdateComponent` omits `clamp_selection()` under `GapsOnly`:** Adding a feature (`1116–1129`) transitions a component from `Gap` to `Planned`, removing it from `visible_component_indices()` under `ListFilter::GapsOnly`. Because `clamp_selection()` is omitted (unlike `212, 267, 362, 1309, 1412`), editing the last visible item leaves `selected_index` out of bounds. |
| **BUG-05** | **Medium** | `src/tui/app.rs:325–346` | **Disconnected `parent_id` cycle hides components:** `visible_component_indices` initiates DFS only from components whose `parent_id` is `None` or missing from `existing_ids` (`336–340`). A cycle (`A -> B -> A`) hides all members from list and canvas while `gap_count()` (`277–283`) still counts them. |
| **BUG-06** | **Medium** | `src/tui/app.rs:651–666, 1252–1261, 1425–1456` | **`confirm_connect` ignores `EdgeKind`; deleting `Contains` leaves `parent_id`:** `confirm_connect` (`654`) matches `conn.from == source_id && conn.to == target_id` without checking `conn.kind`, deleting an existing non-`DependsOn` edge instead of adding `DependsOn`. Furthermore, neither `confirm_connect` (`655–656`) nor `DeleteConnection` (`1425–1456`) clears `to.parent_id` when deleting a `Contains` edge (unlike `UpdateConnection` at `1252–1261`). |
| **BUG-07** | **Medium** | `src/tui/canvas.rs:441, 486, 530–540, 651–665, 697–706` | **Unicode display width ignored in `canvas.rs`:** `truncate_text`, `compute_label_pos`, `badge_len`, and per-char cell placement (`buf.cell_mut((x, ly))`) use `chars().count()` and 1-column increments instead of terminal display width (`unicode_width` / `Line::width`), unlike `ui.rs:158–184`. Wide (CJK/emoji) or combining chars overflow cards and corrupt adjacent cells. |
| **BUG-08** | **Medium** | `src/tui/canvas.rs:587–667, 430–528` | **Overlapping edges/labels overwrite each other; blocked `lx` drops labels:** Edges overwrite shared corridor cells and highlight styles without junction glyphs; label placement (`628–665`) checks `segment_cells` and `visible_cards` but not previously placed labels; and `compute_label_pos` lacks canvas occupancy info, causing `render_canvas` (`638–640`) to drop labels whenever `(lx, ly)` hits another edge or card. |
| **BUG-09** | **Medium** | `src/tui/terminal.rs:61–66, 87–89, 207–210` | **`run_tui` error masking & `suspend_for_editor` partial restore failure:** `run_tui` returns `loop_result.and(restore_result)` (`210`), discarding terminal-restore errors when `run_event_loop` fails; `restore_terminal` (`62–64`) aborts on `disable_raw_mode()?` without leaving alternate screen or showing cursor; `suspend_for_editor` (`87–89`) enables raw mode without rolling back if `EnterAlternateScreen` fails. |
| **BUG-10** | **Medium** | `src/tui/app.rs:202, 259, 578, 668, 843, 1026, 1157, 1266, 1338, 1363, 1438` | **Missing `.rocket/` silently turns mutations into in-memory edits:** Every save branch gates disk persistence on `if self.root.join(ROCKET_DIR).exists()`. If `.rocket/` is missing or deleted mid-session, edits, moves, connections, deletes, theme changes, and pulls silently succeed without saving or warning. |
| **BUG-17** | **Low** | `src/tui/app.rs:619–620, 212, 267, 362, 1309`; `src/tui/ui.rs:416–421` | **Unclamped `detail_scroll` & stale offset:** `detail_scroll` increments up to `u16::MAX` without clamping to wrapped detail content height, and is not reset to `0` when `clamp_selection()` changes selection on collapse or sync. |
| **BUG-18** | **Low** | `src/tui/app.rs:1473, 1485–1672` | **`E`/`D` single-edge limit & inconsistent mode guards:** `E` (`1519–1524`) edits only the first outgoing connection; `D` (`1569–1581`) deletes only the first outgoing or fallback incoming connection. Among action/modal keys, only `a` (`1492`, alongside `Space`/`Enter` at `1672`) checks `self.mode == InputMode::Navigate`; `q` (`1473`) quits from `MoveCard`/`Connect`, `r`/`S`/`p` (`1636–1652`) reset `self.mode` to `Navigate` even from `MoveCard`/`Connect` (`p` resets at `1644` before its `else` at `1649`), whereas `e`/`E`/`d`/`D`/`c`/`v` (`1504–1635`) `else` error branches overwrite `status_message` while staying in `MoveCard`/`Connect`. |
| **BUG-19** | **Low** | `src/tui/app.rs:847–866, 1396–1405` | **Non-atomic multi-file saves in collision shifting & child detachment:** `resolve_visible_collisions_for` writes moved cards before `save_project_config`; `DeleteComponent` deletes the parent (`1379`) before saving detached children (`1396–1405`). Failures leave disk partially updated. |
| **BUG-20** | **Low** | `src/tui/canvas.rs:260–288, 314–399` | **Touching/overlapping card routing & unchecked `u16` `+ 1`:** Touching/overlapping card pairs reverse `start`/`end` coordinates inside cards (e.g., `▲` fallback at `281–287`); `route_orthogonal_edge` uses unchecked `+ 1` at `314..392` instead of `saturating_add(1)`. |

### 4.2 Core, Storage, Adapter, Audit, Export & CLI Bugs

| ID | Severity | Location | Defect & Impact |
|---|---|---|---|
| **BUG-11** | **Medium** | `src/storage.rs:239–283` | **`load_project` omits duplicate-ID & filename-stem checks:** Reads all `*.toml` in `.rocket/components/` and loads `{component.id}.md` without verifying `file_stem == component.id` or uniqueness of `component.id`. Mismatched/duplicate files create duplicate entries in `Project.components` and break `save_component`/`delete_component` (`NotFound` on mismatched stem). |
| **BUG-12** | **Medium** | `src/storage.rs:25–68, 146–163` | **`atomic_write` & two-file `save_component` durability gaps:** `atomic_write` uses predictable `{file_name}.tmp.<pid>` (`41`) opened with `File::create` (`44`, no `O_EXCL`, risking same-process races or symlink truncation) and omits parent directory `fsync` after `rename`. `save_component` (`159–161`) writes `.toml` and `.md` sequentially with no rollback if `.md` fails. |
| **BUG-13** | **Medium** | `src/adapter.rs:117–144` | **`reconcile_status` multi-adapter overwrite:** Line `125` assigns `component.external_tasks = entry.tasks.clone()`, clobbering tasks pulled from earlier active adapters (and duplicate `component_id` entries inside one response overwrite each other while inflating `components_updated`). Auto-linking (`132`) also relies on unattributed `task.title == feature.title`. |
| **BUG-14** | **Medium** | `src/adapter.rs:258–312` | **`push_unpushed_features` partial-failure retry duplication & dropped IDs:** Marks `feature.pushed = true` only after all features and adapters succeed (`298–306`); a failure on feature #2 or adapter #2 leaves feature #1 `pushed = false`, causing duplicate external pushes on retry. Line `290–292` also discards `external_id`s from secondary adapters. |
| **BUG-15** | **Medium** | `src/audit.rs:12–16, 72–135` | **`audit_project` structural blind spots:** Checks only `UntrackedComponent`, `UnpushedFeatures`, and `DanglingConnection`. Misses `parent_id` cycles (which hide components in TUI), dangling `parent_id`, duplicate component IDs (`ids` HashSet silently collapses them at `74–78`), self-connections (`conn.from == conn.to`), out-of-bounds/overlapping `GridPos`, `0x0` `GridConfig`, and `Contains`/`parent_id` drift. |
| **BUG-16** | **Medium** | `src/model.rs:64–120` | **Missing `#[serde(default)]` & unvalidated `0x0` `GridConfig`:** In `Component` (`80–98`), only `parent_id` has `#[serde(default)]` (and `relative_path` is `Option`); `ProjectConfig` (`112–120`), `FeatureItem.pushed` (`68`), and `Connection.kind` (`76`) also omit `#[serde(default)]`, breaking minimal hand-authored TOMLs. `GridConfig` (`100–110`) accepts `cols = 0` or `rows = 0`, blocking card creation when `last_canvas_capacity` is unset/smaller. |
| **BUG-21** | **Low** | `src/export.rs:15–27, 45–118` | **Export manifest omissions & unescaped Markdown:** `ComponentManifestExport` (`15–27`) omits `parent_id`/`position` and mixes `Contains` edges into `dependencies` (`50–60`). `export_roadmap_markdown` (`78–114`) does not escape `|`, `\r`/`\n`, or backticks in project/component/feature fields, and `export_project_json` (`116–118`) omits a trailing newline. |
| **BUG-22** | **Low** | `src/adapter.rs:185–189, 221–230` | **`run_push_component` & lossy UTF-8:** `run_push_component` validates `component_id` for `TomlManifest` (`222`) and `Json` (`225–227`) but skips existence validation for `MarkdownRoadmap` (`223`). `run_command_with_stdin` (`185, 189`) decodes `stdout`/`stderr` with `from_utf8_lossy`, masking invalid UTF-8 bytes as `U+FFFD`. |
| **BUG-23** | **Low** | `src/main.rs:17, 30–34`; `src/cli.rs:117–126` | **CLI exit cast, silent env parse & ignored flag:** `ExitCode::from(output.exit_code as u8)` (`main.rs:17`) truncates `i32`; `RF_POLL_INTERVAL_SECS` (`30–34`) silently treats invalid/`0` values as disabled with no warning; `rf export --format manifest` without `--component` returns `NotFound` (`cli.rs:118`), while `--component` on `roadmap`/`json` (`124–125`) is silently ignored. |

### 4.3 Script Bugs (`scripts/phased-step.sh`, `scripts/neon-dispatch`)

| ID | Severity | Location | Defect & Impact |
|---|---|---|---|
| **SCR-01** | **High** | `scripts/phased-step.sh:430` | **Unanchored `grep -qF "  ${p}"` in `defer`:** Pre-existing dirty check runs `if grep -qF "  ${p}" "${SNAP}/tree"; then`. Without end-of-line anchoring, dirty `src/foo.rs_bak` or `src/foo.rs/sub` falsely matches `src/foo.rs`, classifying a clean-before-start `ALLOWED_FILES` path as `MANUAL`, leaving edits unrestored, and exiting `1`. |
| **SCR-02** | **High** | `scripts/phased-step.sh:294–307, 420, 479, 596` | **Bypassable `read_amendment()` gate check & suppressed process-substitution exit:** Substring blocklist (`300`: `"|| true"`, `"||true"`, `"|| :"`, `"; true"`, `"set +e"`, `"2>/dev/null ||"`) is bypassable via spacing (`||  true`, `||:`, `;true`, `||  :`) or alternate zero-exit tails (`; :`, `; echo ok`, `&& true ||  :`) while preserving `base_gate in gate` (`299`), causing `bash -c "$EFFECTIVE_GATE"` (`596`) to exit `0` even when `BASE_GATE` fails. Furthermore, `done < <(read_amendment)` (`479`) suppresses non-zero Python exit codes under `set -euo pipefail`. |
| **SCR-03** | **Medium** | `scripts/phased-step.sh:171–174, 258–261` | **Swallowed `.tracker/` TOML/I/O exceptions:** `except Exception: continue` in `new-phase` (`173`) and `find_task()` (`260`) silently skips malformed `item.toml` files, dropping `TASK_ID` during `commit` (`571`, leaving tasks open and omitting commit prefix) or omitting `item` in `.orrery/phase.toml`. |
| **SCR-04** | **Medium** | `scripts/phased-step.sh:556` | **Loose `git log --grep` on empty rerun:** `PREV="$(git log -n1 --format=%h -F --grep="STEP ${STEP_ID}: " HEAD)"` searches both subject and commit body, so an earlier commit mentioning `"STEP <ID>: "` in its body falsely marks an uncommitted step `committed-earlier`. |
| **SCR-05** | **Low** | `scripts/phased-step.sh:193` | **Non-atomic `.orrery/phase.toml` write:** `out.write_text(...)` overwrites in place instead of staging a sibling temp file and using `os.replace()`. |
| **SCR-06** | **Low** | `scripts/phased-step.sh:133, 216, 218, 229, 246, 269, 361, 422, 438, 468, 485, 489` | **GNU/Bash 4+/Python 3.11+ portability & parser quirks:** Uses GNU `find -printf` (`269`), GNU `sha256sum`, Bash 4+ `mapfile -t`, Python 3.11+ `tomllib`; `:216` breaks on backticked `ALLOWED_FILES`, `:218` matches `Cargo.lock` substring in comments, and `:438` `\|\| true` ignores `git diff --no-index` I/O errors (`exit > 1`). |
| **SCR-07** | **Low** | `scripts/neon-dispatch:24–25, 43–44` | **`neon-dispatch` argument & flag expansion quirks:** `${2:?...}` (`24–25`) rejects empty `--note ""` with bash parameter-expansion exit `1` instead of usage exit `2`; `${NEON_FLAGS:---dangerously-skip-permissions}` (`44`) overrides intentional empty `NEON_FLAGS=""` and splits quoted spaces via `read -r -a`; 1s UTC log timestamp (`43`) can collide on sub-second retries. |

---

## 5. Security, `unsafe` Code, Input/FS/Process Handling & Dependency Risks

### SEC-07 [Info] — Clean Baseline Controls Verified
- **`unsafe` code:** `0` occurrences across all 18 files in `src/`.
- **Lint suppressions / panics:** `0` `#[allow(...)]` attributes, `0` `TODO`/`FIXME` comments, and `0` `.unwrap()`, `.expect()`, or `panic!()` calls in production (non-`#[cfg(test)]`) code.
- **Secrets & local paths:** `git grep` across all tracked files (code, docs, plans, `.tracker/`, `.orrery/`, `.phased/`, `scripts/`) found **0 credentials, private IPs, or local host paths** (only `testuser@example.com` and `192.0.2.10` test placeholders).
- **`$EDITOR` invocation & `.md` containment:** `src/tui/terminal.rs:85, 114–154` passes `$EDITOR` directly to `Command::new` (no shell interpolation), validates component IDs, checks `symlink_metadata()`, and canonicalizes `.md` paths against `components/` before editing.
- **Dependency licenses:** Across all **108** non-root packages in `Cargo.lock`, **0** have missing licenses and **0** are strict copyleft (`GPL`-only/`AGPL`-only/`LGPL`-only); the single `MIT OR Apache-2.0 OR LGPL-2.1-or-later` entry (`r-efi 6.0.0`, UEFI dev-dep tree via `getrandom 0.4.3` → `tempfile 3.27.0`) permits disjunctive `MIT`/`Apache-2.0` selection.

### SEC-01 [High] — Arbitrary Command Execution via `default_adapters_path()` Fallback & Startup Auto-Pull
- **Locations:** `src/cli.rs:67–74`, `src/main.rs:7–9`, `src/tui/terminal.rs:199–203, 244–254`, `src/adapter.rs:151–157`.
- **Evidence:** Whenever `--adapters-file` is omitted (`src/main.rs:7–9`), `default_adapters_path()` (`src/cli.rs:67–74`) falls back to CWD-relative `.rocket/adapters.toml` if `HOME` is unset or empty. On TUI launch, `run_tui` (`src/tui/terminal.rs:199–203`) immediately runs `app.sync_pull(adapters_path)` without confirmation whenever `active_adapters` is non-empty (and repeats it on `poll_interval` at `244–254`).
- **Impact:** Launching `rf` (or `rf pull`/`push`) in an untrusted repository in any `HOME`-less environment (CI containers, `env -i`, systemd sandboxes) executes arbitrary commands from `.rocket/adapters.toml` automatically. Also note `.rocket/adapters.toml` ignores `--path`.
- **Recommendation:** Remove the CWD `.rocket/adapters.toml` fallback from `default_adapters_path()` and require explicit trust/confirmation (`--adapters-file` or interactive prompt) before running workspace-local or startup adapter commands.

### SEC-02 [High] — `run_command_with_stdin` Pipe Deadlock, Missing Timeout & Unbounded Buffering
- **Location:** `src/adapter.rs:146–190`.
- **Evidence:** `run_command_with_stdin` writes `stdin_payload` synchronously via `stdin.write_all(...)` (`162–171`) *before* `child.wait_with_output()` (`173`) starts draining `stdout`/`stderr`. It has **no execution timeout** and **no output byte limit**.
- **Impact:** If `stdin_payload` and child `stdout`/`stderr` exceed OS pipe buffers (~64 KiB on Linux) concurrently, parent and child deadlock permanently. A stalled or verbose adapter hangs the CLI or TUI (blocking `Ctrl+C`) or exhausts memory.
- **Recommendation:** Stream `stdin` in a scoped thread while draining `stdout`/`stderr` concurrently with bounded buffers and a configurable timeout (killing the child on expiry).

### SEC-03 [Medium] — Asymmetric Symlink Validation in `storage::load_project` & Dangling Symlink Blindness
- **Location:** `src/storage.rs:70–105, 203, 245–268`.
- **Evidence:** `load_project` calls `ensure_contained` on `{component.id}.md` (`265–268`), **but reads `.rocket/project.toml` (`203`) and `.rocket/components/*.toml` (`245–258`) directly** without calling `ensure_contained` or checking regular-file type. Additionally, `ensure_contained` (`93`) gates canonicalization on `resolved.exists()`, which returns `false` for dangling symlinks.
- **Impact:** Symlinks `.rocket/project.toml -> /outside/file` or `.rocket/components/evil.toml -> /outside/secret.toml` are followed and ingested into `Project` (and potentially exported or piped to adapters); a symlinked directory ending in `.toml` aborts `load_project` with `IsADirectory`.
- **Recommendation:** Enforce `ensure_contained` and regular-file checks for `project.toml` and `*.toml` reads in `load_project`, and check `resolved.symlink_metadata().is_ok()` in `ensure_contained`.

### SEC-04 [Low] — `parse_editor_command` Splits Quoted `$EDITOR` Paths With Spaces
- **Location:** `src/tui/terminal.rs:68–85`.
- **Evidence:** `raw.split_ascii_whitespace()` (`70`) splits `$EDITOR` without quote handling, breaking quoted paths/arguments containing spaces (e.g. `EDITOR='"/path/with spaces/code" --wait'`). No shell injection risk since `Command::new(&program)` (`85`) does not invoke a shell.

### SEC-05 [Low] — Unsanitized Control Characters in Terminal Rendering & Modal Input
- **Locations:** `src/tui/ui.rs:100–114, 238–252, 296–415, 563–829`, `src/tui/canvas.rs:616–622, 651–665, 691–751`, `src/tui/modal.rs:357–368`.
- **Evidence:** Strings loaded from `.rocket/` or external adapter JSON are rendered without stripping C0/C1 control characters (`\x1b`, `\r`, `\x07`, `\t`), and `modal::is_printable_char` (`modal.rs:357–368`) does not filter `c.is_control()`.
- **Recommendation:** Strip/replace `char::is_control` on rendered strings (preserving line breaks only where `.lines()` splits) and reject `c.is_control()` in `is_printable_char`.

### SEC-06 [Low] — `theme.rs` Unbounded `.ron` Reads & Symlinked `search_dirs`
- **Location:** `src/theme.rs:70–162`.
- **Evidence:** `load_theme_file` (`70–79`) reads `.ron` files without a size cap. `resolve_theme` (`105–116`) and `list_available_themes` (`131–156`) canonicalize `dir` before checking `starts_with(&canon_dir)`, so if `.rocket/themes` itself is a symlink outside the workspace, containment passes relative to the external target.

---

## 6. Test Coverage, Verification Gaps & CI/Tooling Health

### 6.1 Test Distribution (131 Total: 118 Unit + 13 E2E, 0 Ignored)

| Module / File | `#[test]` Count | Coverage Assessment |
|---|---:|---|
| `src/tui/app.rs` | 32 | Strong key/modal/grid/rollback coverage; misses `UpdateComponent` partial rollback (`BUG-03`), `GapsOnly` selection clamp (`BUG-04`), `parent_id` cycles (`BUG-05`), `u16::MAX` grid (`BUG-02`), missing `.rocket/` (`BUG-10`) |
| `src/tui/ui.rs` | 18 | Multi-resolution layout & modal snapshots; misses list overflow scrolling (`BUG-01`), `detail_scroll > 0` (`BUG-17`), control chars (`SEC-05`) |
| `src/tui/canvas.rs` | 16 | Anchor/compact/L-bend/label clipping; misses `◀`/`▲` routing, touching/overlapping cards (`BUG-20`), colliding labels/edges (`BUG-08`), wide Unicode (`BUG-07`) |
| `tests/e2e.rs` | 13 | Good library/`TestBackend`/persistence coverage; **0 `CARGO_BIN_EXE_rf` binary tests** |
| `src/tui/modal.rs` | 9 | State transitions/validation/edge preview; misses control-char key events |
| `src/tui/terminal.rs` | 9 | Editor/sync helpers; **0 tests for `run_tui`, `run_event_loop`, `enter_terminal`, `restore_terminal`, `suspend_for_editor`, panic hook** |
| `src/adapter.rs` | 8 | Happy paths + multi-adapter push; misses >64 KiB pipe payload, spawn failure, malformed JSON, `MarkdownRoadmap`/`Json` push, unknown `component_id` pull |
| `src/theme.rs` | 5 | Defaults/overrides/file symlink; misses `RonParse`, missing file, symlinked `search_dirs` |
| `src/model.rs` | 4 | Roundtrips/`parent_id`/lookup; misses `component_mut`, `0x0` `GridConfig`, omitted-field TOML errors |
| `src/archetype.rs` | 3 | All 11 variants & scaffolding; dormant `starter_features` loop uncovered |
| `src/audit.rs` | 3 | `card_status`, progress, gap/dangling `to`; misses `UnpushedFeatures` warnings & dangling `conn.from` |
| `src/cli.rs` | 3 | Basic `Init`/`Export`/`Audit`/`Push`; misses `default_adapters_path()`, manifest missing `--component`, `--adapter` override, `Pull` unit test |
| `src/export.rs` | 3 | Manifest/Roadmap/JSON basics; misses `NotFound`, zero-gap roadmap, `pushed: true`, Markdown escaping, 9/11 `ComponentKind` variants |
| `src/storage.rs` | 3 | Roundtrip/ID validation/delete; **misses `AlreadyExists`, `NotFound`, `TomlParse`, missing `components/`/`.md`, and symlink escapes** |
| `src/tui/style.rs` | 2 | Partial `card_border_color` (2/5) & `markdown_line_style` (3/5); misses `status_glyph` |
| `src/main.rs`, `src/error.rs`, `src/lib.rs`, `src/tui/mod.rs` | 0 | **0 tests** for `Cli::parse`, `RF_POLL_INTERVAL_SECS`, `ExitCode`, `RfError` formatting |

### 6.2 Key Testing Findings

- **TEST-01 [High] — Zero `CARGO_BIN_EXE_rf` Binary Subprocess Tests (`src/main.rs:1–50`, `tests/e2e.rs`):** `tests/e2e.rs` calls library functions directly without spawning the compiled `rf` binary, leaving `clap` parsing, `default_adapters_path()`, `RF_POLL_INTERVAL_SECS`, stderr error formatting, and `ExitCode` mapping unverified by `cargo test` (only lightly touched by CI's 5-command smoke script).
- **TEST-02 [Medium] — `terminal.rs` Runtime & Event Loop Untested (`src/tui/terminal.rs:38–66, 79–104, 191–257`):** Terminal raw-mode setup/teardown, panic hook, `$EDITOR` suspend/resume, startup pull error banner, `KeyEventKind::Press` filtering, and `poll_interval` auto-sync have zero automated tests.
- **TEST-03 [Medium] — `storage.rs` Error Paths & Symlink Escapes Untested (`src/storage.rs:25–284`):** Only 3 unit tests exist; `ensure_contained` has zero unit tests in `storage.rs`.
- **TEST-04 [Low] — Core Module Branch Gaps:** Untested error/variant branches across `cli.rs`, `adapter.rs`, `audit.rs`, `export.rs`, `model.rs`, `theme.rs`, `error.rs`, and `tui/style.rs` (detailed in table above).
- **TEST-05 [Low] — Brittle `tests/e2e.rs` Assertions & Unix-Only `sh -c` Mocks:** `e2e_readme_documents_release_build_and_tui_features` (`tests/e2e.rs:1392–1445`) couples `cargo test` to exact `README.md` headings/table syntax; `:983–989` and `:1019–1021` hardcode `Tab`×5 and `Right`×4/`Left`×4 counts; `:398–400` assumes sort adjacency; `:583–598` duplicates `:1339–1354`; and mock adapters across `tests/e2e.rs:48–70, 491–518`, `src/adapter.rs`, and `src/cli.rs` spawn `sh -c` with single-quoted path interpolation (Unix-only, breaks on `'` in `TMPDIR`).

### 6.3 CI & Tooling Health (`.github/workflows/ci.yml`, `.gitignore`)

- **Positives:** Top-level `permissions: contents: read` (`:11–12`), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo package --locked`, `cargo build --release --locked`, `cargo install --git ... --locked`, and CLI smoke tests (`--help`, `init`, `audit --strict`, `export json/roadmap`).
- **CI-01 [Medium] — Mutable Tag-Pinned Actions (`ci.yml:22, 25, 30, 51, 54, 57`):** Uses `actions/checkout@v4`, `dtolnay/rust-toolchain@stable`, and `Swatinem/rust-cache@v2` instead of immutable 40-char commit SHAs (and `@stable` floats over time).
- **CI-02 [Medium] — Missing Security, Doc & Script-Lint Checks (`ci.yml:15–43`):** No `cargo audit` / `cargo deny` (nor `schedule:` trigger), no `cargo doc --no-deps`, and no `bash -n` / `shellcheck` on `scripts/*`.
- **CI-03 [Medium] — No Cross-Platform CI Matrix & No Release Workflow (`ci.yml:17, 46`):** Runs solely on `ubuntu-latest` (macOS/Windows unverified; code relies on `$HOME`, `vi`, and `sh -c` tests) and has no `v*` tag-triggered release artifact/checksum workflow.
- **CI-04 [Low] — Inconsistent `--locked` Flags (`ci.yml:36, 39`):** `cargo clippy` and `cargo test` in `check` omit `--locked`, unlike `package`, `build`, and `install`.
- **CI-05 [Low] — Incomplete `.gitignore` (`.gitignore:1–5`):** Omits `.agents/` (observed live as untracked `?? .agents/teamwork/`), `.DS_Store`, `*.swp`, and `*~`.

---

## 7. Performance & Resource Usage

| ID | Severity | Location | Finding & Impact |
|---|---|---|---|
| **PERF-01** | **Medium** | `src/tui/terminal.rs:234–254`, `src/tui/app.rs:167–275` | **Synchronous adapter subprocesses freeze UI thread:** `process_pending_sync` (`terminal.rs:235`) and `poll_interval` auto-sync (`244–254`) run `sync_pull` / `sync_push_selected` synchronously on the UI loop, freezing rendering and keyboard input (including `Ctrl+C`) until external commands exit. **Fix:** Run syncs on a background thread via `mpsc` channel. |
| **PERF-02** | **Medium** | `src/tui/ui.rs:75, 205, 229, 272`, `src/tui/canvas.rs:573, 582, 628–665, 690`, `src/tui/app.rs:285–287, 325–346`, `src/model.rs:137–142` | **Redundant per-frame allocations & $O(N^2)$ traversals:** `visible_component_indices()` allocates multiple `HashSet`/`Vec`s with $O(N^2)$ scans and is called **5 times per frame** (`ui.rs:75, 205, 272`, `canvas.rs:573, 582`). `Project::sub_components()` allocates a `Vec<&Component>` on every call (`app.has_sub_components` at `app.rs:286` called per row at `ui.rs:229`, and `.len()` per card at `canvas.rs:690`). `component_depth()` (`ui.rs:125–145`) allocates a `HashSet` per row, and `render_canvas` checks `segment_cells.contains(...)` (`canvas.rs:630`) via linear `Vec` scan per label cell. **Fix:** Cache/compute frame indices and child counts once per frame; use `HashSet<(u16, u16)>` or 2D occupancy grid. |
| **PERF-03** | **Medium** | `src/tui/app.rs:178, 194, 241`, `src/adapter.rs:323` | **Full `Project` deep clone & full-project JSON serialization per sync:** `sync_pull` (`178`) and `sync_push_selected` (`241`) deep-clone the entire `Project` (including all `markdown_body` strings) on every sync/poll tick, and `run_pull_status` (`adapter.rs:323`) re-serializes `Project` JSON per adapter. (`updated_ids` at `app.rs:194` also deduplicates via linear `Vec::contains`.) |
| **PERF-04** | **Low** | `src/tui/terminal.rs:221–255` | **Unconditional 10 Hz idle redraw & single-event draining:** `run_event_loop` calls `terminal.draw(...)` every 100 ms `event::poll` timeout even when idle, and processes only 1 event per frame draw. **Fix:** Track a `dirty` flag and drain pending events before redrawing. |

---

## 8. Documentation, Project Plans, Workflow Metadata & Packaging

### 8.1 `Cargo.toml` & `LICENSE` Packaging Readiness
- **Verified aligned:** `Cargo.toml:6` (`license = "MIT"`) matches `LICENSE:1–22`; `Cargo.toml:8` repository URL matches `README.md:15, 21`.
- **PKG-01 [Medium] — Unset `rust-version` (MSRV) (`Cargo.toml:1–21`, `Cargo.lock:3`):** `Cargo.toml` omits `rust-version` (`cargo metadata` reports `rust_version: None`) even though `Cargo.lock` uses format `version = 4` and resolved crates pulled in by `ratatui 0.29.0` require Rust **1.88.0** (`darling`, `darling_core`, `darling_macro` `0.24.1` declare `"1.88.0"`; `instability 0.3.14` declares `"1.88"`), plus `1.85` (`clap 4.6.9`, `hashbrown 0.17.1`, `indexmap 2.14.2`, `unicode-segmentation 1.13.3`, `getrandom 0.4.3`).
- **PKG-02 [Medium] — `Cargo.toml` `exclude` omits `docs/**` (`Cargo.toml:11–21`):** Excludes `.agents/**`, `.github/**`, `.orrery/**`, `.phased/**`, `.rocket/**`, `.tracker/**`, `scripts/**`, `Rocket Factory.md`, and `STEPPED_IMPLEMENTATION_PLAN.md`, but **not** `docs/**`. Adding `docs/codebase-audit-report.md` means `cargo package` will bundle `docs/` into published `.crate` tarballs unless `"docs/**"` is added.
- **PKG-03 [Low] — Missing `[profile.release]` & `[lints]` (`Cargo.toml:1–43`):** No release size/LTO/strip tuning and no `[lints]` table.
- **PKG-04 [Info] — 4 Duplicate Transitive Crate Families (`Cargo.lock`):** `hashbrown` (`0.15.5`, `0.17.1`), `linux-raw-sys` (`0.4.15`, `0.12.1`) + `rustix` (`0.38.44`, `1.1.6`), `syn` (`2.0.119`, `3.0.10`), and `unicode-width` (`0.1.14`, `0.2.0`). Driven by upstream `ratatui 0.29.0` / `toml 0.8.23` / `tempfile 3.27.0` constraints (`ratatui` and `crossterm 0.28.1` align cleanly).

### 8.2 Documentation (`README.md`, `Rocket Factory.md`)
- **`README.md` (`1–312`):** Accurately documents install/build commands, CLI subcommands, `RF_POLL_INTERVAL_SECS`, `$EDITOR` splitting & `vi` fallback, `114x26` `4×4` Compact grid math, Zoom progression, 16 RON palette fields, and adapter JSON/TOML schemas.
- **DOC-01 [Low] — `README.md` omissions & release-doc gaps (`README.md:120–261`):**
  - Line `174` omits warning that hand-edited `.rocket/components/<id>.toml` files fail deserialization if non-defaulted fields (`tags`, `tech_stack`, `files`, `flags`, `features`, `external_tasks`, `description`, `position`) are omitted (`src/model.rs:80–98`).
  - Line `173` says "visible canvas capacity minus sidebars", whereas `last_canvas_capacity` measures the canvas column alone (`ui.rs:49–52`).
  - Keybindings omit that `a` requires `InputMode::Navigate` (`app.rs:1492`), `E`/`D` act only on the first edge (`app.rs:1519–1581`), forms accept `↑`/`↓`/`Shift+Tab` (`modal.rs:372–379`), and `ThemeSwitcher` accepts `j`/`k` (`modal.rs:574–583`).
  - Line `224` omits repeating the `$HOME`-unset fallback to `.rocket/adapters.toml` (stated at `:84`), line `185` omits that empty `$HOME` drops `~/.config/rocket-factory/themes/`, and `:254–261` documents `PushResponse` for `push_component_cmd` even though `cli.rs:159` and `app.rs:248` discard it.
  - Missing `## License` and `## Contributing` / `## Testing` sections in `README.md`, as well as `CHANGELOG.md`, `CONTRIBUTING.md`, and `SECURITY.md`.
- **DOC-02 [Low] — Stale `Rocket Factory.md` with formatting & policy conflicts (`Rocket Factory.md:1–26`):** Contains WYSIWYG-escaped headings (`\#`, `\#\#` at `:1, 4, 13, 20`), an unclosed parenthesis at `:16`, stale UI claims (`:6` omits footer bar, `:11` describes `Space`/`Enter` as detail expansion rather than sub-component toggle, `:24` claims Compact cards show `description`), and references `Nebulous` (3×) / `Orrery` (1×) (`:16, 17, 23`) in conflict with the codebase's tool-agnostic product boundary (`src/`/`Cargo.toml`/`tests/` have 0 `nebulous` matches).

### 8.3 Project Plans & Workflow Metadata (`STEPPED_IMPLEMENTATION_PLAN.md`, `.phased/`, `.orrery/`, `.tracker/`)
- **META-01 [Medium] — Post-Phase-14 Synchronization Drift:** Commit `e8b54d0` finalized Phase 14 review and all **90/90** `.tracker/` items (`17` bugs, `5` features, `68` tasks) are `closed`, yet:
  - `STEPPED_IMPLEMENTATION_PLAN.md:21–31` still has `**Phase goal (Phase 14):**` and lists `STEP 14A` / `STEP 14B` under `### Up Next` instead of `### Completed` (`:32–89`).
  - `.orrery/phase.toml:3–11` still queues `phase = "14"`, `14A` (`TASK-0067`), and `14B` (`TASK-0068`).
  - `.tracker/phases/pre_production/phase.toml:4` still shows `status = "in_progress"` despite `total_items = 90` and `completed_items = 90` (`:18–19`).
  - `.tracker/project.toml:37` specifies `branch = "main"`, whereas the repository branch is `master`.
- **META-02 [Low] — Tracked Internal Harness Metadata on `master`:** `215` workflow/tracker files (`194` in `.tracker/`, `11` in `.orrery/`, `10` in `.phased/`) plus `STEPPED_IMPLEMENTATION_PLAN.md` (`256 KB`) and `scripts/` are tracked on `master`, encoding local harness assumptions (`.orrery/project.toml:14, 18, 22`, `.orrery/mcp/servers.toml:6`, `.orrery/skills/repo-rules.md:6`, `scripts/neon-dispatch:10–12, 46`). While excluded from crates.io via `Cargo.toml:11–21`, they ship in every `git clone`.

---

## 9. Prioritized Action Plan

### P0 — Pre-Release Blockers (Must Fix Before Tagging / Publishing)
1. **Remove unprompted workspace adapter execution (`SEC-01`):** Drop the CWD `.rocket/adapters.toml` fallback from `default_adapters_path()` (`src/cli.rs:67–74`) and gate startup/workspace adapter execution on explicit `--adapters-file` or user trust confirmation (`src/tui/terminal.rs:199–203`).
2. **Fix `run_command_with_stdin` pipe deadlock & add timeouts (`SEC-02`):** Write `stdin` in a scoped thread while concurrently draining bounded `stdout`/`stderr` with a subprocess timeout (`src/adapter.rs:146–190`).
3. **Fix component list scrolling (`BUG-01`):** Switch `render_component_list` (`src/tui/ui.rs:190–260`) to `render_stateful_widget` with `ListState` so long component lists scroll with selection.
4. **Update `Cargo.toml` for safe packaging & MSRV (`PKG-01`, `PKG-02`):** Add `"docs/**"` to `package.exclude` and set `rust-version = "1.88"` (matching transitive `darling`/`instability` requirements).
5. **Add `CARGO_BIN_EXE_rf` CLI integration tests (`TEST-01`):** Test compiled `rf` binary invocations (`init`, `audit --strict`, `export`, `push`/`pull`, `RF_POLL_INTERVAL_SECS`, `$HOME` behavior, error exit codes) in `tests/e2e.rs`.
6. **Harden `storage::load_project` & `ensure_contained` (`SEC-03`, `BUG-11`):** Enforce `ensure_contained` + regular-file checks on `project.toml` and `*.toml` in `load_project`, detect dangling symlinks via `symlink_metadata().is_ok()`, and reject duplicate `component.id`s or mismatched filename stems.

### P1 — High-Value Continued Development Fixes
1. **Harden `scripts/phased-step.sh` (`SCR-01`–`SCR-04`):** Anchor `defer` dirty-path matching to exact `  <path>` field (`:430`), capture `read_amendment` output directly instead of `< <(...)` (`:479`) and tighten `post_gate` grammar validation (`:299–306`), surface `.tracker/` TOML errors (`:171–174, 258–261`), and anchor `git log --grep` to subject lines (`:556`).
2. **Fix TUI correctness & persistence edge cases (`BUG-02`–`BUG-10`):** Bound `find_proximity_grid_pos` at `u16::MAX`, add rollback in `UpdateComponent` and call `clamp_selection()`, include cycle fallback roots in `visible_component_indices`, respect `EdgeKind` in `confirm_connect` & clear `parent_id` on `Contains` deletion, fix Unicode width in `canvas.rs`, avoid label/edge overwrites, preserve `restore_terminal` errors, and stop silently swallowing missing `.rocket/`.
3. **Fix adapter & schema data-integrity issues (`BUG-12`–`BUG-16`):** Add unique `O_EXCL` temp files + parent dir `fsync` in `atomic_write`, attribute/merge `external_tasks` per adapter in `reconcile_status`, persist per-feature/adapter push state in `push_unpushed_features`, extend `audit_project` to catch `parent_id` cycles/dangling parents/duplicates/self-edges/grid overlaps, and add `#[serde(default)]` + `GridConfig` `> 0` checks in `model.rs`.
4. **Eliminate UI thread freezes & $O(N^2)$ frame overhead (`PERF-01`–`PERF-03`):** Move adapter sync off the UI thread via background worker + `mpsc` channel and compute visible indices / child counts / cell occupancy once per frame.
5. **Deduplicate CLI/TUI sync & split `src/tui/app.rs` (`ARCH-01`–`ARCH-03`):** Extract shared sync orchestration into `src/adapter.rs`, preserve legacy `ComponentKind` in `EditComponent`, and decompose `app.rs` into focused submodules.
6. **Harden CI & close Phase 14 metadata (`CI-01`–`CI-03`, `META-01`, `TEST-02`, `TEST-03`):** SHA-pin GitHub Actions, add `cargo audit`/`cargo deny`/`cargo doc`/script checks + `v*` release workflow + `macos-latest`/`windows-latest` matrix, add `terminal.rs`/`storage.rs` tests, and reconcile Phase 14 state in `STEPPED_IMPLEMENTATION_PLAN.md`, `.orrery/phase.toml`, and `.tracker/`.

### P2 — Hygiene, Documentation & Polish
1. **TUI/Export/CLI polish (`BUG-17`–`BUG-23`, `SEC-04`–`SEC-06`, `PERF-04`, `ARCH-04`–`ARCH-05`):** Clamp/reset `detail_scroll`, add an edge-picker for `E`/`D` and unify mode guards, sanitize terminal control chars (`is_control`), support quoted `$EDITOR` paths, replace 10 Hz idle redraw with dirty-flag redraw, add `parent_id`/`position` + Markdown escaping in `export.rs`, narrow `pub` visibility, and split `RfError` validation variants.
2. **Packaging, docs & repo hygiene (`PKG-03`, `CI-04`–`CI-05`, `DOC-01`–`DOC-02`, `META-02`, `SCR-05`–`SCR-07`, `TEST-04`–`TEST-05`):** Add `[profile.release]`, `--locked` on all CI cargo steps, `.agents/` + editor patterns to `.gitignore`, `## License`/`## Testing` to `README.md`, fix `README.md` TOML/keybind omissions, archive/update `Rocket Factory.md`, replace Unix-only `sh -c` test mocks, and decouple `tests/e2e.rs` from `README.md` prose assertions.
