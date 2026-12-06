# Phase 34 review

Range: `fe6ce4583758337e0e81df57345ba2762df31110..5a5ddd2a0435214d1e59988367394342431839a6`

## Independent pass

Traced all changed code files (`src/audit.rs`, `src/cli.rs`, `src/tui/app/state.rs`, `src/tui/app/mod.rs`, `src/tui/ui.rs`, `tests/e2e.rs`) against launch commit `fe6ce458`, checked sibling TUI handlers (`src/tui/app/actions.rs`, `src/tui/app/grid.rs`) and storage invariants (`src/storage.rs`), verified sensitive-data hygiene (placeholder `testuser@example.com` only), and ran `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (all passed: 207 unit, 22 ci_parity, 22 e2e, 11 regression).

Column-scaling rebasing in `src/tui/app/state.rs` (`scale_list_by` / `scale_detail_by`) was traced mathematically across `0..=u16::MAX` widths including contention and wide-to-narrow resize: exact idempotence, monotonicity, `side_budget` preservation (`min_left + min_right <= base_left + base_right <= side_budget`), and status parity hold with no regressions found.

### Findings

1. **`src/cli.rs:436-443, 455-462`** — `new defect`
   - **Trigger:** Auto-placing a new component via `rktb component add` (omitting `--col`/`--row`) when all in-bounds `0..grid.cols x 0..grid.rows` cells are occupied and an existing out-of-bounds component (permitted by `storage::load_project`) already occupies `(p_pos.col.min(grid.cols - 1), grid.rows)` (with `--parent`) or `(0, grid.rows)` (without `--parent`).
   - **Effect:** `resolve_add_grid_pos` increments `grid.rows` by 1 and returns that coordinate without checking `!occupied.contains(&cand)`, silently placing the new component on top of an existing component and creating a grid-overlap `InvalidGrid` error.

2. **`src/cli.rs:577, 731, 764, 780, 788, 791`** — `new defect`
   - **Trigger:** A multi-file mutation in `ComponentCommand::{Add, Edit, Remove}` fails partway through (e.g., `save_project_config` or `delete_component` fails with an I/O error) and the compensating rollback write/delete also fails.
   - **Effect:** Rollback `Result`s are discarded with `let _ = ...` (unlike `ConnectCommand::{Add, Remove}` at `src/cli.rs:880-887, 950-957` and TUI handlers in `src/tui/app/actions.rs`), returning only the primary error with no indication that rollback failed and left `.rocket/` partially written / drifted on disk.

3. **`src/cli.rs:528-544`** — `new defect`
   - **Trigger:** `project.toml` contains a stale/dangling `Contains` edge `old_parent -> foo`, and `rktb component add --id foo --name Foo` is run (either with `--parent new_parent` or without `--parent`).
   - **Effect:** Unlike `ComponentCommand::Edit` (`src/cli.rs:691-693`) and `ConnectCommand::Add` (`src/cli.rs:865-867`), `ComponentCommand::Add` does not prune pre-existing `Contains` edges targeting `foo` from other parents, turning a dangling connection into a `HierarchyDrift` `[ERROR]`.

4. **`src/tui/app/actions.rs:529-550`** — `old bug`
   - **Trigger:** In TUI, component `child` already has a `Contains` parent (`parent_a -> child` and `child.parent_id = Some("parent_a")`), and the user edits an existing `parent_b -> child` edge to `EdgeKind::Contains` via `ModalAction::UpdateConnection`.
   - **Effect:** Sets `child.parent_id = Some("parent_b")` without removing the prior `parent_a -> child (Contains)` edge from `candidate_config.connections`, leaving dual `Contains` edges on disk and immediately producing a `HierarchyDrift` `[ERROR]` (which now fails `rktb audit --strict`).

### Not checked
- `README.md` changes (documentation deferred to contract pass).
- Live interactive terminal resize/key events outside `TestBackend`.
- Filesystem fault-injection tests exercising rollback error paths in `ComponentCommand` / `ConnectCommand`.

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step-by-step contract verification
- **STEP 34A (`BUG-0094`, `TASK-0178`)**: Met. `scale_list_by` and `scale_detail_by` (`src/tui/app/state.rs`) normalize both deltas from `column_layout_for`, apply focused-column priority over opposing above-base slack on `+`, keep `-` from widening the unfocused column, preserve pre-render `None` clamping, and keep `status_message` equal to rendered width. Both required tests (`scale_keys_under_side_budget_contention_and_post_shrink_stay_idempotent` in `src/tui/app/mod.rs` and `render_column_scaling_contention_and_post_shrink_match_status_message` in `src/tui/ui.rs`) are present and pass with zero production edits in `src/tui/ui.rs`.
- **STEP 34B (`FEAT-0017`)**: Met. Both `FindingKind::HierarchyDrift` sites in `src/audit.rs` now emit `FindingSeverity::Error` (`FindingKind::UnpushedFeatures` remains `Warning`); `Command::Audit` adds `--fail-on-warnings` with exact exit-code precedence; `cli_audit_strict_fails_on_hierarchy_drift_and_fail_on_warnings_fails_on_warnings` and updated `tests/e2e.rs` literals pass.
- **STEP 34C (`FEAT-0016`)**: Met against literal contract. `ComponentKindArg` (11 `snake_case` variants), `ComponentCommand::{Add, Edit, Remove}`, `Command::Component`, hierarchy sync, grid placement/expansion, validation, rollback, and both unit tests are implemented within scope. Findings 1–3 below identify edge-case defects in `resolve_add_grid_pos` auto-expansion, rollback error reporting, and pre-existing dangling `Contains` edges on `add`.
- **STEP 34D (`FEAT-0016`)**: Met. `EdgeKindArg` (6 `snake_case` variants), `ConnectCommand::{Add, Remove}`, `Command::Connect`, `Contains` <-> `parent_id` sync (including stripping competing `Contains` parents), cycle/duplicate/missing rejection, rollback with rollback-error reporting, and both unit tests are implemented within scope.
- **STEP 34E (`TASK-0178`, `FEAT-0016`, `FEAT-0017`)**: Met. Both E2E tests (`e2e_column_scaling_contention_post_shrink_and_status_parity` and `e2e_cli_component_connect_crud_and_audit_fail_on_warnings`) pass with real rendering and compiled `CARGO_BIN_EXE_rktb` binary invocations; `README.md:93,97-98` accurately documents `audit --fail-on-warnings`, `component add|edit|remove`, and `connect add|remove`.

### Deferrals, amendments, and scope
- Zero deferrals, zero amendments, zero out-of-scope file edits across `STEP 34A`–`STEP 34E`.

### Nebulous lifecycle stage check
- `neb stage --json`: `active_phase = "production"` (`pre_production`: 275/275 complete; `production`: 5/13 complete — 4 pending items `BUG-0094`, `TASK-0178`, `FEAT-0016`, `FEAT-0017` completed by Phase 34, plus 4 open umbrella features `FEAT-0007`–`FEAT-0010`; `post_production`: 0/0; `backlog`: 1/6 complete).
- Plan header declares `**Nebulous stage:** \`production\``; `git tag -l` shows no `v*` release tags cut yet.
- Stage is aligned on `production`; no lifecycle stage transition is proposed at this gate.

### Rocket Bench hierarchy check
- `.rocket/` was unchanged in Phase 34. `./target/debug/rktb --path /srv/devshare/Rocket-Bench audit --strict` exits `0` with `No audit findings.` (zero `[ERROR]`, zero `[WARN]`).

### Independent finding origins & duplicate check
Checked all 294 `neb` items (`neb list --json`); zero duplicates exist for Findings 1–4.
- **Finding 1 (`src/cli.rs:436-443, 455-462`)** — Origin: `plan` (STEP 34C contract literally prescribed placing at `(parent_pos.col.min(grid.cols - 1), old_rows)` / `(0, old_rows)` without checking `occupied` for pre-existing out-of-bounds components). Not withdrawn.
- **Finding 2 (`src/cli.rs:577, 731, 764, 780, 788, 791`)** — Origin: `coder` (STEP 34C discarded rollback `Result`s via `let _ = ...`, whereas STEP 34D surfaced rollback failures).
- **Finding 3 (`src/cli.rs:528-544`)** — Origin: `plan` (STEP 34C specified pruning stale `Contains` edges only on `Edit`, not `Add`). Not withdrawn.
- **Finding 4 (`src/tui/app/actions.rs:529-550`)** — Origin: `pre-existing` (TUI sibling of `ConnectCommand::Add`, now amplified because `HierarchyDrift` fails `audit --strict`).

## Finding Triage Cards

### F-1: TUI `UpdateConnection` leaves dual `Contains` edges when reparenting (`HierarchyDrift` `[ERROR]`)
- **Class:** `old bug`
- **Origin:** `pre-existing`
- **Location:** `rocket_bench_tui` — `src/tui/app/actions.rs:529-550`
- **Impact:** Concrete runtime defect. In the TUI, editing an existing `parent_b -> child` edge to `EdgeKind::Contains` when `child` is already contained by `parent_a` sets `child.parent_id = Some("parent_b")` without removing `parent_a -> child (Contains)`, immediately creating a `HierarchyDrift` `[ERROR]` that fails `rktb audit --strict`.
- **Fix sketch:** Before saving `candidate_config` in `ModalAction::UpdateConnection` when `kind == EdgeKind::Contains`, retain `!(c.kind == EdgeKind::Contains && c.to == to && c.from != from)` (matching `src/cli.rs:865-867`) and add a unit test. Blast radius: 2 files (`src/tui/app/actions.rs`, `src/tui/app/mod.rs`).
- **Recommended disposition:** `[next-phase]` (medium) — directly amplified by Phase 34's `HierarchyDrift` error escalation and reachable through normal TUI usage.

### F-2: `resolve_add_grid_pos` auto-expansion can overlap pre-existing out-of-bounds components
- **Class:** `new defect`
- **Origin:** `plan`
- **Location:** `rocket_bench` — `src/cli.rs:436-443, 455-462`
- **Impact:** Concrete runtime defect on workspaces with pre-existing out-of-bounds components on row `grid.rows` (valid under `load_project`), causing silent overlap `InvalidGrid` `[ERROR]` when auto-expanding a full grid.
- **Fix sketch:** When expanding `grid.rows`, scan candidate cells on each added row until `!occupied.contains(&cand)` instead of returning an unchecked coordinate, plus 1 unit test. Blast radius: 1 file (`src/cli.rs`).
- **Recommended disposition:** `[backlog]` (low) — only triggers on workspaces that already contain out-of-bounds components; clean workspaces cannot hit it.

### F-3: `ComponentCommand::{Add, Edit, Remove}` silently discard rollback failures
- **Class:** `new defect`
- **Origin:** `coder`
- **Location:** `rocket_bench` — `src/cli.rs:577, 731, 764, 780, 788, 791`
- **Impact:** Concrete runtime error-reporting gap on double-fault I/O failures (primary multi-file write/delete fails AND compensating rollback fails), leaving `.rocket/` split-brain without warning callers/scripts.
- **Fix sketch:** Capture rollback `Err`s and attach `(rollback failed: ...)` to the returned `RbError::Io`, matching `ConnectCommand::{Add, Remove}` (`src/cli.rs:880-887, 950-957`). Blast radius: 1 file (`src/cli.rs`).
- **Recommended disposition:** `[backlog]` (low) — requires simultaneous primary and rollback filesystem failures.

### F-4: `ComponentCommand::Add` does not prune pre-existing dangling `Contains` edges targeting the new ID
- **Class:** `new defect`
- **Origin:** `plan`
- **Location:** `rocket_bench` — `src/cli.rs:528-544`
- **Impact:** Concrete runtime defect on pre-corrupted workspaces containing a dangling `old_parent -> foo (Contains)` edge when adding component `foo`, turning a dangling edge into a `HierarchyDrift` `[ERROR]`.
- **Fix sketch:** In `ComponentCommand::Add`, prune `c.kind == EdgeKind::Contains && c.to == id && Some(c.from.as_str()) != parent.as_deref()` (matching `Edit`/`ConnectCommand::Add`) and add a unit test. Blast radius: 1 file (`src/cli.rs`).
- **Recommended disposition:** `[backlog]` (low) — requires a pre-corrupted `project.toml` with a dangling `Contains` edge matching the exact new component ID.

## Handoff

- **Verdict:** PASS — `STEP 34A`–`STEP 34E` met all contracts with zero regressions, zero deferrals/amendments, 262 passing tests (`fmt`, `clippy -D warnings`, `test`), and clean `rktb audit --strict`.
- **Nebulous stage:** `production` (no stage transition executed; `BUG-0094`, `TASK-0178`, `FEAT-0016`, `FEAT-0017` closed; `.rocket/` synced via `rktb pull`).
- **Filed `next-phase` (`production`):**
  - `BUG-0095` (`medium`, `rocket_bench_tui`) — `ModalAction::UpdateConnection` (`src/tui/app/actions.rs:529-550`) leaves competing `Contains` edges when reparenting in TUI, producing `HierarchyDrift` `[ERROR]`.
- **Filed `backlog` (`backlog/rocket_bench`):**
  - `BUG-0096` (`low`) — `resolve_add_grid_pos` auto-expansion can overlap pre-existing out-of-bounds components (`src/cli.rs:436-462`).
  - `BUG-0097` (`low`) — `ComponentCommand::{Add, Edit, Remove}` discard rollback failures (`src/cli.rs:577,731,764,780,788,791`).
  - `BUG-0098` (`low`) — `ComponentCommand::Add` does not prune pre-existing dangling `Contains` edges targeting the new ID (`src/cli.rs:528-544`).
- **Deferred steps to re-split:** None.
- **Decisions for user:** Decide in `phase-plan` whether to schedule Phase 35 for `BUG-0095` (alone or with new `production` work) or cut a release / advance to `post_production` afterward; consider refreshing global `rocket-bench/SKILL.md` for Phase 34's new CLI subcommands and `HierarchyDrift` error severity.

