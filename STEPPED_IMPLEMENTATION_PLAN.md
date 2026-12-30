# Rocket Bench — Stepped Implementation Plan

## Step Execution Roadmap

**Workflow:** phased

**Nebulous stage:** `post_production`

**Base gate:** `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`

**Forbidden paths:** `Rocket Factory.md:STEPPED_IMPLEMENTATION_PLAN.md:docs/codebase-audit-report.md:.phased/*:.orrery/*:scripts/*`

**Planning files:** `Rocket Factory.md:docs/codebase-audit-report.md`

**How to read this:** work goes strictly top to bottom through **Up Next**, one step at a time. The **#** column is the only order. Step IDs are kept because commits and notes cite them. A step whose "Waits on" names an Open Question or a **[USER]** action doesn't start until that's resolved.

**Who runs what (phased workflow):**
- **Planner / Reviewer (`Neon High` baseline in a fresh session per role: `project-plan`, `phase-plan`, blind `phase-review`, `phase-issue`; `Carbon` flagged only for complex steps, architectural escalations, or `--profile high-assurance`)** writes the active phase (contract-based step blocks specifying scope, public interface, behavioral invariants, and test outcomes — without pre-writing implementation code), outlines future phases, and performs one blind code-first phase review at the end of each phase using snapshot-backed step commits (`git show <sha>`) checking scope adherence, code quality, functionality, and consistency.
- **Orchestrator / Validator (`Hydrogen` / Orrery `hydrogen-orchestrator`)** runs mechanical intra-phase step dispatch and checklist validation. At the start of each step, `phased:step_start` (`scripts/phased-step.sh pregate` + `neb start` + `scripts/phased-step.sh start`) takes a repository snapshot. After Neon finishes, `phased:step_check` (`scripts/phased-step.sh check`) validates scope and `POST_GATE` strictly against that snapshot diff, the validator reads the diff, and `phased:step_commit` commits the step and closes its Nebulous task.
- **Coder (`Neon Medium` for routine `/goal` steps, escalating to `Neon High` on `/boost` or Strike-1 retry; `Carbon` only when flagged complex/escalation)** executes one step inside `ALLOWED_FILES`. It never commits, never edits this plan or forbidden paths, and files bugs or scope lapses as **pending** Nebulous items.
- **Two code-fault failures** on one step, or an unamendable scope lapse → the step is deferred (`phased:step_defer`: saves attempt patch, restores step files, parks the task). A step whose `PRE_GATE` fails is deferred without dispatching an agent. Deferrals exceeding `max(2, ⌈steps/3⌉)` stop the phase early.

**Phase goal (Phase 38):** Resolve all 6 targeted `backlog` defects promoted to `post_production` (`BUG-0096`, `BUG-0097`, `BUG-0098` in `src/cli.rs`; `BUG-0090` in `src/tui/terminal.rs` via `editor-policy.md`-compliant `nano` -> `micro` -> `scriptui` default fallback chain with zero `vi`/`vim`/`nvim`; `BUG-0099`, `BUG-0100` in `docs/cli.md`, `docs/adapters.md`, `docs/tui.md`, and `tests/e2e.rs`), roll the Phase 38 fixes into the unreleased `## [0.1.2]` `CHANGELOG.md` release notes with a `tests/ci_parity.rs` banned-editor guard and full `--locked` / `audit --strict --fail-on-warnings` verification, and gate final `main` push, live CI verification, `v0.1.1`/`v0.1.0` GitHub Release backfills, and `v0.1.2` tag creation/push on `[USER] 38E` (superseding `[USER] 37F`) — keeping `**Nebulous stage:** \`post_production\``, keeping `scripts/*` and `docs/codebase-audit-report.md` in `**Forbidden paths:**`, and leaving `BUG-0082`–`BUG-0085` parked in `backlog/docs`.

**Side findings, bugs and scope lapses** become **pending neb items**, reviewed once at phase end. Every Up Next row has a neb task (`source_ref` = `STEP <ID>`); commits start with `[<TASK-ID>](<scope>)`.

### Up Next

| # | Step | Command | Scope | Target Files | Waits on |
| :---: | :--- | :---: | :--- | :--- | :--- |
| 1 | **STEP 38A** | `/goal` | cli | `src/cli.rs` | — |
| 2 | **STEP 38B** | `/goal` | editor | `src/tui/terminal.rs` | — |
| 3 | **STEP 38C** | `/goal` | docs | `docs/cli.md`, `docs/adapters.md`, `docs/tui.md`, `tests/e2e.rs` | STEP 38B |
| 4 | **STEP 38D** | `/goal` | packaging | `CHANGELOG.md`, `tests/ci_parity.rs` | STEP 38A, STEP 38B, STEP 38C |
| 5 | **[USER] 38E** | — | Push main, verify live CI, backfill v0.1.1/v0.1.0 releases, tag & push v0.1.2 | `git push origin main`, live CI green on `main`, backfill `v0.1.1`/`v0.1.0` release notes, `git tag -a v0.1.2 -m "Release v0.1.2" && git push origin v0.1.2` | STEP 38D |

### Completed

| Step ID | Status | Command | Scope | Target Files |
| :--- | :---: | :---: | :--- | :--- |
| **STEP 1A** | Done (`60de1ea`) | `/goal` | core | `Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `src/error.rs`, `src/model.rs` |
| **STEP 1B** | Done (`c9ff16e`) | `/goal` | storage | `src/storage.rs`, `src/lib.rs` |
| **STEP 1C** | Done (`bcf6670`) | `/goal` | archetypes | `src/archetype.rs`, `src/lib.rs` |
| **STEP 1D** | Done (`d9d4c45`) | `/goal` | audit | `src/audit.rs`, `src/lib.rs` |
| **STEP 1E** | Done (`8659ced`) | `/goal` | export | `src/export.rs`, `src/lib.rs` |
| **STEP 1F** | Done (`3d4b5b0`) | `/goal` | theme | `src/theme.rs`, `src/lib.rs` |
| **STEP 2A** | Done (`c5c78e7`) | `/goal` | adapter | `src/adapter.rs`, `src/error.rs`, `src/lib.rs` |
| **STEP 2B** | Done (`56aca5a`) | `/goal` | adapter | `src/adapter.rs` |
| **STEP 2C** | Done (`94cdbb8`) | `/goal` | cli | `Cargo.toml`, `Cargo.lock`, `src/cli.rs`, `src/lib.rs` |
| **STEP 2D** | Done (`eb80b6e`) | `/goal` | cli | `Cargo.toml`, `src/main.rs` |
| **STEP 3A** | Done (`7e72722`) | `/goal` | tui | `Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `src/tui/mod.rs`, `src/tui/app.rs` |
| **STEP 3B** | Done (`bc090b6`) | `/goal` | tui | `src/tui/style.rs`, `src/tui/mod.rs` |
| **STEP 3C** | Done (`b678069`) | `/goal` | tui | `src/tui/ui.rs`, `src/tui/mod.rs` |
| **STEP 3D** | Done (`da2155b`) | `/goal` | tui | `src/tui/terminal.rs`, `src/tui/mod.rs`, `src/main.rs` |
| **STEP 4A** | Done (`660165a`) | `/goal` | canvas | `src/tui/canvas.rs`, `src/tui/mod.rs` |
| **STEP 4B** | Done (`20884cc`) | `/goal` | canvas | `src/tui/canvas.rs` |
| **STEP 4C** | Withdrawn (→ 4E, 4F) | `/goal` | canvas | `src/tui/ui.rs`, `src/tui/app.rs` |
| **STEP 4D** | Withdrawn (→ 4F) | `/goal` | canvas | `src/tui/app.rs` |
| **STEP 4E** | Done (`5c5e038`) | `/goal` | canvas | `src/tui/canvas.rs` |
| **STEP 4F** | Done (`6035b49`) | `/goal` | canvas | `src/tui/app.rs`, `src/tui/ui.rs` |
| **STEP 5A** | Done (`3e71980`) | `/goal` | modal | `src/tui/modal.rs`, `src/tui/mod.rs` |
| **STEP 5B** | Done (`b488452`) | `/goal` | modal | `src/tui/app.rs`, `src/tui/ui.rs` |
| **STEP 5C** | Done (`2b3dd73`) | `/goal` | editor | `src/tui/app.rs`, `src/tui/terminal.rs` |
| **STEP 6A** | Done (`38f38eb`) | `/goal` | editor | `src/tui/terminal.rs` |
| **STEP 6B** | Done (`f1915a3`) | `/goal` | tui | `src/tui/app.rs`, `src/tui/ui.rs`, `src/tui/canvas.rs` |
| **STEP 6C** | Done (`b4676eb`) | `/goal` | sync | `src/tui/app.rs`, `src/tui/terminal.rs`, `src/main.rs` |
| **STEP 6D** | Done (`9bd03c9`) | `/goal` | theme | `src/theme.rs` |
| **STEP 6E** | Done (`362de34`) | `/goal` | overlay | `src/tui/modal.rs`, `src/tui/app.rs`, `src/tui/ui.rs` |
| **STEP 6F** | Done (`85d32c9`) | `/goal` | tests | `tests/e2e.rs` |
| **STEP 7A** | Done (`c27efb0`) | `/goal` | tui | `src/tui/terminal.rs`, `src/tui/app.rs` |
| **STEP 7B** | Done (`3ea3c39`) | `/goal` | ui | `src/tui/ui.rs` |
| **STEP 7C** | Done (`3a3422b`) | `/goal` | sync | `src/cli.rs`, `src/tui/app.rs`, `tests/e2e.rs` |
| **STEP 8A** | Done (`c4c0058`) | `/goal` | adapter | `src/adapter.rs`, `src/cli.rs`, `src/tui/app.rs` |
| **STEP 8B** | Withdrawn (→ 8E) | `/goal` | modal | `src/tui/modal.rs` |
| **STEP 8C** | Withdrawn (→ 8E) | `/goal` | tui | `src/tui/app.rs`, `src/tui/ui.rs`, `tests/e2e.rs` |
| **STEP 8E** | Done (`001c983`) | `/goal` | tui | `src/tui/modal.rs`, `src/tui/app.rs`, `src/tui/ui.rs`, `tests/e2e.rs` |
| **STEP 8D** | Done (`9c40fd6`) | `/goal` | docs | `README.md` |
| **STEP 9A** | Done (`890fc2b`) | `/goal` | tui | `src/tui/app.rs` |
| **STEP 9B** | Done (`4a3affe`) | `/goal` | packaging | `Cargo.toml`, `LICENSE` |
| **STEP 9C** | Done (`8a8b7d4`) | `/goal` | ci | `.github/workflows/ci.yml` |
| **STEP 10A** | Done (`28a2c33`) | `/goal` | ci | `.github/workflows/ci.yml` |
| **STEP 10B** | Done (`64ab2f4`) | `/goal` | docs | `README.md` |
| **STEP 11A** | Done (`9f84e1a`) | `/goal` | core | `src/model.rs`, `src/archetype.rs`, `src/export.rs`, `src/tui/modal.rs`, `src/tui/canvas.rs`, `src/storage.rs`, `src/audit.rs`, `src/adapter.rs`, `src/cli.rs`, `src/tui/app.rs`, `src/tui/terminal.rs`, `src/tui/ui.rs`, `tests/e2e.rs` |
| **STEP 11B** | Done (`1169d58`) | `/goal` | modal | `src/tui/modal.rs`, `src/tui/ui.rs`, `src/tui/app.rs` |
| **STEP 11C** | Done (`b13bd79`) | `/goal` | tui | `src/tui/app.rs` |
| **STEP 11D** | Done (`3d031fa`) | `/goal` | ui | `src/tui/ui.rs`, `src/tui/canvas.rs` |
| **STEP 12A** | Done (`be6463a`) | `/goal` | canvas | `src/tui/canvas.rs`, `src/tui/app.rs`, `src/tui/ui.rs` |
| **STEP 12B** | Done (`2bff7c6`) | `/goal` | ui | `src/tui/ui.rs` |
| **STEP 12C** | Done (`29ffaf9`) | `/goal` | docs | `README.md` |
| **STEP 12D** | Done (`3c7047f`) | `/goal` | tests | `tests/e2e.rs` |
| **STEP 13A** | Done (`897c0bf`) | `/goal` | canvas | `src/tui/canvas.rs`, `src/tui/ui.rs` |
| **STEP 13B** | Done (`bd57c2f`) | `/goal` | app | `src/tui/app.rs` |
| **STEP 13C** | Done (`0f0e256`) | `/goal` | ui | `src/tui/ui.rs` |
| **STEP 13D** | Done (`b3e2dbc`) | `/goal` | tests | `tests/e2e.rs` |
| **STEP 14A** | Done (`c02c609`) | `/goal` | ui | `src/tui/ui.rs` |
| **STEP 14B** | Done (`332cc51`) | `/goal` | tests | `tests/e2e.rs` |
| **STEP 15A** | Done (`d4c1f15`) | `/goal` | packaging | `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `tests/e2e.rs` |
| **STEP 15B** | Done (`3167e10`) | `/goal` | core | `src/error.rs`, `src/lib.rs`, `src/adapter.rs`, `src/cli.rs`, `src/export.rs`, `src/storage.rs`, `src/theme.rs`, `src/tui/app.rs`, `src/tui/terminal.rs` |
| **STEP 15C** | Done (`864c112`) | `/goal` | ui | `src/cli.rs`, `src/tui/terminal.rs`, `src/tui/ui.rs`, `src/model.rs` |
| **STEP 15D** | Done (`2e83b6e`) | `/goal` | docs | `README.md`, `LICENSE`, `.github/workflows/ci.yml` |
| **STEP 16A** | Done (`dcc594d`) | `/goal` | scripts | `scripts/phased-step.sh`, `scripts/neon-dispatch` |
| **STEP 16B** | Done (`3b8c122`) | `/goal` | security | `src/cli.rs`, `src/main.rs`, `src/tui/terminal.rs` |
| **STEP 16C** | Done (`4928acb`) | `/goal` | security | `src/adapter.rs` |
| **STEP 16D** | Done (`86781d7`) | `/goal` | security | `src/storage.rs`, `src/theme.rs` |
| **STEP 16E** | Done (`db3e74f`) | `/goal` | security | `src/tui/terminal.rs` |
| **STEP 16F** | Done (`1c5c729`) | `/goal` | security | `src/tui/modal.rs`, `src/tui/ui.rs`, `src/tui/canvas.rs` |
| **STEP 17A** | Done (`c448677`) | `/goal` | core | `src/error.rs`, `src/cli.rs`, `src/theme.rs`, `src/main.rs` |
| **STEP 17B** | Done (`2bac916`) | `/goal` | storage | `src/model.rs`, `src/storage.rs`, `src/tui/app.rs` |
| **STEP 17C** | Done (`1049fb5`) | `/goal` | audit | `src/audit.rs`, `src/export.rs` |
| **STEP 17D** | Done (`bc61b2f`) | `/goal` | adapter | `src/adapter.rs`, `src/cli.rs`, `src/tui/app.rs` |
| **STEP 17E** | Done (`a7ed114`) | `/goal` | tui | `src/tui/modal.rs`, `src/tui/app.rs`, `src/tui/mod.rs`, `src/tui/canvas.rs`, `src/tui/terminal.rs` |
| **STEP 17F** | Done (`6939805`) | `/goal` | tui | `src/tui/app.rs`, `src/tui/app/*`, `src/storage.rs`, `src/theme.rs`, `src/tui/terminal.rs` |
| **STEP 18A** | Done (`0bb5480`) | `/goal` | core | `src/adapter.rs`, `src/audit.rs` |
| **STEP 18B** | Done (`0bd2eff`) | `/goal` | tui | `src/tui/app/state.rs`, `src/tui/app/actions.rs`, `src/tui/ui.rs`, `src/tui/app/mod.rs` |
| **STEP 18C** | Done (`cc221b8`) | `/goal` | tui | `src/tui/app/actions.rs`, `src/tui/app/grid.rs`, `src/tui/app/mod.rs` |
| **STEP 18D** | Done (`b0237dc`) | `/goal` | tui | `src/tui/modal.rs`, `src/tui/app/actions.rs`, `src/tui/ui.rs`, `src/tui/app/mod.rs`, `tests/e2e.rs` |
| **STEP 18E** | Done (`32d285a`) | `/goal` | canvas | `src/tui/canvas.rs`, `src/tui/ui.rs`, `src/tui/app/state.rs` |
| **STEP 18F** | Done (`7d6bb49`) | `/boost` | terminal | `src/tui/terminal.rs`, `src/tui/app/state.rs`, `src/tui/app/sync.rs`, `src/tui/app/mod.rs` |
| **STEP 19A** | Done (`4f3fc34`) | `/goal` | sync | `src/adapter.rs`, `src/tui/app/sync.rs`, `src/tui/terminal.rs` |
| **STEP 19B** | Done (`79221e3`) | `/goal` | modal | `src/tui/modal.rs` |
| **STEP 19C** | Done (`1318d4f`) | `/goal` | tests | `tests/e2e.rs` |
| **STEP 19D** | Done (`5ef6c41`) | `/goal` | tests | `src/tui/terminal.rs`, `src/storage.rs` |
| **STEP 19E** | Done (`c4c94ac`) | `/goal` | tests | `src/cli.rs`, `src/audit.rs`, `src/export.rs` |
| **STEP 19F** | Done (`c04c1a7`) | `/goal` | tests | `src/model.rs`, `src/theme.rs`, `src/tui/style.rs` |
| **STEP 20A** | Done (`e2f0135`) | `/goal` | sync | `src/tui/app/sync.rs`, `src/tui/terminal.rs` |
| **STEP 20B** | Done (`7722a23`) | `/goal` | ui | `src/tui/ui.rs`, `src/cli.rs`, `tests/e2e.rs` |
| **STEP 20C** | Done (`afced5f`) | `/goal` | tests | `tests/e2e.rs`, `src/cli.rs`, `src/tui/terminal.rs` |
| **STEP 20D** | Done (`6d96987`) | `/goal` | tests | `src/adapter.rs`, `src/tui/app/mod.rs` |
| **STEP 20E** | Done (`52b02db`) | `/goal` | ci | `.github/workflows/ci.yml`, `.github/workflows/release.yml` |
| **STEP 20F** | Done (`beb9a90`) | `/goal` | docs | `.gitignore`, `README.md` |
| **STEP 21A** | Done (`1c47e0b`) | `/goal` | ci | `.github/workflows/release.yml` |
| **STEP 21B** | Done (`ae21070`) | `/goal` | scripts | `scripts/phased-step.sh` |
| **STEP 22A** | Done (`6a85803`) | `/goal` | packaging | `Cargo.toml`, `README.md` |
| **STEP 22B** | Done (`dd8962f`) | `/goal` | tests | `src/tui/terminal.rs`, `tests/e2e.rs` |
| **STEP 22C** | Done (`4735a36`) | `/goal` | tests | `tests/regression.rs` |
| **STEP 22D** | Done (`766fa2b`) | `/goal` | tests | `tests/regression.rs` |
| **STEP 23A** | Done (`dfe0d5f`) | `/goal` | tests | `tests/e2e.rs` |
| **STEP 23B** | Done (`ab69f71`) | `/goal` | tests | `tests/e2e.rs` |
| **STEP 23C** | Done (`bd92b9c`) | `/goal` | ci | `tests/ci_parity.rs` |
| **STEP 24A** | Done (`98bf0ce`) | `/goal` | ci | `tests/ci_parity.rs` |
| **STEP 25A** | Done (`5673670`) | `/goal` | ci | `tests/ci_parity.rs` |
| **STEP 25B** | Done (`08822ac`) | `/goal` | scripts | `scripts/phased-step.sh`, `tests/ci_parity.rs` |
| **STEP 26A** | Done (`3045408`) | `/goal` | core | `src/error.rs`, `src/storage.rs`, `src/adapter.rs` |
| **STEP 26B** | Done (`eb9dbbd`) | `/goal` | packaging | `Cargo.toml`, `Cargo.lock`, `tests/ci_parity.rs` |
| **STEP 26C** | Done (`8e52d8f`) | `/goal` | ci | `.github/workflows/ci.yml`, `tests/ci_parity.rs` |
| **STEP 27A** | Done (`357265d`) | `/goal` | ci | `.github/workflows/ci.yml`, `tests/ci_parity.rs` |
| **STEP 27B** | Done (`6172941`) | `/goal` | tests | `tests/ci_parity.rs` |
| **STEP 28A** | Done (`801d444`) | `/goal` | tests | `tests/ci_parity.rs` |
| **STEP 28B** | Done (`32151b3`) | `/goal` | tests | `tests/ci_parity.rs` |
| **STEP 29A** | Done (`e99320c`) | `/goal` | tests | `tests/ci_parity.rs` |
| **STEP 29B** | Done (`dbb0ca3`) | `/goal` | tests | `tests/ci_parity.rs` |
| **STEP 30A** | Done (`29849cf`) | `/goal` | ci | `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `tests/ci_parity.rs` |
| **STEP 31A** | Done (`b7f5e5b`) | `/boost` | canvas | `src/tui/canvas.rs` |
| **STEP 31B** | Done (`c2b50e9`) | `/goal` | ui | `src/tui/ui.rs` |
| **STEP 31C** | Done (`1c8e7c5`) | `/goal` | tui | `src/tui/app/state.rs`, `src/tui/app/actions.rs`, `src/tui/terminal.rs` |
| **STEP 31D** | Done (`0a673e9`) | `/goal` | editor | `src/tui/terminal.rs` |
| **STEP 31E** | Done (`a3e8253`) | `/goal` | modal | `src/tui/modal.rs`, `src/tui/app/actions.rs`, `src/tui/ui.rs` |
| **STEP 31F** | Done (`7111001`) | `/boost` | ui | `src/tui/ui.rs`, `src/tui/canvas.rs`, `tests/regression.rs` |
| **STEP 32A** | Done (`bb2cc36`) | `/goal` | ui | `src/tui/ui.rs` |
| **STEP 32B** | Done (`cd18c0e`) | `/goal` | ui | `src/tui/ui.rs` |
| **STEP 33A** | Done (`1b1acaf`) | `/goal` | canvas | `src/tui/canvas.rs`, `src/tui/ui.rs`, `tests/e2e.rs` |
| **STEP 33B** | Done (`cc7bace`) | `/goal` | ui | `src/tui/ui.rs` |
| **STEP 33C** | Done (`59efa13`) | `/goal` | tui | `src/tui/ui.rs`, `src/tui/app/state.rs` |
| **STEP 33D** | Done (`77dee8f`) | `/boost` | tui | `src/tui/app/actions.rs`, `src/tui/app/mod.rs`, `src/tui/canvas.rs`, `src/tui/ui.rs`, `tests/e2e.rs` |
| **STEP 33E** | Done (`3914435`) | `/goal` | ui | `src/tui/ui.rs` |
| **STEP 34A** | Done (`056797e`) | `/goal` | tui | `src/tui/app/state.rs`, `src/tui/app/mod.rs`, `src/tui/ui.rs` |
| **STEP 34B** | Done (`191e673`) | `/goal` | audit | `src/audit.rs`, `src/cli.rs`, `tests/e2e.rs` |
| **STEP 34C** | Done (`65aa304`) | `/boost` | cli | `src/cli.rs` |
| **STEP 34D** | Done (`b3efa2e`) | `/goal` | cli | `src/cli.rs` |
| **STEP 34E** | Done (`69f1565`) | `/goal` | tests | `tests/e2e.rs`, `README.md` |
| **STEP 35A** | Done (`97bfd0d`) | `/goal` | tui | `src/tui/app/actions.rs`, `src/tui/app/mod.rs` |
| **STEP 36A** | Done (`e2fe2f1`) | `/goal` | packaging | `Cargo.toml`, `Cargo.lock`, `tests/ci_parity.rs` |
| **STEP 36B** | Done (`87386ad`) | `/goal` | ci | `.github/workflows/ci.yml`, `tests/ci_parity.rs` |
| **STEP 36C** | Done (`cc71fd4`) | `/goal` | packaging | `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `README.md` |
| **[USER] 36D** | Done (`v0.1.1`) | — | release | `origin/master` push, CI green, tag `v0.1.1` |
| **STEP 37A** | Done (`3622182`) | `/goal` | packaging | `Cargo.toml`, `Cargo.lock`, `src/error.rs`, `src/theme.rs`, `tests/ci_parity.rs` |
| **STEP 37B** | Done (`81bf9c7`) | `/goal` | editor | `src/tui/terminal.rs`, `src/tui/app/actions.rs`, `src/tui/app/mod.rs` |
| **STEP 37C** | Done (`35c53eb`) | `/goal` | ci | `.github/workflows/release.yml`, `.github/workflows/ci.yml`, `tests/ci_parity.rs` |
| **STEP 37D** | Done (`7f1800b`) | `/goal` | docs | `README.md`, `docs/cli.md`, `docs/tui.md`, `docs/workspace-and-themes.md`, `docs/adapters.md`, `Cargo.toml`, `.rocket/components/docs.toml`, `.rocket/components/docs.md` |
| **STEP 37E** | Done (`605b4d5`) | `/goal` | packaging | `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `README.md` |
| **[USER] 37F** | Superseded (→ [USER] 38E) | — | release | `master` -> `main` cutover done; release backfills & `v0.1.2` tag rolled into `[USER] 38E` |

### Future phases

**Decisions (2026-11-23):**
- Rebrand app from **Rocket Factory** (`rf`) to **Rocket Bench** (`rktb`), crate `rocket-bench` (`rocket_bench`), env `RKTB_POLL_INTERVAL_SECS`, error types `RbError`/`RbResult`, user config `~/.config/rocket-bench/`.
- Keep `.rocket/` project workspace directory (no directory rename or fallback needed).
- Organize all 63 open items (Rebrand + 62 audit findings) into Phases 15–20.
- `scripts/*` is temporarily removed from `**Forbidden paths:**` for Phase 16 (`STEP 16A`) and must be restored to `**Forbidden paths:**` when planning Phase 17.
- For `SEC-01` (`BUG-0018`), unconditional TUI startup auto-pull is disabled by default and gated behind `--auto-pull` (manual `r`/`S` sync and explicit `RKTB_POLL_INTERVAL_SECS` still work).
- **Decisions (2026-11-24):** Combine Phase 19 review follow-ups (`BUG-0060`–`BUG-0063`, `TASK-0127`) with Phase 20 CI/Docs/Release (`TASK-0083`–`TASK-0087`, `TASK-0091`, `TASK-0094`) into Phase 20; enable `#[command(version)]` on `Cli`; keep workflow/harness directories tracked on `master` (already excluded from crates.io packages in `Cargo.toml`) and document them in `README.md`. Note: `TASK-0120` is already satisfied by `delete_component_rolls_back_detached_children_on_failure` in `src/tui/app/mod.rs:2313`.
- **Decisions (2026-11-24, Phase 21):** Schedule a 2-step Phase 21 polish pass for all three remaining pending bugs (`BUG-0065`, `BUG-0066`, `BUG-0064`). Temporarily remove `scripts/*` from `**Forbidden paths:**` for Phase 21 (`STEP 21B`) and restore `scripts/*` to `**Forbidden paths:**` when planning the next phase (or after Phase 21 review).
- **Decisions (2026-11-25, Phases 22–23):** Keep Phase 21 active as staged; schedule Phase 22 for remaining rebrand cleanup (`TASK-0136`, `TASK-0138`) + a dedicated regression aversion test suite, and Phase 23 for end-to-end app functional test validation + local and live CI/Release pipeline verification. Applied `TASK-0139` directly to the plan header; `git remote` (`TASK-0136`), `.tracker/` rename (`TASK-0137`), and live GitHub Actions runs are tracked as `[USER]` actions outside Neon's scope lock.
- **Decisions (2026-11-30, Phase 22):** Restore `scripts/*` to `**Forbidden paths:**` and leave `BUG-0067` (low: `phased-step.sh` `fingerprint()` quoting paths with spaces) parked; execute Phase 22 as 4 steps (`STEP 22A`–`STEP 22D`) covering `TASK-0136`, `TASK-0138`, and `tests/regression.rs`.
- **Decisions (2026-12-01, Phase 23):** Keep `scripts/*` in `**Forbidden paths:**` and leave `BUG-0067` parked; execute Phase 23 as 3 steps (`STEP 23A`–`STEP 23C`) covering CLI binary functional validation (`tests/e2e.rs`), interactive TUI workflow validation (`tests/e2e.rs`), and local CI/Release workflow parity (`tests/ci_parity.rs`). Keep `TASK-0136` (`git remote`), `TASK-0137` (`.tracker/` rename), and live GitHub Actions `CI`/`Release` runs as `[USER]` actions.
- **Decisions (2026-12-01, Phase 24):** Schedule a 1-step Phase 24 (`STEP 24A`) to fix `BUG-0068` (Windows CRLF checkout failure in `tests/ci_parity.rs`) before pushing for live GitHub Actions `CI` (`windows-latest`) and `Release` runs; keep `scripts/*` in `**Forbidden paths:**` with `BUG-0067` parked, and keep `TASK-0136`, `TASK-0137`, and live GitHub Actions runs as `[USER]` actions.
- **Decisions (2026-12-01, Phase 25):** Schedule a 2-step Phase 25 (`STEP 25A`–`STEP 25B`) resolving all remaining pending code bugs (`BUG-0069`, `BUG-0070` in `tests/ci_parity.rs` and `BUG-0067` in `scripts/phased-step.sh`). Temporarily remove `scripts/*` from `**Forbidden paths:**` for `STEP 25B` and restore `scripts/*` to `**Forbidden paths:**` when planning the next phase (or after Phase 25 review). Keep `TASK-0136`, `TASK-0137`, and live GitHub Actions runs as `[USER]` actions.
- **Decisions (2026-12-01, Phase 26):** Restore `scripts/*` to `**Forbidden paths:**`. Schedule a 3-step Phase 26 (`STEP 26A`–`STEP 26C`) fixing all 4 CI/security items from live run `46750550769`: box `RbError::TomlParse`'s `toml::de::Error` source so `RbError` stays strictly below Clippy's 128-byte `result_large_err` threshold on Windows (`BUG-0072`), upgrade `ratatui` to `0.30` (`default-features = false`, omitting `layout-cache`) and `crossterm` to `0.29` to remove `paste` and upgrade `lru` to patched `>= 0.18.2` (`0.18.5`) in `Cargo.lock` (`BUG-0073`), and replace `rustsec/audit-check` in `.github/workflows/ci.yml` with pinned `dtolnay/rust-toolchain` + `Swatinem/rust-cache` + `cargo install cargo-audit --locked` + `cargo audit --deny warnings` (`TASK-0150`, `BUG-0071`).
- **Decisions (2026-12-01, Phase 27):** Keep `scripts/*` in `**Forbidden paths:**`. Schedule a 2-step Phase 27 (`STEP 27A`–`STEP 27B`) resolving all 3 remaining pending Phase 26 review follow-ups (`BUG-0074`, `BUG-0076`, `BUG-0075`): pin `cargo-audit` to exact version `0.23.0` and cache `~/.cargo/bin/cargo-audit` with 40-char SHA-pinned `actions/cache@d4323d4df104b026c6a166049fb557cb5d0bedfc # v4.2.0` (replacing ineffective `Swatinem/rust-cache` in `security-and-scripts`), replace raw substring checks in `tests/ci_parity.rs` security-audit tests with job-/comment-/order-scoped structural assertions, and enforce SemVer 2.0.0 pre-release precedence for `lru >= 0.18.2` in `tests/ci_parity.rs`.
- **Decisions (2026-12-02, Phase 28):** Keep `scripts/*` in `**Forbidden paths:**`. Schedule a 2-step Phase 28 (`STEP 28A`–`STEP 28B`) resolving both remaining pending Phase 27 review test-parity follow-ups (`BUG-0077`, `BUG-0078`) in `tests/ci_parity.rs` before pushing to GitHub Actions for live CI + Release verification.
- **Decisions (2026-12-02, Phase 29):** Keep `scripts/*` in `**Forbidden paths:**`. Schedule a 2-step Phase 29 (`STEP 29A`–`STEP 29B`) resolving all 3 remaining pending Phase 28 review test-parity follow-ups (`BUG-0079`, `BUG-0081`, `BUG-0080`) in `tests/ci_parity.rs` before pushing Phases 27–29 to GitHub Actions for live CI + Release verification.
- **Decisions (2026-12-03, Phase 30):** Keep `scripts/*` in `**Forbidden paths:**` and leave `BUG-0082`–`BUG-0085` parked in `backlog/docs`. Schedule a 1-step Phase 30 (`STEP 30A`) fixing the live GitHub Actions resolution failure in `Security Audit & Script Checks` (`actions/cache@d4323d4df104b026c6a166049fb557cb5d0bedfc` does not exist; pin GitHub-verified `v4.3.0` commit `0057852bfaa89a56745cba8c7296529d2fc39830`) and proactively fixing the same garbled-SHA defect found in `.github/workflows/release.yml` (`actions/download-artifact@fa0a91b85d4f404e4b4e05b3ab75d946bc9376a8` does not exist; pin GitHub-verified `v4.3.0` commit `d3f86a106a0bac45b974a628896c90dbdf5c8093`), plus updating `tests/ci_parity.rs` fixtures and SHA parity assertions.
- **Decisions (2026-12-04, Phase 31):** Keep `scripts/*` in `**Forbidden paths:**` and leave `BUG-0082`–`BUG-0085` parked in `backlog/docs`. Schedule a 6-step Phase 31 (`STEP 31A`–`STEP 31F`) resolving all 6 `rocket_bench_tui` items (`BUG-0086`, `BUG-0087`, `FEAT-0011`–`FEAT-0014`): card-avoiding orthogonal canvas routing across all zoom scales, Help modal alignment and opaque bleed-through fix, `Ctrl+L`/`F5` terminal buffer refresh, `nano` default editor fallback replacing `vi`, `s` `Settings` modal housing Theme selection (keeping `t` as secondary shortcut), and header/`Snap Grid`-border/clustered-footer keybind reorganization.
- **Decisions (2026-12-05, Phase 32):** Keep `scripts/*` in `**Forbidden paths:**` and leave `BUG-0082`–`BUG-0085` (`backlog/docs`) and `BUG-0090` (`backlog/rocket_bench_tui`) parked in `backlog`. Schedule a 2-step Phase 32 fix pass (`STEP 32A`–`STEP 32B`, both in `src/tui/ui.rs`) resolving all 3 active-phase (`pre_production/rocket_bench_tui`) Phase 31 review follow-ups (`BUG-0088`, `BUG-0089`, `TASK-0169`) as two focused single-concern `/goal` steps (Help modal column/padding alignment, then Header `MODE`/`GAPS` width budgeting and style preservation). Under the sub-phase drift guardrail, this is the single fix sub-phase for Phase 31.
- **Decisions (2026-12-06, Phase 33):** Keep `scripts/*` in `**Forbidden paths:**` and leave `BUG-0082`–`BUG-0085` (`backlog/docs`) and `BUG-0090` (`backlog/rocket_bench_tui`) parked in `backlog`. Schedule a 5-step Phase 33 (`STEP 33A`–`STEP 33E`) resolving all 3 active-phase (`pre_production/rocket_bench_tui`) items (`BUG-0092`, `BUG-0093`, `FEAT-0015`): use strictly 1-cell ASCII arrowheads (`>`, `<`, `v`, `^`) in `src/tui/canvas.rs` to eliminate terminal border shifts across all zoom scales (`BUG-0092`); move `r/S sync` and `push` inline onto `render_top_utility_bar` (`y = 0`) left of `settings  ? help` with a 3-space cluster gap and unify `render_header` (`y = 1..=2`) width budgeting on `inner_w` (`BUG-0093`, naturally subsuming backlog `BUG-0091`); and add focus-aware `+/-` stepped column width scaling (`COLUMN_WIDTH_STEP = 4`, canvas-protected bounds, dead-keypress-free clamping) for `FocusColumn::List` and `FocusColumn::Detail` while gating `Snap Grid` zoom to `FocusColumn::Canvas`, with border hints and updated Help modal (`FEAT-0015`).
- **Decisions (2026-12-06, Phase 34):** Record `**Nebulous stage:** \`production\`` in the plan header following the approved `pre_production -> production` transition at Phase 33 review; keep `scripts/*` in `**Forbidden paths:**` and leave `BUG-0082`–`BUG-0085` (`backlog/docs`) and `BUG-0090` (`backlog/rocket_bench_tui`) parked in `backlog`. Schedule a 5-step Phase 34 (`STEP 34A`–`STEP 34E`) clearing all 4 pending `production` items (`BUG-0094`, `TASK-0178`, `FEAT-0017`, `FEAT-0016`): normalize both side-column deltas with focused-column priority in `scale_list_by`/`scale_detail_by` so `+` never shrinks the focused pane and `status_message` matches rendered width (`BUG-0094`, `TASK-0178`); escalate `FindingKind::HierarchyDrift` to `FindingSeverity::Error` (making `rktb audit --strict` automatically catch half-wired sub-components) and add `--fail-on-warnings` to `rktb audit` (`FEAT-0017`); add `rktb component add|edit|remove` and `rktb connect add|remove` CLI subcommands preserving `parent_id` <-> `EdgeKind::Contains` parity, global grid uniqueness, and atomic rollback (`FEAT-0016`); and add end-to-end TUI/CLI tests plus `README.md` CLI documentation.
- **Decisions (2026-12-06, Phase 35):** Keep `scripts/*` in `**Forbidden paths:**`, keep `**Nebulous stage:** \`production\``, and leave all 8 `backlog` low-severity items (`BUG-0082`–`BUG-0085`, `BUG-0090`, `BUG-0096`–`BUG-0098`) parked in `backlog`. Schedule a 1-step Phase 35 fix pass (`STEP 35A`) resolving the sole active-phase (`production/rocket_bench_tui`) pending item `BUG-0095` (`ModalAction::UpdateConnection` reparenting and duplicate `Contains` edge pruning with rollback preservation and unit tests). Under the sub-phase drift guardrail, this is the single fix sub-phase for Phase 34.
- **Decisions (2026-12-07, Phase 36):** Transition Nebulous lifecycle stage `production -> post_production` following the tagged `v0.1.0` release (`fd13289`) and `0` pending `production` items (leaving the 4 open `.rocket/` umbrella feature anchors `FEAT-0007`–`FEAT-0010` in `production` and all 8 low-severity `backlog` items parked); keep `scripts/*` in `**Forbidden paths:**`. Schedule a 3-step + 1-user-action Phase 36 (`STEP 36A`–`STEP 36C`, `[USER] 36D`) to remediate CI run `47884953024`: upgrade `serde_json` to `>= 1.0.157` (`RUSTSEC-2026-0649`, `RUSTSEC-2026-0650`) and lock both `Cargo.toml` and `Cargo.lock` in `tests/ci_parity.rs`; stagger `.github/workflows/ci.yml`'s weekly Monday cron from `"0 6 * * 1"` to `"37 11 * * 1"` to mitigate top-of-hour `macos-latest` arm64 runner acquisition starvation while retaining full `[ubuntu-latest, macos-latest, windows-latest]` CI coverage; bump crate version and release docs (`Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `README.md`) to `0.1.1`; and gate the live `master` push, CI green confirmation, and `v0.1.1` tag push as `[USER] 36D`.
- **Decisions (2026-12-14, Phase 36 amendment prior to execution):** Amend unstarted Phase 36 (`STEP 36A`, `STEP 36C`) in-place to cover all 6 findings from the Dec 14 scheduled CI `cargo audit --deny warnings` run: add `RUSTSEC-2026-0659` (`serde_json 1.0.154` -> `>= 1.0.156`, covered by `>= 1.0.157`) and upgrade yanked `serde` / `serde_core` / `serde_derive` `1.0.229` to `>= 1.0.230` (MSRV 1.71.0, within `rust-version = "1.88"`) in `Cargo.toml` and `Cargo.lock` with manifest + lockfile regression guards in `tests/ci_parity.rs` and `CHANGELOG.md` dated `2026-12-14`.
- **Decisions (2026-12-28, Phase 37):** Keep `**Nebulous stage:** \`post_production\`` and `scripts/*` in `**Forbidden paths:**` while narrowing `docs/*` to `docs/codebase-audit-report.md` in `**Forbidden paths:**` and `**Planning files:**` so `docs/` can host user-facing categorized guides; schedule Phase 37 (`STEP 37A`–`STEP 37E`, `[USER] 37F`) in `Rocket-Bench` (`Scriptui` handled separately) to upgrade `toml` (`1.2`), `ron` (`0.12`), and `Cargo.lock` to latest stable releases with `cargo audit --deny warnings` clean, align external editor resolution to `$VISUAL` → `$EDITOR` → `nano` with zero `vi`/`vim`/`nvim` references, automate `CHANGELOG.md` release-body extraction in `.github/workflows/release.yml` via POSIX `awk` (`body_path`) and backfill both `v0.1.1` and `v0.1.0` GitHub Releases via `[USER]`, cut over default branch `master` → `main` (`.github/workflows/ci.yml`, `README.md`, `[USER]` git/GitHub/`.tracker/project.toml`), refactor `README.md` into a concise overview linking categorized `docs/` guides with operational clarity and `$PATH` instructions (updating `.rocket/components/docs.toml`), and cut patch release `v0.1.2` (leaving all 8 `backlog` items parked).
- **Decisions (2026-12-29, Phase 38):** Keep `**Nebulous stage:** \`post_production\``, keep `scripts/*` and `docs/codebase-audit-report.md` in `**Forbidden paths:**`, and leave `BUG-0082`–`BUG-0085` parked in `backlog/docs`. Promote the 6 targeted backlog defects (`BUG-0096`, `BUG-0097`, `BUG-0098`, `BUG-0090`, `BUG-0099`, `BUG-0100`) from `backlog` into `post_production` and roll their fixes into the unreleased `v0.1.2` release (`STEP 38A`–`STEP 38D`, `[USER] 38E` superseding `[USER] 37F` after the completed `master` -> `main` cutover). Resolve `BUG-0090` strictly under `editor-policy.md` using a `nano` -> `micro` -> `scriptui` default fallback chain on `ErrorKind::NotFound` (only when neither `$VISUAL` nor `$EDITOR` resolves to a valid command) plus an actionable missing-editor error and a `tests/ci_parity.rs` banned-editor guard (zero `vi`/`vim`/`nvim`).

#### Phase 18: TUI, Canvas & Responsiveness Fixes (Done)
- **Goal:** Fix Phase 17 follow-up bugs (`BUG-0054`–`BUG-0056`), fix all TUI, canvas, and terminal bugs (`BUG-0024`–`BUG-0032`, `BUG-0040`–`BUG-0043`), and eliminate UI-thread blocking and idle redraw/allocation overhead (`TASK-0074`, `TASK-0075`, `TASK-0077`).
- **Done looks like:** Stale pulled tasks are pruned, audit checks global grid bounds/overlaps, component list and detail panel scroll properly, canvas handles Unicode and overlapping edges cleanly, TUI mutations and `Contains` edges stay atomic and in sync, and adapter sync runs off the UI thread with dirty-flag redraws.
- **Steps:** `STEP 18A`–`STEP 18F` (completed).

#### Phase 19: Follow-Up Fixes & Comprehensive Test Coverage (Done)
- **Goal:** Fix Phase 18 review follow-up bugs (`BUG-0057`, `BUG-0058`, `BUG-0059`) and close all integration, binary, terminal, storage, and core module test gaps (`TASK-0078`–`TASK-0082`).
- **Done looks like:** Background sync never overwrites concurrent foreground disk edits, `SyncOutcome` triggers immediate redraw, `EditConnectionForm` allows `[`/`]` in `Label`, `rktb` binary CLI is tested end-to-end via `CARGO_BIN_EXE_rktb`, `terminal.rs` and `storage.rs` edge/error paths are covered, core module branch gaps are closed, and E2E tests are cross-platform.
- **Steps:** `STEP 19A`–`STEP 19F` (completed).

#### Phase 20: Follow-Up Fixes, Cross-Platform Tests, CI Hardening & Release Readiness (Done)
- **Goal:** Fix Phase 19 review follow-up bugs (`BUG-0060`, `BUG-0061`, `BUG-0062`, `BUG-0063`, `TASK-0127`), make the test suite Windows-safe, harden GitHub Actions CI with pinned SHAs/cross-platform matrix/release workflow (`TASK-0083`–`TASK-0086`), and complete `.gitignore` and `README.md` (`TASK-0087`, `TASK-0091`, `TASK-0094`).
- **Done looks like:** Async push errors preserve partial push progress, async sync merges feature link updates without clobbering concurrent foreground feature edits, `EditConnection` footer hint matches Label-field behavior, `rktb --version` works and is tested, Windows CI tests pass cleanly, CI pins immutable 40-char SHAs with `--locked` + `cargo doc` + `rustsec/audit-check` + script checks + cross-platform matrix + `v*` release workflow, and `.gitignore`/`README.md` are complete.
- **Steps:** `STEP 20A`–`STEP 20F` (completed).

#### Phase 21: Release Workflow & Harness Polish (Done)
- **Goal:** Resolve the remaining Phase 20 review follow-ups: split `.github/workflows/release.yml` into matrix `build` + single `publish` jobs (`BUG-0065`), sanitize `/` in `GITHUB_REF_NAME` for release archive filenames (`BUG-0066`), and fix `scripts/phased-step.sh` so newly gitignored pre-existing untracked files unchanged on disk are not flagged as out-of-scope (`BUG-0064`).
- **Done looks like:** Release workflow builds and uploads per-target artifacts in parallel without `contents: write`, then publishes all 6 assets from a single `publish` job on `v*` tags; `workflow_dispatch` on slash-containing branch names packages cleanly; and `scripts/phased-step.sh check` ignores snapshot-only paths that are newly gitignored and unchanged on disk while still catching modifications or deletions.
- **Steps:** `STEP 21A`–`STEP 21B` (completed).

#### Phase 22: Rebrand Cleanup & Regression Aversion Suite (Done)
- **Goal:** Finish the remaining Rocket-Bench rebrand items (`TASK-0136`, `TASK-0138`; `scripts/*` restored to `**Forbidden paths:**`) and add a dedicated regression aversion test suite locking in invariants from prior bug fixes so future changes cannot silently reintroduce them.
- **Done looks like:** `Cargo.toml` and `README.md` point exclusively to `TheInfoMoose/Rocket-Bench`; cosmetic `rf_demo`/`rf-e2e` test identifiers are renamed to `rktb`; and a dedicated `tests/regression.rs` suite covers high-risk historical bug classes (atomic save/rollback, path traversal & ID validation, `--auto-pull` opt-in guard, sync reconcile/stale-task pruning & pull persistence, `Contains` edge consistency, `EditConnection` bracket input, Unicode/wide-char & control-char canvas/detail rendering, narrow-terminal UI rendering, and external editor markdown reload) with `cargo test --workspace` green.
- **Steps:** `STEP 22A`–`STEP 22D` (completed).
- **Non-Neon `[USER]` maintenance:** Update local `git remote origin` to `TheInfoMoose/Rocket-Bench.git` (`TASK-0136`), rename `.tracker/` project and `rocket_factory` domain scopes to `Rocket-Bench` (`TASK-0137`).

#### Phase 23: App Functional Validation & CI Pipeline Verification (Done)
- **Goal:** Validate end-to-end application functionality across all CLI commands and interactive TUI workflows, and verify that both CI (`.github/workflows/ci.yml`) and Release (`.github/workflows/release.yml`) pipelines pass locally and on GitHub Actions.
- **Done looks like:** Every `rktb` CLI subcommand and error/exit-code path is validated via `CARGO_BIN_EXE_rktb` functional tests; all core TUI workflows (project load, focus cycling, directional canvas navigation, detail scrolling, card movement, gaps-only filter, zoom/pan, CRUD modals, editor handoff, theme switching, help overlay, sync triggers, graceful quit) are verified end-to-end with `TestBackend`; all CI checks (`fmt`, `clippy --locked`, `test --locked`, `doc -D warnings`, `package --locked`, `bash -n`, workflow SHA/YAML audit, release archive packaging + SHA-256 verification) are validated locally; and live GitHub Actions `CI` (all 3 OS runners + security/scripts + linux-git-build) and `Release` (`workflow_dispatch`) runs pass green on `TheInfoMoose/Rocket-Bench`.
- **Steps:** `STEP 23A`–`STEP 23C` (completed).

#### Phase 24: Windows CI Parity CRLF Fix (Done)
- **Goal:** Fix `BUG-0068` in `tests/ci_parity.rs` so `.github/workflows/release.yml` job-header and section checks parse line-by-line (`.lines()`) and pass on both Unix LF and Windows CRLF checkouts.
- **Done looks like:** `assert_release_workflow_invariants` validates `build:` before `publish:`, `needs: build`, `if: startsWith(github.ref, 'refs/tags/v')`, and all required release targets/sanitization snippets identically for LF and CRLF inputs; dedicated tests prove CRLF acceptance and missing/reordered job rejection; and `cargo test --workspace` passes cleanly.
- **Steps:** `STEP 24A` (completed).

#### Phase 25: CI Parity & Harness Polish (Done)
- **Goal:** Fix Phase 24 review test-helper findings (`BUG-0069`, `BUG-0070`) in `tests/ci_parity.rs` and fix `fingerprint()` NUL-delimited path handling for spaces in `scripts/phased-step.sh` (`BUG-0067`).
- **Done looks like:** `assert_release_workflow_invariants` enforces 4-space job-level indentation for `publish:` `needs: build` and `if: startsWith(github.ref, 'refs/tags/v')`, negative tests cover missing `publish:`, reordered `publish:`, missing `needs: build`, and step-level indented `if:` with panic-message assertions, and `scripts/phased-step.sh` `fingerprint()` parses `git status --porcelain=v1 -z` cleanly for paths containing spaces with a Linux regression test in `tests/ci_parity.rs`.
- **Steps:** `STEP 25A`–`STEP 25B` (completed).

#### Phase 26: CI Green & RustSec Remediation (Done)
- **Goal:** Resolve the 4 live-CI failures and security warnings from run `46750550769` (`BUG-0072`, `BUG-0073`, `TASK-0150`, `BUG-0071`) with `scripts/*` restored to `**Forbidden paths:**`.
- **Done looks like:** `RbError::TomlParse` boxes `toml::de::Error` so `std::mem::size_of::<RbError>() < 128` and Windows `clippy::result_large_err` passes cleanly without lint suppressions; `Cargo.toml` / `Cargo.lock` upgrade to `ratatui 0.30` (without `layout-cache`) and `crossterm 0.29` with `paste` removed and `lru` upgraded to patched `>= 0.18.2` (`0.18.5`); `.github/workflows/ci.yml` runs `cargo audit --deny warnings` using pinned `dtolnay/rust-toolchain` + `Swatinem/rust-cache` + `cargo install cargo-audit --locked` under top-level `permissions: contents: read` with `rustsec/audit-check` removed; and `tests/ci_parity.rs` locks in both the `Cargo.lock` and CI workflow invariants.
- **Steps:** `STEP 26A`–`STEP 26C` (completed).

#### Phase 27: CI Audit Pinning & Parity Test Hardening (Done)
- **Goal:** Resolve all 3 Phase 26 review follow-up bugs (`BUG-0074`, `BUG-0076`, `BUG-0075`) with `scripts/*` kept in `**Forbidden paths:**`.
- **Done looks like:** `.github/workflows/ci.yml` `security-and-scripts` caches `~/.cargo/bin/cargo-audit` via 40-char SHA-pinned `actions/cache` (replacing ineffective `Swatinem/rust-cache`) and installs exact `cargo-audit --version 0.23.0 --locked` only on cache miss; `tests/ci_parity.rs` enforces comment-stripped, job-scoped, order-enforcing security-audit invariants with negative tests (commented, reordered, misplaced, unpinned, job-level `permissions:`, `rustsec/audit-check`) and enforces SemVer 2.0.0 pre-release precedence for `lru >= 0.18.2` with unit tests.
- **Steps:** `STEP 27A`–`STEP 27B` (completed).

#### Phase 28: CI Parity Security-Audit Test Hardening (Done)
- **Goal:** Resolve both Phase 27 review follow-up bugs (`BUG-0077`, `BUG-0078`) in `tests/ci_parity.rs` with `scripts/*` kept in `**Forbidden paths:**`.
- **Done looks like:** `assert_security_audit_workflow_invariants` rejects job-level `permissions:` across all `ci.yml` jobs (not only `security-and-scripts`), enforces single-step `actions/cache` cohesion (`id:`, `uses:`, `with.path`, `with.key`), correlates the install `if:` guard to the exact cache step `id:`, restricts command matching to `run:` lines/blocks and actual `cargo` invocations, enforces an unguarded distinct `cargo audit --deny warnings` step strictly after install, and `assert_panics_with` uses a helper-agnostic failure message — all covered by negative and positive tests.
- **Steps:** `STEP 28A`–`STEP 28B` (completed).

#### Phase 29: Security-Audit YAML Quoting, Column-4 Sequences & Failure-Suppression Hardening (Done)
- **Goal:** Resolve all 3 Phase 28 review follow-up bugs (`BUG-0079`, `BUG-0081`, `BUG-0080`) in `tests/ci_parity.rs` with `scripts/*` kept in `**Forbidden paths:**`.
- **Done looks like:** `assert_security_audit_workflow_invariants` accepts valid outer-YAML-quoted `if:` cache-hit guards while still rejecting nested-quote GitHub Actions string literals (`BUG-0079`), parses column-4-aligned YAML sequence items (`    - ...`) under `    steps:` without dropping steps or bypassing `Swatinem/rust-cache` / `permissions:` checks (`BUG-0081`), and rejects shell failure suppression/chaining (`|| true`, `; true`, `| ...`, `&`, etc.), extra/ignoring flags, multi-line `run:` error masking (`set +e`, trailing `exit 0`), `shell:` overrides, and job-/step-level `continue-on-error:` (`BUG-0080`) — all covered by positive and negative tests.
- **Steps:** `STEP 29A`–`STEP 29B` (completed).

#### Phase 30: Verified GitHub Actions Commit SHAs for CI & Release Workflows (Done)
- **Goal:** Replace the unresolvable `actions/cache` SHA in `.github/workflows/ci.yml` and the unresolvable `actions/download-artifact` SHA in `.github/workflows/release.yml` with GitHub-verified `v4.3.0` commit SHAs, and update `tests/ci_parity.rs` synthetic fixtures and workflow SHA parity assertions with `scripts/*` kept in `**Forbidden paths:**` and `BUG-0082`–`BUG-0085` parked in `backlog/docs`.
- **Done looks like:** `.github/workflows/ci.yml` pins `actions/cache@0057852bfaa89a56745cba8c7296529d2fc39830 # v4.3.0`, `.github/workflows/release.yml` pins `actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093 # v4.3.0`, all synthetic `actions/cache` fixtures in `tests/ci_parity.rs` use the verified SHA, a dedicated parity test locks in both verified SHAs on non-comment `uses:` lines, and `cargo fmt`/`clippy`/`test` pass cleanly.
- **Steps:** `STEP 30A` (completed).
- **Non-Neon `[USER]` post-phase actions:** Push Phase 30 to `TheInfoMoose/Rocket-Bench` and verify live GitHub Actions `CI` (all 3 OS runners + `Security Audit & Script Checks` + `Linux Git Build & Install`) and `Release` (`workflow_dispatch`) pass green.

#### Phase 31: TUI Canvas Routing, Help Modal, Refresh, Editor Fallback, Settings & Keybind Layout (Done)
- **Goal:** Resolve `BUG-0086`, `BUG-0087`, and `FEAT-0011`–`FEAT-0014` in `rocket_bench_tui` (`src/tui/`), with `scripts/*` kept in `**Forbidden paths:**` and `BUG-0082`–`BUG-0085` parked in `backlog/docs`.
- **Done looks like:** Orthogonal connection lines and labels never cut through component cards or corrupt intersections across `Expanded`, `Normal`, and `Compact` zoom scales; the Keyboard Help modal is cleanly aligned with right-border breathing room and zero canvas bleed-through; `Ctrl+L`/`F5` forces a full terminal buffer clear and redraw; `view MD` defaults to `nano` when `$EDITOR` is unset; `s` opens a `Settings` modal housing Theme selection (with `t` retained as a secondary shortcut); and keybind hints are organized into a right-aligned top bar (`settings`, `? help`), right-aligned `ROCKET BENCH` bar (`r/S sync`, `push`), `Snap Grid` border (`+/- zoom`, `filter`), and clustered bottom bar (`Tab focus` on left, card/edge actions clustered in middle, `quit` right-aligned).
- **Steps:** `STEP 31A`–`STEP 31F` (completed).

#### Phase 32: TUI Help Modal Alignment & Header Width Budgeting Polish (Done)
- **Goal:** Resolve all 3 Phase 31 review follow-ups (`BUG-0088`, `BUG-0089`, `TASK-0169`) in `rocket_bench_tui` (`src/tui/ui.rs`), with `scripts/*` kept in `**Forbidden paths:**` and `BUG-0082`–`BUG-0085` + `BUG-0090` parked in `backlog`.
- **Done looks like:** Every right-column row in `ModalState::Help` starts at the exact same x-coordinate across `60x24`, `68x24`, `79x24`, `80x24`, and `120x30` with uniform 7-column right-key description alignment, preserved `"Connect (A depends on B)"` wording, and right-border padding without wrapping; `render_header` preserves `MODE: <mode>` and `GAPS: <n>` (including bold `alert_error` `gap_style`) on narrow widths (`60x24`–`74x24`) and medium/long project names (`80x24`) by truncating only `title_text` first; and unit tests in `src/tui/ui.rs` lock in both fixes.
- **Steps:** `STEP 32A`–`STEP 32B` (completed).

#### Phase 33: TUI ASCII Arrowheads, Inline Top Utility Bar & Focus-Aware Column Width Scaling (Done)
- **Goal:** Resolve `BUG-0092`, `BUG-0093`, and `FEAT-0015` in `rocket_bench_tui` (`src/tui/`), with `scripts/*` kept in `**Forbidden paths:**` and `BUG-0082`–`BUG-0085` + `BUG-0090` parked in `backlog`.
- **Done looks like:** Canvas connection arrowheads use strictly 1-cell ASCII glyphs (`>`, `<`, `v`, `^`) so horizontal arrows never shift component card or `Component Details` borders on any terminal across `Compact`, `Normal`, and `Expanded` zoom scales; `r/S sync` and `push` sit inline on the top utility row (`y = 0`) left of right-aligned `settings  ? help`, giving `render_header` the full `inner_w` width with a single unified width-tier ladder (preserving `GAPS: N` across `16..=22` cols as well); and `+`/`=`/`-` scales the focused `Components` (`List`) or `Component Details` (`Detail`) column width within canvas-protected min/max bounds while `Snap Grid` zoom requires `FocusColumn::Canvas`, with updated panel border hints, Keyboard Help modal, and unit/E2E tests.
- **Steps:** `STEP 33A`–`STEP 33E` (completed).

#### Phase 34: TUI Scaling Contention Fix, Audit Warning/Drift Gates & CLI Blueprint CRUD (Done)
- **Goal:** Resolve all 4 active-phase (`production`) pending items (`BUG-0094`, `TASK-0178`, `FEAT-0017`, `FEAT-0016`), keeping `scripts/*` in `**Forbidden paths:**` and `BUG-0082`–`BUG-0085` + `BUG-0090` parked in `backlog`.
- **Done looks like:** `scale_list_by` and `scale_detail_by` normalize both side-column deltas from resolved `column_layout_for` widths with focused-column priority over opposing above-base slack so `+` never shrinks the focused pane, `-` never widens the unfocused pane, and `status_message` matches actual rendered column width even under `side_budget` contention (`80x24`) and post-shrink resizing (`140x36 -> 60x24`); `FindingKind::HierarchyDrift` is `FindingSeverity::Error` (failing `rktb audit --strict`) and `rktb audit --fail-on-warnings` fails on any `[ERROR]` or `[WARN]` (including `UnpushedFeatures`); `rktb component add|edit|remove` and `rktb connect add|remove` keep `parent_id`, `EdgeKind::Contains`, and globally unique grid coordinates synchronized with cycle/overlap/argument validation and atomic rollback; and unit + E2E tests plus `README.md` lock in all new behaviors.
- **Steps:** `STEP 34A`–`STEP 34E` (completed).

#### Phase 35: TUI `UpdateConnection` `Contains` Reparenting Fix (Done)
- **Goal:** Resolve the sole active-phase (`production`) pending item (`BUG-0095`) in `rocket_bench_tui`, keeping `scripts/*` in `**Forbidden paths:**` and all 8 `backlog` items parked.
- **Done looks like:** `ModalAction::UpdateConnection` (`src/tui/app/actions.rs`) prunes any other `EdgeKind::Contains` edge targeting `to` (both competing prior-parent edges and duplicate same-parent `Contains` edges) before saving when `kind == EdgeKind::Contains`, preserves non-`Contains` edges and transactional rollback on `save_component` failure, yields zero `FindingKind::HierarchyDrift` errors in `audit_project` (in memory and reloaded from disk), and is covered by unit tests in `src/tui/app/mod.rs`.
- **Steps:** `STEP 35A` (completed).

#### Phase 36: RustSec `serde_json` & Yanked `serde` Remediation, CI Schedule Stagger & `v0.1.1` Patch Release (Done)
- **Goal:** Resolve all 3 `serde_json` RustSec advisories (`RUSTSEC-2026-0649`, `RUSTSEC-2026-0650`, `RUSTSEC-2026-0659`) and all 3 yanked `serde` / `serde_core` / `serde_derive` `1.0.229` denied warnings, mitigate the scheduled Monday `:00` UTC `macos-latest` runner starvation in `.github/workflows/ci.yml` without weakening macOS CI coverage, bump Rocket Bench to `0.1.1`, and push/verify/tag `v0.1.1` (`post_production` stage, `scripts/*` kept in `**Forbidden paths:**`, 8 `backlog` items parked).
- **Done looks like:** `Cargo.toml` requires `serde = { version = "1.0.230", features = ["derive"] }` and `serde_json = "1.0.157"`, and `Cargo.lock` resolves `serde`/`serde_core`/`serde_derive >= 1.0.230` and `serde_json >= 1.0.157` with `tests/ci_parity.rs` locking both manifest and lockfile floors; `.github/workflows/ci.yml` keeps `[ubuntu-latest, macos-latest, windows-latest]` and staggers its weekly cron to `"37 11 * * 1"` with a parity test rejecting top-of-hour/missing schedules; `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, and `README.md` reflect `0.1.1` with `cargo test --workspace --locked` and `cargo package --locked --allow-dirty` passing; and `[USER] 36D` pushes `master`, verifies all 5 live GitHub Actions `CI` jobs pass green (including `Security Audit & Script Checks` and `Check (macos-latest)`), and pushes tag `v0.1.1` to publish the patch release.
- **Steps:** `STEP 36A`–`STEP 36C`, `[USER] 36D` (completed; tagged `v0.1.1`).

#### Phase 37: Release Notes Automation, `main` Branch Cutover, Docs/Editor Compliance & Latest Crates (`v0.1.2`) (Done)
- **Goal:** Eliminate blank GitHub Release descriptions (backfilling `v0.1.1` and `v0.1.0` and automating `CHANGELOG.md` release-body extraction in `.github/workflows/release.yml`), standardize `Rocket-Bench`'s default branch from `master` to `main`, bring documentation and external editor resolution into compliance with `documentation-policy.md` and `editor-policy.md`, upgrade all direct dependencies (`toml` `1.2`, `ron` `0.12`, plus `Cargo.lock` refresh) with clean `cargo audit --deny warnings`, and cut patch release `v0.1.2` (routine `Neon Medium`/`Neon High`; no `Carbon` escalation).
- **Done looks like:** `Cargo.toml` / `Cargo.lock` use latest stable `toml = "1.2"` and `ron = "0.12"` (plus refreshed patches) with `std::mem::size_of::<RbError>() < 128`, manifest/lockfile guards in `tests/ci_parity.rs`, and clean `cargo audit --deny warnings`; `src/tui/terminal.rs` resolves `$VISUAL` → `$EDITOR` → `nano` with zero `vi`/`vim`/`nvim` references in code or tests; `.github/workflows/release.yml` extracts the tagged version's `CHANGELOG.md` section via POSIX `awk` into `body_path` (failing if missing, verified by `tests/ci_parity.rs`) and `.github/workflows/ci.yml` targets `main`; `README.md` is a concise overview with a Git-browsable navigation index linking categorized `docs/` guides (`docs/cli.md`, `docs/tui.md`, `docs/workspace-and-themes.md`, `docs/adapters.md`), single-unit command/validation blocks, explicit starting context/transitions, concrete `$PATH` instructions, and `main` branch references (with tightened factual `Cargo.toml` description and updated `.rocket/components/docs.toml`); and `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, and `README.md` reflect `0.1.2`.
- **Steps:** `STEP 37A`–`STEP 37E` (completed); `[USER] 37F` (`master` -> `main` cutover completed; remaining `v0.1.1`/`v0.1.0` backfills and `v0.1.2` tag superseded by `[USER] 38E`).

#### Phase 38: Backlog CLI/TUI Hardening, Documentation Precision & `v0.1.2` Release Cut
- **Goal:** Resolve the 6 promoted backlog items (`BUG-0096`, `BUG-0097`, `BUG-0098` in `rocket_bench`; `BUG-0090` in `rocket_bench_tui` strictly under `editor-policy.md`; `BUG-0099`, `BUG-0100` in `docs`), update unreleased `CHANGELOG.md` `## [0.1.2]` notes with a `tests/ci_parity.rs` banned-editor guard, and complete the `v0.1.2` release cut and push (`[USER] 38E`).
- **Target Nebulous stage:** `post_production` (`BUG-0082`–`BUG-0085` remain parked in `backlog/docs`).
- **Stage transition:** None in Phase 38. Next planned transition: `post_production -> production` when opening a new `v0.2.0` feature development cycle.
- **`.rocket/` alignment:** Existing parent/sub-component hierarchy (`rocket_bench` → `rocket_bench_model`, `rocket_bench_audit`, `rocket_bench_export`, `rocket_bench_adapter`, `rocket_bench_tui`; standalone `docs` and `scripts`) remains unchanged; `rktb --path . audit --strict --fail-on-warnings` must pass cleanly.
- **Done looks like:** `resolve_add_grid_pos` auto-expansion skips pre-existing out-of-bounds occupied cells (`BUG-0096`), `ComponentCommand::Add` prunes pre-existing dangling `Contains` edges targeting the new ID (`BUG-0098`), and `ComponentCommand::{Add, Edit, Remove}` propagate rollback failures inside `RbError::Io` (`BUG-0097`); `src/tui/terminal.rs` uses the `editor-policy.md`-compliant `nano` -> `micro` -> `scriptui` default fallback chain on `NotFound` (never falling back for explicit `$VISUAL`/`$EDITOR`) with an actionable missing-editor error (`BUG-0090`); `docs/cli.md`, `docs/adapters.md`, `docs/tui.md`, and `tests/e2e.rs` accurately document and verify exit code `2`, multi-adapter `external_id` merge/dedup + unique-title linking, and the editor fallback chain (`BUG-0099`, `BUG-0100`); `CHANGELOG.md` `## [0.1.2]` reflects all Phase 37 + Phase 38 changes and passes `tests/ci_parity.rs` release extraction plus the new banned-editor parity test; and `[USER] 38E` pushes `main`, confirms live CI green, backfills `v0.1.1`/`v0.1.0` GitHub Releases, and tags/pushes `v0.1.2`.
- **Step titles:**
  1. `STEP 38A`: Harden CLI component CRUD (`resolve_add_grid_pos` OOB auto-expand, dangling `Contains` pruning, and rollback error propagation)
  2. `STEP 38B`: Add `nano` -> `micro` -> `scriptui` default editor fallback chain and actionable missing-editor error in `src/tui/terminal.rs`
  3. `STEP 38C`: Update `docs/cli.md`, `docs/adapters.md`, `docs/tui.md` and add `clap` exit-code-2 E2E coverage in `tests/e2e.rs`
  4. `STEP 38D`: Roll Phase 38 fixes into `CHANGELOG.md` `## [0.1.2]` and add banned-editor guard in `tests/ci_parity.rs`
  5. `[USER] 38E`: Push `main`, verify live CI green, backfill `v0.1.1`/`v0.1.0` GitHub Releases, and tag/push `v0.1.2`

_Note (`TASK-0060`): the 117-column footer layout is accepted as-is because it keeps `? help` and `q quit` visible at 80 columns._

### Open Questions

_None._

### Parked

Tracked in neb: `neb list --status pending`. Reviewed at phase end; only picked items become steps.

---

## Phase 1 Step Blocks

### STEP 1A: Cargo Manifest, Error Types, and Core Domain Model

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 1A: Create Cargo.toml, src/lib.rs, src/error.rs, and src/model.rs defining the Rocket Factory domain types and unit tests.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml (NEW)
  - Cargo.lock (NEW)
  - src/lib.rs (NEW)
  - src/error.rs (NEW)
  - src/model.rs (NEW)
READ_ONLY_REFS:
  - Rocket Factory.md:1-25 (requirements overview)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/ or Cargo.toml.
  - No TUI or CLI crates (ratatui, crossterm, clap) in Cargo.toml yet.

[PRE_GATE]
true

[MUTATION_SPEC]
1. Cargo.toml (NEW) — create package manifest:
   - `[package]`: `name = "rocket-factory"`, `version = "0.1.0"`, `edition = "2021"`, `description = "Retro-futuristic TUI development planning platform"`.
   - `[lib]`: `name = "rocket_factory"`, `path = "src/lib.rs"`.
   - `[dependencies]`: `serde = { version = "1", features = ["derive"] }`, `serde_json = "1"`, `toml = "0.8"`, `ron = "0.8"`, `thiserror = "2"`.
   - `[dev-dependencies]`: `tempfile = "3"`.
2. src/lib.rs (NEW) — declare modules and re-export error result:
   - `pub mod error;`
   - `pub mod model;`
   - `pub use error::{RfError, RfResult};`
3. src/error.rs (NEW) — define `RfError` using `#[derive(Debug, thiserror::Error)]` and `pub type RfResult<T> = std::result::Result<T, RfError>;` with variants:
   - `Io { path: std::path::PathBuf, #[source] source: std::io::Error }` (`"I/O error at {path}: {source}"`)
   - `InvalidComponentId(String)` (`"invalid component id: {0}"`)
   - `PathEscape(std::path::PathBuf)` (`"path escapes workspace boundary: {0}"`)
   - `TomlParse { path: std::path::PathBuf, #[source] source: toml::de::Error }` (`"TOML parse error in {path}: {source}"`)
   - `TomlSerialize(#[from] toml::ser::Error)` (`"TOML serialization error: {0}"`)
   - `JsonSerialize(#[from] serde_json::Error)` (`"JSON serialization error: {0}"`)
   - `RonParse { path: std::path::PathBuf, #[source] source: ron::error::SpannedError }` (`"RON parse error in {path}: {source}"`)
   - `NotFound(String)` (`"not found: {0}"`)
   - `AlreadyExists(String)` (`"already exists: {0}"`)
4. src/model.rs (NEW) — define serde (`Serialize, Deserialize`) domain types:
   - `pub struct GridPos { pub col: u16, pub row: u16 }` (`Debug, Clone, Copy, PartialEq, Eq, Hash, Default`).
   - `pub enum ComponentKind { UiView, DataStream, ServiceCore, CliTool, Storage, Custom }` (`Debug, Clone, Copy, PartialEq, Eq, Hash, Default` with `#[default] Custom` and `#[serde(rename_all = "snake_case")]`).
   - `pub enum EdgeKind { DependsOn, DataFlow, Renders, Invokes, Custom }` (`Debug, Clone, Copy, PartialEq, Eq, Hash, Default` with `#[default] DependsOn` and `#[serde(rename_all = "snake_case")]`).
   - `pub enum TaskStatus { Pending, InProgress, Blocked, Complete }` (`Debug, Clone, Copy, PartialEq, Eq, Hash, Default` with `#[default] Pending` and `#[serde(rename_all = "snake_case")]`).
   - `pub enum CardStatus { Gap, Planned, InProgress, Blocked, Complete }` (`Debug, Clone, Copy, PartialEq, Eq, Hash`).
   - `pub struct ExternalTaskRef { pub external_id: String, pub title: String, pub status: TaskStatus }` (`Debug, Clone, PartialEq, Eq`).
   - `pub struct FeatureItem { pub id: String, pub title: String, pub pushed: bool, pub external_id: Option<String> }` (`Debug, Clone, PartialEq, Eq`).
   - `pub struct Connection { pub from: String, pub to: String, pub kind: EdgeKind, pub label: Option<String> }` (`Debug, Clone, PartialEq, Eq`).
   - `pub struct Component { pub id: String, pub name: String, pub kind: ComponentKind, pub description: String, pub relative_path: Option<String>, pub position: GridPos, pub tags: Vec<String>, pub tech_stack: Vec<String>, pub files: Vec<String>, pub flags: Vec<String>, pub features: Vec<FeatureItem>, pub external_tasks: Vec<ExternalTaskRef>, #[serde(skip)] pub markdown_body: String }` (`Debug, Clone, PartialEq, Eq`).
   - `pub struct GridConfig { pub cols: u16, pub rows: u16 }` (`Debug, Clone, Copy, PartialEq, Eq`; `Default` returns `cols: 8, rows: 6`).
   - `pub struct ProjectConfig { pub name: String, pub description: String, pub theme: String, pub active_adapters: Vec<String>, pub grid: GridConfig, pub connections: Vec<Connection> }` (`Debug, Clone, PartialEq, Eq`).
   - `pub struct Project { pub config: ProjectConfig, pub components: Vec<Component> }` (`Debug, Clone, PartialEq, Eq`).
   - Helper method `impl Project { pub fn component(&self, id: &str) -> Option<&Component> }` and `pub fn component_mut(&mut self, id: &str) -> Option<&mut Component>`.
5. Tests in `src/model.rs`:
   - `model_toml_roundtrip`: construct a `ProjectConfig` with 1 `Connection` (`EdgeKind::DataFlow`, label `Some("events".into())`) and a `Component` with `ComponentKind::UiView`, 1 `FeatureItem`, and 1 `ExternalTaskRef` (`TaskStatus::Complete`); serialize both with `toml::to_string_pretty` and deserialize back; assert equality (`assert_eq!(parsed_cfg, cfg)` and `assert_eq!(parsed_comp, comp)` with `markdown_body` empty).
   - `project_component_lookup`: construct a `Project` with 2 components (`"ui_view"`, `"stream_core"`); assert `project.component("ui_view").is_some()` and `project.component("missing").is_none()`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub struct Project\b' src/model.rs && grep -qE 'pub enum RfError\b' src/error.rs && ! grep -rqi 'nebulous' src/ Cargo.toml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 1B: Atomic `.rocket/` Workspace Storage

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 1B: Implement atomic, path-safe .rocket/ workspace persistence (TOML + Markdown) in src/storage.rs and expose it from src/lib.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/storage.rs (NEW)
  - src/lib.rs
READ_ONLY_REFS:
  - src/error.rs:1-40 (RfError, RfResult)
  - src/model.rs:1-140 (Project, ProjectConfig, Component, GridConfig)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub struct Project\b' src/model.rs && grep -qE 'pub enum RfError\b' src/error.rs

[MUTATION_SPEC]
1. src/lib.rs — anchor `pub mod model;` → add `pub mod storage;` directly beneath it.
2. src/storage.rs (NEW) — define workspace constants and functions:
   - `pub const ROCKET_DIR: &str = ".rocket";`
   - `pub const PROJECT_FILE: &str = "project.toml";`
   - `pub const COMPONENTS_DIR: &str = "components";`
   - `pub fn validate_component_id(id: &str) -> RfResult<()>`: rejects empty strings, strings longer than 64 chars, or any char outside `a-z`, `0-9`, `_`, `-` (and rejects leading `-`), returning `Err(RfError::InvalidComponentId(id.to_string()))`.
   - `fn atomic_write(path: &std::path::Path, contents: &str) -> RfResult<()>`: writes to a sibling temporary file `<filename>.tmp.<pid>` in the same parent directory, flushes/syncs, and atomically renames to `path` via `std::fs::rename`.
   - `fn ensure_contained(base: &std::path::Path, candidate: &std::path::Path) -> RfResult<std::path::PathBuf>`: canonicalizes `base` and verifies the target parent canonicalizes within `base` (`starts_with`), returning `Err(RfError::PathEscape(candidate.to_path_buf()))` on escape.
   - `pub fn init_workspace(root: &std::path::Path, name: &str, description: &str) -> RfResult<Project>`: creates `<root>/.rocket/components/`, fails with `RfError::AlreadyExists` if `<root>/.rocket/project.toml` already exists, writes default `ProjectConfig` (`theme = "crt_amber"`, `active_adapters = []`, `grid = GridConfig::default()`, `connections = []`) atomically, and returns `Project`.
   - `pub fn save_project_config(root: &std::path::Path, config: &ProjectConfig) -> RfResult<()>`: validates containment and atomically writes `<root>/.rocket/project.toml`.
   - `pub fn save_component(root: &std::path::Path, component: &Component) -> RfResult<()>`: calls `validate_component_id(&component.id)`, verifies containment inside `<root>/.rocket/components/`, atomically writes `<id>.toml` and `<id>.md` (`component.markdown_body`).
   - `pub fn delete_component(root: &std::path::Path, id: &str) -> RfResult<()>`: validates id and containment, removes `<id>.toml` (returning `RfError::NotFound` if missing) and removes `<id>.md` if present.
   - `pub fn load_project(root: &std::path::Path) -> RfResult<Project>`: reads `<root>/.rocket/project.toml` (returning `RfError::NotFound` if missing), scans `<root>/.rocket/components/*.toml` sorted by filename, parses each `Component`, loads companion `<id>.md` if present (default empty string), and returns `Project`.
3. Tests in `src/storage.rs`:
   - `storage_init_save_load_roundtrip`: use `tempfile::tempdir()`; call `init_workspace(dir.path(), "demo-app", "Demo")`; save a component `"view_box"` with `markdown_body = "# View Box\nDetails\n".to_string()`; call `load_project(dir.path())`; assert `loaded.config.name == "demo-app"`, `loaded.components.len() == 1`, `loaded.components[0].id == "view_box"`, and `loaded.components[0].markdown_body == "# View Box\nDetails\n"`.
   - `storage_rejects_invalid_and_traversal_ids`: assert `validate_component_id("../escape").is_err()`, `validate_component_id("UpperCase").is_err()`, `validate_component_id("").is_err()`, and `validate_component_id("valid_id-1").is_ok()`.
   - `storage_delete_component_removes_both_files`: init workspace, save `"stream_1"`, call `delete_component(dir.path(), "stream_1")`, assert `load_project(dir.path()).unwrap().components.is_empty()` and assert deleting again returns `Err(RfError::NotFound(_))`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn load_project\b' src/storage.rs && grep -qE 'pub fn save_component\b' src/storage.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 1C: Planning-First Component Archetypes

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 1C: Implement planning-first component archetype templates in src/archetype.rs and expose them from src/lib.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/archetype.rs (NEW)
  - src/lib.rs
READ_ONLY_REFS:
  - src/model.rs:1-140 (Component, ComponentKind, FeatureItem, GridPos)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No filesystem I/O inside src/archetype.rs (pure data constructors only).

[PRE_GATE]
grep -qE 'pub enum ComponentKind\b' src/model.rs

[MUTATION_SPEC]
1. src/lib.rs — anchor `pub mod model;` → add `pub mod archetype;` beneath `pub mod model;` (preserving any other existing `pub mod` lines).
2. src/archetype.rs (NEW) — define archetype descriptor and scaffold builder:
   - `pub struct ArchetypeSpec { pub kind: ComponentKind, pub label: &'static str, pub summary: &'static str, pub default_tags: &'static [&'static str], pub starter_features: &'static [&'static str], pub markdown_template: &'static str }` (`Debug, Clone, Copy`).
   - `pub const ARCHETYPES: &[ArchetypeSpec]` containing exactly 6 entries covering every `ComponentKind` variant:
     1. `ComponentKind::UiView` (`label: "UI View"`, `default_tags: &["ui", "view"]`, `starter_features: &["Define layout and container bounds", "Wire state bindings and input handling"]`)
     2. `ComponentKind::DataStream` (`label: "Data Stream"`, `default_tags: &["data", "stream"]`, `starter_features: &["Define payload schema and framing", "Implement producer/consumer pipeline"]`)
     3. `ComponentKind::ServiceCore` (`label: "Service Core"`, `default_tags: &["core", "service"]`, `starter_features: &["Define domain API and error contracts", "Implement core business logic"]`)
     4. `ComponentKind::CliTool` (`label: "CLI Tool"`, `default_tags: &["cli"]`, `starter_features: &["Define argument parser and subcommands", "Implement exit codes and output formatting"]`)
     5. `ComponentKind::Storage` (`label: "Storage"`, `default_tags: &["storage", "persistence"]`, `starter_features: &["Define persistence schema and migrations", "Implement atomic read/write layer"]`)
     6. `ComponentKind::Custom` (`label: "Custom"`, `default_tags: &["custom"]`, `starter_features: &["Define component responsibilities"]`)
   - `pub fn archetype_for(kind: ComponentKind) -> &'static ArchetypeSpec`: matches `kind` to its entry in `ARCHETYPES`.
   - `pub fn scaffold_component(id: &str, name: &str, kind: ComponentKind, position: GridPos) -> Component`: builds a `Component` with `id`, `name`, `kind`, `description` set to `spec.summary`, `position`, `tags` cloned from `spec.default_tags`, `features` generated as `FeatureItem { id: format!("{id}_f{}", idx + 1), title: (*title).to_string(), pushed: false, external_id: None }`, `external_tasks: Vec::new()`, and `markdown_body` formatted as `format!("# {name}\n\n{}", spec.markdown_template)`.
3. Tests in `src/archetype.rs`:
   - `archetype_covers_all_kinds`: iterate over `[ComponentKind::UiView, ComponentKind::DataStream, ComponentKind::ServiceCore, ComponentKind::CliTool, ComponentKind::Storage, ComponentKind::Custom]`; assert `archetype_for(kind).kind == kind` and `!archetype_for(kind).starter_features.is_empty()`.
   - `scaffold_ui_view_populates_features_and_markdown`: call `scaffold_component("main_view", "Main View", ComponentKind::UiView, GridPos { col: 2, row: 1 })`; assert `comp.id == "main_view"`, `comp.features.len() == 2`, `comp.features[0].id == "main_view_f1"`, `comp.markdown_body.starts_with("# Main View\n\n")`, and `comp.tags.contains(&"ui".to_string())`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn scaffold_component\b' src/archetype.rs && grep -qE 'pub const ARCHETYPES\b' src/archetype.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 1D: Coverage Audit and Card Status Engine

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 1D: Implement card status computation and overlooked-component coverage auditing in src/audit.rs and expose it from src/lib.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/audit.rs (NEW)
  - src/lib.rs
READ_ONLY_REFS:
  - src/model.rs:1-140 (Project, Component, CardStatus, TaskStatus, Connection, FeatureItem, ExternalTaskRef)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub enum CardStatus\b' src/model.rs

[MUTATION_SPEC]
1. src/lib.rs — anchor `pub mod model;` → add `pub mod audit;` beneath `pub mod model;` (preserving any other existing `pub mod` lines).
2. src/audit.rs (NEW) — define status computation, audit finding types, and project audit engine:
   - `pub enum FindingSeverity { Warning, Error }` (`Debug, Clone, Copy, PartialEq, Eq`).
   - `pub enum FindingKind { UntrackedComponent, UnpushedFeatures, DanglingConnection }` (`Debug, Clone, Copy, PartialEq, Eq`).
   - `pub struct AuditFinding { pub severity: FindingSeverity, pub kind: FindingKind, pub component_id: Option<String>, pub message: String }` (`Debug, Clone, PartialEq, Eq`).
   - `pub struct TaskProgress { pub complete: usize, pub total: usize }` (`Debug, Clone, Copy, PartialEq, Eq`).
   - `pub fn compute_card_status(component: &Component) -> CardStatus`:
     - If `component.external_tasks.is_empty()` and `component.features.is_empty()` → `CardStatus::Gap`.
     - If `component.external_tasks.is_empty()` and `!component.features.is_empty()` → `CardStatus::Planned`.
     - If any task in `component.external_tasks` has `TaskStatus::Blocked` → `CardStatus::Blocked`.
     - If all tasks in `component.external_tasks` have `TaskStatus::Complete` → `CardStatus::Complete`.
     - Otherwise → `CardStatus::InProgress`.
   - `pub fn task_progress(component: &Component) -> TaskProgress`: counts `complete` (`status == TaskStatus::Complete`) and `total` (`external_tasks.len()`).
   - `pub fn audit_project(project: &Project) -> Vec<AuditFinding>`:
     - Collects valid component IDs into a `HashSet<&str>`.
     - For each component:
       - If `component.external_tasks.is_empty() && component.features.is_empty()`: push `AuditFinding` with `FindingSeverity::Error`, `FindingKind::UntrackedComponent`, `component_id: Some(component.id.clone())`, `message: format!("Component '{}' has no features or linked tasks", component.id)`.
       - Else if `component.external_tasks.is_empty()` and any feature has `!feature.pushed`: push `AuditFinding` with `FindingSeverity::Warning`, `FindingKind::UnpushedFeatures`, `component_id: Some(component.id.clone())`, `message: format!("Component '{}' has unpushed local features and no linked tasks", component.id)`.
       - Else if any feature has `!feature.pushed`: push `AuditFinding` with `FindingSeverity::Warning`, `FindingKind::UnpushedFeatures`, `component_id: Some(component.id.clone())`, `message: format!("Component '{}' has {} unpushed local feature(s)", component.id, unpushed_count)`.
     - For each connection in `project.config.connections`:
       - If `!ids.contains(conn.from.as_str()) || !ids.contains(conn.to.as_str())`: push `AuditFinding` with `FindingSeverity::Error`, `FindingKind::DanglingConnection`, `component_id: None`, `message: format!("Connection '{} -> {}' references missing component", conn.from, conn.to)`.
3. Tests in `src/audit.rs`:
   - `card_status_transitions`: verify all 5 `CardStatus` outcomes: empty component -> `Gap`; local feature only -> `Planned`; mixed `Pending`/`Complete` external tasks -> `InProgress`; any `Blocked` task -> `Blocked`; all `Complete` external tasks -> `Complete`.
   - `audit_flags_untracked_view_box_and_dangling_edge`: build a `Project` with `"data_stream"` (1 `Complete` external task) and `"view_box"` (0 features, 0 external tasks), plus a connection `"data_stream" -> "ghost_node"`; call `audit_project(&project)`; assert findings contain an `UntrackedComponent` for `"view_box"` and a `DanglingConnection` for `"ghost_node"`.
   - `task_progress_counts_completed_tasks`: build component with 2 `Complete` and 1 `InProgress` external tasks; assert `task_progress(&comp) == TaskProgress { complete: 2, total: 3 }`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn compute_card_status\b' src/audit.rs && grep -qE 'pub fn audit_project\b' src/audit.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 1E: Tool-Agnostic Canonical Exporters (TOML Manifest, Roadmap MD, JSON)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 1E: Implement tool-agnostic TOML manifest, Markdown roadmap table, and canonical JSON exporters in src/export.rs and expose them from src/lib.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/export.rs (NEW)
  - src/lib.rs
READ_ONLY_REFS:
  - src/error.rs:1-40 (RfError, RfResult)
  - src/model.rs:1-140 (Project, Component, ComponentKind, Connection, FeatureItem)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub struct Project\b' src/model.rs

[MUTATION_SPEC]
1. src/lib.rs — anchor `pub mod model;` → add `pub mod export;` beneath `pub mod model;` (preserving any other existing `pub mod` lines).
2. src/export.rs (NEW) — implement three canonical exporters:
   - `#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)] pub struct ExportDependency { pub target: String, pub kind: EdgeKind, pub label: Option<String> }`
   - `#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)] pub struct ComponentManifestExport { pub id: String, pub name: String, pub component_type: String, pub relative_path: Option<String>, pub description: String, pub tags: Vec<String>, pub tech_stack: Vec<String>, pub files: Vec<String>, pub flags: Vec<String>, pub dependencies: Vec<ExportDependency> }`
   - `pub fn map_component_type(kind: ComponentKind) -> &'static str`: maps `UiView => "ui_crate"`, `DataStream => "rust_crate"`, `ServiceCore => "rust_crate"`, `CliTool => "cli_crate"`, `Storage => "rust_crate"`, `Custom => "custom"`.
   - `pub fn export_component_manifest_toml(project: &Project, component_id: &str) -> RfResult<String>`: looks up `component_id` (or `Err(RfError::NotFound(...))`), gathers outgoing `project.config.connections` where `conn.from == component_id` into `dependencies`, builds `ComponentManifestExport`, and serializes with `toml::to_string_pretty`.
   - `pub fn export_roadmap_markdown(project: &Project) -> String`: generates a Markdown document with `# <project.config.name> — Blueprint Roadmap`, an `## Up Next` table with columns `| # | Source Ref | Component | Feature | Status |` listing every component's features (1-based index, `Source Ref` = `FEAT <component.id>:<feature.id>`, `Status` = `"pushed"` if `feature.pushed` else `"planned"`), and a `## Components Without Tasks` section listing any component with `features.is_empty() && external_tasks.is_empty()`.
   - `pub fn export_project_json(project: &Project) -> RfResult<String>`: serializes `project` with `serde_json::to_string_pretty`.
3. Tests in `src/export.rs`:
   - `export_manifest_toml_includes_dependencies_and_type`: build a `Project` with `"ui_box"` (`ComponentKind::UiView`), `"core_bus"` (`ComponentKind::DataStream`), and connection `"ui_box" -> "core_bus"` (`EdgeKind::DataFlow`); call `export_component_manifest_toml(&project, "ui_box").unwrap()`; assert output contains `component_type = "ui_crate"`, `id = "ui_box"`, and `target = "core_bus"`.
   - `export_roadmap_markdown_lists_features_and_gaps`: build a `Project` with `"core_bus"` (1 unpushed feature `"f1": "Stream events"`) and `"view_box"` (0 features, 0 external tasks); call `export_roadmap_markdown(&project)`; assert output contains `FEAT core_bus:f1`, `Stream events`, and `view_box` under `## Components Without Tasks`.
   - `export_project_json_valid_json`: call `export_project_json(&project).unwrap()`; parse with `serde_json::from_str::<serde_json::Value>` and assert `val["config"]["name"] == "demo"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn export_component_manifest_toml\b' src/export.rs && grep -qE 'pub fn export_roadmap_markdown\b' src/export.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 1F: RON Theme System and Default CRT Amber Palette

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 1F: Implement RON-based theme loading and bundled CRT amber-on-black default palette in src/theme.rs and expose it from src/lib.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/theme.rs (NEW)
  - src/lib.rs
READ_ONLY_REFS:
  - src/error.rs:1-40 (RfError, RfResult)
  - Rocket Factory.md:20-25 (aesthetics and CRT amber theme requirements)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No ratatui dependency in src/theme.rs (use plain RGB tuples/structs so core stays UI-library-agnostic).
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'ron =' Cargo.toml

[MUTATION_SPEC]
1. src/lib.rs — anchor `pub mod model;` → add `pub mod theme;` beneath `pub mod model;` (preserving any other existing `pub mod` lines).
2. src/theme.rs (NEW) — define RGB color and RON theme types + loader:
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)] pub struct RgbColor { pub r: u8, pub g: u8, pub b: u8 }`
   - `#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)] pub struct ThemePalette`:
     - `pub background: RgbColor`
     - `pub surface: RgbColor`
     - `pub foreground: RgbColor`
     - `pub muted: RgbColor`
     - `pub accent: RgbColor`
     - `pub border_default: RgbColor`
     - `pub border_focused: RgbColor`
     - `pub status_gap: RgbColor`
     - `pub status_planned: RgbColor`
     - `pub status_in_progress: RgbColor`
     - `pub status_blocked: RgbColor`
     - `pub status_complete: RgbColor`
     - `pub md_heading: RgbColor`
     - `pub md_code: RgbColor`
     - `pub alert_warn: RgbColor`
     - `pub alert_error: RgbColor`
   - `#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)] pub struct Theme { pub name: String, pub palette: ThemePalette }`
   - `pub const DEFAULT_CRT_AMBER_RON: &str`: embedded RON string for `"crt_amber"` with pure CRT black background `(10, 10, 8)`, phosphor amber foreground `(255, 176, 0)`, bright amber focus `(255, 209, 102)`, phosphor green complete border `(64, 224, 112)`, alert red blocked/error `(255, 82, 82)`, cyan/teal code highlight `(94, 212, 212)`, and differentiated amber/gold heading & warning tones.
   - `pub fn default_theme() -> RfResult<Theme>`: parses `DEFAULT_CRT_AMBER_RON` via `ron::from_str`.
   - `pub fn load_theme_file(path: &std::path::Path) -> RfResult<Theme>`: reads file and parses RON, returning `RfError::Io` or `RfError::RonParse`.
   - `pub fn resolve_theme(theme_name: &str, search_dirs: &[std::path::PathBuf]) -> RfResult<Theme>`: if `<dir>/<theme_name>.ron` exists in any `search_dirs` (checked in order), loads it via `load_theme_file`; if `theme_name == "crt_amber"` and no override file exists, returns `default_theme()`; otherwise returns `Err(RfError::NotFound(format!("theme '{theme_name}'")))`.
3. Tests in `src/theme.rs`:
   - `default_crt_amber_theme_parses_with_green_complete_border`: call `let t = default_theme().unwrap();`; assert `t.name == "crt_amber"`, `t.palette.background == RgbColor { r: 10, g: 10, b: 8 }`, `t.palette.foreground == RgbColor { r: 255, g: 176, b: 0 }`, and `t.palette.status_complete.g > t.palette.status_complete.r`.
   - `resolve_theme_loads_override_file`: create `tempfile::tempdir()`, write a custom `ocean.ron` theme file, call `resolve_theme("ocean", &[dir.path().to_path_buf()]).unwrap()`, assert `theme.name == "ocean"`; also assert `resolve_theme("nonexistent", &[dir.path().to_path_buf()]).is_err()`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn resolve_theme\b' src/theme.rs && grep -qE 'pub const DEFAULT_CRT_AMBER_RON\b' src/theme.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 2 Step Blocks

### STEP 2A: Adapter Configuration Schema, Loader, and Status Reconciliation

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 2A: Add RfError::Adapter and implement adapter configuration loading, active adapter resolution, and pulled task status reconciliation in src/adapter.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/adapter.rs (NEW)
  - src/error.rs
  - src/lib.rs
READ_ONLY_REFS:
  - src/error.rs:35-45 (RfError, RfResult)
  - src/model.rs:48-90 (ExternalTaskRef, FeatureItem, Component, TaskStatus, Project)
  - src/lib.rs:1-10 (module declarations)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No subprocess execution in src/adapter.rs yet (belongs to STEP 2B).
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub struct ExternalTaskRef\b' src/model.rs && grep -qE 'pub enum RfError\b' src/error.rs

[MUTATION_SPEC]
1. src/error.rs:40 — anchor `AlreadyExists(String),` → add variant directly below it:
   - `#[error("adapter error: {0}")]`
   - `Adapter(String),`
2. src/lib.rs:1 — anchor `pub mod archetype;` → add `pub mod adapter;` directly above `pub mod archetype;`.
3. src/adapter.rs (NEW) — define adapter config, wire payload types, loader, and reconciler:
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)] #[serde(rename_all = "snake_case")] pub enum ExportFormat { TomlManifest, MarkdownRoadmap, #[default] Json }`
   - `#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)] pub struct CommandSpec { pub program: String, #[serde(default)] pub args: Vec<String> }`
   - `#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)] pub struct AdapterConfig { pub name: String, #[serde(default)] pub export_format: ExportFormat, pub push_component_cmd: Option<CommandSpec>, pub push_feature_cmd: Option<CommandSpec>, pub pull_status_cmd: Option<CommandSpec> }`
   - `#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)] pub struct AdaptersFile { #[serde(default)] pub adapters: Vec<AdapterConfig> }`
   - `#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)] pub struct PulledComponentStatus { pub component_id: String, #[serde(default)] pub tasks: Vec<ExternalTaskRef> }`
   - `#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)] pub struct PullStatusResponse { #[serde(default)] pub components: Vec<PulledComponentStatus> }`
   - `#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)] pub struct PushFeaturePayload { pub component_id: String, pub feature: FeatureItem }`
   - `#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)] pub struct PushResponse { pub external_id: Option<String>, pub message: Option<String> }`
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct ReconcileSummary { pub components_updated: usize, pub tasks_synced: usize, pub features_linked: usize }`
   - `pub fn load_adapters_file(path: &std::path::Path) -> RfResult<AdaptersFile>`: reads `path` (if `ErrorKind::NotFound`, returns `Ok(AdaptersFile::default())`) and parses TOML into `AdaptersFile`.
   - `pub fn resolve_active_adapters<'a>(file: &'a AdaptersFile, active_names: &[String]) -> RfResult<Vec<&'a AdapterConfig>>`: for each name in `active_names`, finds matching `AdapterConfig` by `name` in `file.adapters` or returns `Err(RfError::NotFound(format!("adapter '{name}'")))`.
   - `pub fn reconcile_status(project: &mut Project, response: &PullStatusResponse) -> ReconcileSummary`: for each `PulledComponentStatus` in `response.components`, looks up `project.component_mut(&entry.component_id)`. If found: replaces `component.external_tasks = entry.tasks.clone()`; increments `components_updated` by 1 and adds `entry.tasks.len()` to `tasks_synced`; for each `feature` in `&mut component.features`, if `feature.external_id` matches any task's `external_id` in `entry.tasks` (or if `feature.external_id.is_none()` and a task's `title == feature.title`), sets `feature.pushed = true`, sets `feature.external_id = Some(task.external_id.clone())`, and increments `features_linked`.
4. Tests in `src/adapter.rs`:
   - `load_adapters_file_missing_returns_default`: call `load_adapters_file(dir.path().join("missing.toml").as_path()).unwrap()`; assert `file.adapters.is_empty()`.
   - `load_and_resolve_active_adapters`: write an `adapters.toml` with 2 adapters (`"tracker_a"`, `"tracker_b"`); assert `resolve_active_adapters(&file, &["tracker_b".to_string()]).unwrap()` returns length 1 with `name == "tracker_b"`, and resolving `"unknown"` returns `Err(RfError::NotFound(_))`.
   - `reconcile_status_updates_tasks_and_links_features`: build a `Project` with component `"view_box"` having 1 unpushed feature (`id: "f1"`, `title: "Render card"`, `pushed: false`, `external_id: None`); reconcile a `PullStatusResponse` with `component_id: "view_box"` and 1 task (`external_id: "EXT-1"`, `title: "Render card"`, `status: TaskStatus::Complete`); assert `summary == ReconcileSummary { components_updated: 1, tasks_synced: 1, features_linked: 1 }`, `project.component("view_box").unwrap().external_tasks.len() == 1`, and `project.component("view_box").unwrap().features[0].pushed`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn reconcile_status\b' src/adapter.rs && grep -qE 'pub fn load_adapters_file\b' src/adapter.rs && grep -qE 'Adapter\(String\)' src/error.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 2B: Subprocess Adapter Runner (Push Component, Push Feature, Pull Status)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 2B: Implement subprocess execution for push_component, push_feature, and pull_status in src/adapter.rs with canonical payload piping and mock-command unit tests.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/adapter.rs
READ_ONLY_REFS:
  - src/export.rs:40-115 (export_component_manifest_toml, export_roadmap_markdown, export_project_json)
  - src/error.rs:1-50 (RfError::Adapter, RfResult)
  - src/model.rs:48-130 (Project, Component, FeatureItem)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub fn reconcile_status\b' src/adapter.rs && grep -qE 'pub fn export_component_manifest_toml\b' src/export.rs

[MUTATION_SPEC]
1. src/adapter.rs — add subprocess helper and three public runner functions:
   - `fn run_command_with_stdin(spec: &CommandSpec, workdir: &std::path::Path, stdin_payload: &str) -> RfResult<String>`: spawns `std::process::Command::new(&spec.program)` with `.args(&spec.args)`, `.current_dir(workdir)`, `.stdin(Stdio::piped())`, `.stdout(Stdio::piped())`, `.stderr(Stdio::piped())`. Writes `stdin_payload.as_bytes()` to child stdin (dropping stdin handle before waiting), calls `wait_with_output()`. If `!output.status.success()`, returns `Err(RfError::Adapter(format!("command '{}' exited with {}: {}", spec.program, output.status, String::from_utf8_lossy(&output.stderr).trim())))`. Otherwise returns `Ok(String::from_utf8_lossy(&output.stdout).into_owned())`.
   - `pub fn run_push_component(adapter: &AdapterConfig, workdir: &std::path::Path, project: &Project, component_id: &str) -> RfResult<PushResponse>`: requires `adapter.push_component_cmd` (else `Err(RfError::Adapter(format!("adapter '{}' has no push_component_cmd", adapter.name)))`); formats payload according to `adapter.export_format`: `ExportFormat::TomlManifest` → `export_component_manifest_toml(project, component_id)?`, `ExportFormat::MarkdownRoadmap` → `export_roadmap_markdown(project)`, `ExportFormat::Json` → `serde_json::to_string_pretty(project.component(component_id).ok_or_else(|| RfError::NotFound(component_id.to_string()))?)?`. Invokes `run_command_with_stdin`. If trimmed stdout is empty, returns `Ok(PushResponse { external_id: None, message: None })`; else parses stdout as JSON `PushResponse` (mapping parse failure to `RfError::Adapter`).
   - `pub fn run_push_feature(adapter: &AdapterConfig, workdir: &std::path::Path, component_id: &str, feature: &FeatureItem) -> RfResult<PushResponse>`: requires `adapter.push_feature_cmd` (else `Err(RfError::Adapter(...))`); serializes `PushFeaturePayload { component_id: component_id.to_string(), feature: feature.clone() }` as JSON; invokes `run_command_with_stdin`; returns `PushResponse` (empty stdout -> `None` fields, non-empty -> parsed JSON).
   - `pub fn run_pull_status(adapter: &AdapterConfig, workdir: &std::path::Path, project: &Project) -> RfResult<PullStatusResponse>`: requires `adapter.pull_status_cmd` (else `Err(RfError::Adapter(...))`); serializes `export_project_json(project)?` as stdin; invokes `run_command_with_stdin`; parses stdout JSON into `PullStatusResponse` (mapping parse error to `RfError::Adapter`).
2. Tests in `src/adapter.rs`:
   - `run_push_component_pipes_toml_manifest_and_parses_response`: configure an `AdapterConfig` with `ExportFormat::TomlManifest` and `push_component_cmd = Some(CommandSpec { program: "sh".into(), args: vec!["-c".into(), "cat >/dev/null && printf '{\"external_id\":\"CMP-1\",\"message\":\"ok\"}'".into()] })`; invoke `run_push_component`; assert `resp.external_id.as_deref() == Some("CMP-1")`.
   - `run_pull_status_parses_json_tasks`: configure `pull_status_cmd` with `sh -c` outputting `{"components":[{"component_id":"view_box","tasks":[{"external_id":"T-1","title":"Draw box","status":"complete"}]}]}`; invoke `run_pull_status`; assert `resp.components.len() == 1` and `resp.components[0].tasks[0].status == TaskStatus::Complete`.
   - `run_command_nonzero_exit_returns_adapter_error`: configure `pull_status_cmd` with `sh -c "echo boom >&2; exit 2"`; assert `matches!(run_pull_status(&adapter, dir.path(), &project), Err(RfError::Adapter(msg)) if msg.contains("boom"))`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn run_push_component\b' src/adapter.rs && grep -qE 'pub fn run_pull_status\b' src/adapter.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 2C: Headless CLI Command Module (`rf init | audit | export | push | pull`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 2C: Add clap dependency and implement headless CLI command definitions and execution in src/cli.rs, exposed from src/lib.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - Cargo.lock
  - src/cli.rs (NEW)
  - src/lib.rs
READ_ONLY_REFS:
  - Cargo.toml:1-20 (dependencies)
  - src/storage.rs:105-265 (init_workspace, load_project, save_component)
  - src/audit.rs:70-135 (audit_project, FindingSeverity)
  - src/export.rs:40-115 (export_component_manifest_toml, export_roadmap_markdown, export_project_json)
  - src/adapter.rs:1-200 (load_adapters_file, resolve_active_adapters, run_push_component, run_push_feature, run_pull_status, reconcile_status)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No TUI crates (ratatui, crossterm) in Cargo.toml yet.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/ or Cargo.toml.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub fn run_push_component\b' src/adapter.rs && grep -qE 'pub fn run_pull_status\b' src/adapter.rs

[MUTATION_SPEC]
1. Cargo.toml:16 — anchor `thiserror = "2"` → add `clap = { version = "4", features = ["derive"] }` directly beneath it.
2. src/lib.rs:2 — anchor `pub mod archetype;` → add `pub mod cli;` beneath `pub mod audit;` (preserving alphabetical module order).
3. src/cli.rs (NEW) — implement clap structs and `run_cli`:
   - `#[derive(Debug, clap::Parser)] #[command(name = "rf", about = "Rocket Factory — retro-futuristic architecture planning TUI & CLI")] pub struct Cli { #[arg(long, global = true, default_value = ".")] pub path: std::path::PathBuf, #[arg(long, global = true)] pub adapters_file: Option<std::path::PathBuf>, #[command(subcommand)] pub command: Option<Command> }`
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)] pub enum ExportKind { Manifest, Roadmap, Json }`
   - `#[derive(Debug, clap::Subcommand)] pub enum Command`:
     - `Init { #[arg(long)] name: String, #[arg(long, default_value = "")] description: String }`
     - `Audit { #[arg(long)] strict: bool }`
     - `Export { #[arg(long, value_enum)] format: ExportKind, #[arg(long)] component: Option<String> }`
     - `Push { #[arg(long)] component: Option<String>, #[arg(long)] adapter: Option<String> }`
     - `Pull { #[arg(long)] adapter: Option<String> }`
   - `pub fn default_adapters_path() -> std::path::PathBuf`: returns `$HOME/.config/rocket-factory/adapters.toml` if `HOME` env var is set, else `.rocket/adapters.toml`.
   - `pub struct CliOutput { pub stdout: String, pub exit_code: i32 }` (`Debug, Clone, PartialEq, Eq`).
   - `pub fn execute_command(root: &std::path::Path, adapters_path: &std::path::Path, command: Command) -> RfResult<CliOutput>`:
     - `Command::Init { name, description }`: calls `storage::init_workspace(root, &name, &description)?` and returns `Ok(CliOutput { stdout: format!("Initialized Rocket Factory workspace '{name}' in {}\n", root.display()), exit_code: 0 })`.
     - `Command::Audit { strict }`: loads project, runs `audit::audit_project(&project)`. Formats each finding as `"[ERROR] <msg>\n"` or `"[WARN] <msg>\n"` (or `"No audit findings.\n"` if empty). Sets `exit_code = 1` when `strict` is true and at least one finding has `FindingSeverity::Error`, otherwise `0`; returns `Ok(CliOutput { stdout, exit_code })`.
     - `Command::Export { format, component }`: loads project; `ExportKind::Manifest` requires `component` (else `Err(RfError::NotFound("export --format manifest requires --component <id>".into()))`) and calls `export::export_component_manifest_toml(&project, &id)?`; `ExportKind::Roadmap` calls `export::export_roadmap_markdown(&project)`; `ExportKind::Json` calls `export::export_project_json(&project)?`; returns `Ok(CliOutput { stdout, exit_code: 0 })`.
     - `Command::Push { component, adapter }`: loads project and adapters file; selects adapters (either `[adapter_name]` if `--adapter` passed, else `&project.config.active_adapters`); resolves active adapters; iterates target components (single `--component` or all components); runs `run_push_component` when `push_component_cmd.is_some()` and for each unpushed feature runs `run_push_feature` when `push_feature_cmd.is_some()`, marking pushed features and saving modified components via `storage::save_component`; returns summary in `CliOutput { stdout, exit_code: 0 }`.
     - `Command::Pull { adapter }`: loads project and adapters file; resolves target adapters; for each adapter with `pull_status_cmd.is_some()`, runs `run_pull_status`, calls `reconcile_status(&mut project, &resp)`, saves updated components via `storage::save_component`, and returns summary in `CliOutput { stdout, exit_code: 0 }`.
4. Tests in `src/cli.rs`:
   - `cli_init_and_export_roadmap`: use `tempfile::tempdir()`; run `execute_command(dir.path(), &adapters, Command::Init { name: "apollo".into(), description: "Plan".into() })`; save a scaffolded `UiView` component `"hud"`; run `Command::Export { format: ExportKind::Roadmap, component: None }`; assert `out.exit_code == 0` and `out.stdout.contains("# apollo — Blueprint Roadmap")` and `out.stdout.contains("hud_f1")`.
   - `cli_audit_strict_exits_nonzero_on_gap`: init workspace, save an empty component `"view_box"` (0 features, 0 tasks); run `Command::Audit { strict: true }`; assert `out.exit_code == 1` and `out.stdout.contains("view_box")`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn execute_command\b' src/cli.rs && grep -qE 'pub struct Cli\b' src/cli.rs && ! grep -rqi 'nebulous' src/ Cargo.toml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 2D: `rf` Binary Entrypoint

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 2D: Register the `rf` binary in Cargo.toml and implement src/main.rs dispatching CLI subcommands and default launch behavior.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - src/main.rs (NEW)
READ_ONLY_REFS:
  - Cargo.toml:1-22 (package and lib sections)
  - src/cli.rs:1-80 (Cli, Command, CliOutput, default_adapters_path, execute_command)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/ or Cargo.toml.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub fn execute_command\b' src/cli.rs && grep -qE 'pub struct Cli\b' src/cli.rs

[MUTATION_SPEC]
1. Cargo.toml:9 — anchor `path = "src/lib.rs"` → add `[[bin]]` section beneath `[lib]`:
   - `[[bin]]`
   - `name = "rf"`
   - `path = "src/main.rs"`
2. src/main.rs (NEW) — implement entrypoint:
   - Parse `let cli = rocket_factory::cli::Cli::parse();` (importing `clap::Parser`).
   - Compute `let adapters_path = cli.adapters_file.unwrap_or_else(rocket_factory::cli::default_adapters_path);`.
   - Match `cli.command`:
     - `Some(command)` → call `rocket_factory::cli::execute_command(&cli.path, &adapters_path, command)`:
       - `Ok(output)` → `print!("{}", output.stdout);` and if `output.exit_code != 0`, return `std::process::ExitCode::from(output.exit_code as u8)`.
       - `Err(err)` → `eprintln!("error: {err}");` and return `std::process::ExitCode::FAILURE`.
     - `None` → `println!("Rocket Factory TUI — launching in Phase 3 (use `rf --help` for CLI commands)");` and return `std::process::ExitCode::SUCCESS`.
   - Return `std::process::ExitCode` from `fn main() -> std::process::ExitCode`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo run --quiet --bin rf -- --help | grep -qE 'Rocket Factory' && ! grep -rqi 'nebulous' src/ Cargo.toml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 3 Step Blocks

### STEP 3A: Ratatui Dependencies and TUI Application State Machine

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 3A: Add ratatui and crossterm to Cargo.toml and implement the TUI App state machine and keyboard dispatcher in src/tui/app.rs and src/tui/mod.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - Cargo.lock
  - src/lib.rs
  - src/tui/mod.rs (NEW)
  - src/tui/app.rs (NEW)
READ_ONLY_REFS:
  - Cargo.toml:1-25 (dependencies)
  - src/lib.rs:1-12 (module declarations)
  - src/model.rs:1-140 (Project, Component, CardStatus)
  - src/audit.rs:1-85 (AuditFinding, compute_card_status, audit_project)
  - src/theme.rs:1-45 (Theme)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No rendering widgets or terminal raw-mode I/O in src/tui/app.rs (belongs to STEP 3C and STEP 3D).
  - No references to the string "nebulous" (case-insensitive) anywhere in src/ or Cargo.toml.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub fn audit_project\b' src/audit.rs && grep -qE 'pub struct Theme\b' src/theme.rs

[MUTATION_SPEC]
1. Cargo.toml:21 — anchor `clap = { version = "4", features = ["derive"] }` → add directly beneath it:
   - `ratatui = "0.29"`
   - `crossterm = "0.28"`
2. src/lib.rs:8 — anchor `pub mod theme;` → add `pub mod tui;` directly beneath it.
3. src/tui/mod.rs (NEW) — declare `pub mod app;` and re-export `pub use app::{App, FocusColumn, InputMode, ListFilter};`.
4. src/tui/app.rs (NEW) — define TUI state types and pure keyboard handler:
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum FocusColumn { List, Canvas, Detail }`
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum InputMode { Navigate, MoveCard, Connect, Modal }`
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum ListFilter { All, GapsOnly }`
   - `#[derive(Debug, Clone)] pub struct App`:
     - `pub root: std::path::PathBuf`
     - `pub project: crate::model::Project`
     - `pub theme: crate::theme::Theme`
     - `pub focus: FocusColumn`
     - `pub mode: InputMode`
     - `pub filter: ListFilter`
     - `pub selected_index: usize`
     - `pub detail_scroll: u16`
     - `pub status_message: String`
     - `pub should_quit: bool`
     - `pub audit_findings: Vec<crate::audit::AuditFinding>`
   - `impl App`:
     - `pub fn new(root: std::path::PathBuf, project: Project, theme: Theme) -> Self`: initializes `focus: FocusColumn::List`, `mode: InputMode::Navigate`, `filter: ListFilter::All`, `selected_index: 0`, `detail_scroll: 0`, `status_message: "Ready".to_string()`, `should_quit: false`, and computes `audit_findings = crate::audit::audit_project(&project)`.
     - `pub fn refresh_audit(&mut self)`: recomputes `self.audit_findings = crate::audit::audit_project(&self.project)`.
     - `pub fn gap_count(&self) -> usize`: returns count of `self.project.components` whose `crate::audit::compute_card_status(c) == crate::model::CardStatus::Gap`.
     - `pub fn visible_component_indices(&self) -> Vec<usize>`: if `self.filter == ListFilter::All`, returns `(0..self.project.components.len()).collect()`; if `ListFilter::GapsOnly`, returns indices where `compute_card_status(&self.project.components[i]) == CardStatus::Gap`.
     - `pub fn selected_component(&self) -> Option<&crate::model::Component>`: uses `visible_component_indices()` and returns the component at `indices.get(self.selected_index)`.
     - `pub fn clamp_selection(&mut self)`: clamps `self.selected_index` to `0` if `visible_component_indices()` is empty, else `self.selected_index.min(len - 1)`.
     - `pub fn select_next(&mut self)`: advances `selected_index` wrapping modulo `visible.len()` (no-op if empty) and resets `detail_scroll = 0`.
     - `pub fn select_prev(&mut self)`: decrements `selected_index` wrapping modulo `visible.len()` (no-op if empty) and resets `detail_scroll = 0`.
     - `pub fn cycle_focus_next(&mut self)`: `List -> Canvas -> Detail -> List`.
     - `pub fn cycle_focus_prev(&mut self)`: `List -> Detail -> Canvas -> List`.
     - `pub fn toggle_gaps_filter(&mut self)`: toggles `All <-> GapsOnly`, calls `clamp_selection()`, resets `detail_scroll = 0`, and updates `status_message` to `"Filter: Gaps Only"` or `"Filter: All Components"`.
     - `pub fn handle_key(&mut self, key: crossterm::event::KeyEvent)`:
       - `Ctrl+c` or `KeyCode::Char('q')` (when `mode != InputMode::Modal`) → sets `self.should_quit = true`.
       - `KeyCode::Esc` → sets `self.mode = InputMode::Navigate` and `self.status_message = "Mode: Navigate".to_string()`.
       - `KeyCode::Tab` → `self.cycle_focus_next()`.
       - `KeyCode::BackTab` → `self.cycle_focus_prev()`.
       - `KeyCode::Char('f')` → `self.toggle_gaps_filter()`.
       - `KeyCode::Char('m')` → sets `self.mode = InputMode::MoveCard` and `self.status_message = "Mode: Move Card".to_string()`.
       - `KeyCode::Char('c')` → sets `self.mode = InputMode::Connect` and `self.status_message = "Mode: Connect".to_string()`.
       - `KeyCode::Down | KeyCode::Char('j')` → if `self.focus == FocusColumn::Detail`, increments `self.detail_scroll = self.detail_scroll.saturating_add(1)`; else calls `self.select_next()`.
       - `KeyCode::Up | KeyCode::Char('k')` → if `self.focus == FocusColumn::Detail`, decrements `self.detail_scroll = self.detail_scroll.saturating_sub(1)`; else calls `self.select_prev()`.
5. Tests in `src/tui/app.rs`:
   - `app_cycles_focus_and_quits_on_q`: create `App` with 2 components; send `Tab` (assert `Canvas`), `Tab` (assert `Detail`), `BackTab` (assert `Canvas`), `Char('q')` (assert `app.should_quit`).
   - `app_gaps_filter_narrows_visible_components`: create `App` with `"tracked"` (1 `Complete` external task) and `"view_box"` (0 features, 0 tasks); assert `app.gap_count() == 1` and `app.visible_component_indices() == vec![0, 1]`; send `Char('f')`; assert `app.visible_component_indices() == vec![1]` and `app.selected_component().unwrap().id == "view_box"`.
   - `app_detail_focus_scrolls_instead_of_changing_selection`: set `app.focus = FocusColumn::Detail`, send `Char('j')` twice then `Char('k')` once; assert `app.detail_scroll == 1` and `app.selected_index == 0`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub struct App\b' src/tui/app.rs && grep -qE 'pub fn handle_key\b' src/tui/app.rs && ! grep -rqi 'nebulous' src/ Cargo.toml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 3B: Ratatui Theme Style Adapter

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 3B: Implement CRT amber Ratatui color and Markdown styling helpers in src/tui/style.rs and expose them from src/tui/mod.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/style.rs (NEW)
  - src/tui/mod.rs
READ_ONLY_REFS:
  - src/theme.rs:1-70 (RgbColor, ThemePalette, Theme, default_theme)
  - src/model.rs:40-50 (CardStatus)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub struct App\b' src/tui/app.rs && grep -qE 'ratatui =' Cargo.toml

[MUTATION_SPEC]
1. src/tui/mod.rs:1 — anchor `pub mod app;` → add `pub mod style;` directly beneath `pub mod app;`.
2. src/tui/style.rs (NEW) — implement pure Ratatui style mapping functions:
   - `pub fn to_color(c: crate::theme::RgbColor) -> ratatui::style::Color`: returns `Color::Rgb(c.r, c.g, c.b)`.
   - `pub fn base_style(theme: &Theme) -> Style`: `Style::default().fg(to_color(theme.palette.foreground)).bg(to_color(theme.palette.background))`.
   - `pub fn muted_style(theme: &Theme) -> Style`: `Style::default().fg(to_color(theme.palette.muted)).bg(to_color(theme.palette.background))`.
   - `pub fn header_style(theme: &Theme) -> Style`: `Style::default().fg(to_color(theme.palette.background)).bg(to_color(theme.palette.foreground)).add_modifier(Modifier::BOLD)`.
   - `pub fn panel_border_style(theme: &Theme, focused: bool) -> Style`: returns `Style::default().fg(to_color(if focused { theme.palette.border_focused } else { theme.palette.border_default }))`.
   - `pub fn selected_row_style(theme: &Theme) -> Style`: `Style::default().fg(to_color(theme.palette.background)).bg(to_color(theme.palette.accent)).add_modifier(Modifier::BOLD)`.
   - `pub fn card_border_color(theme: &Theme, status: CardStatus) -> Color`: maps `CardStatus::Gap => status_gap`, `CardStatus::Planned => status_planned`, `CardStatus::InProgress => status_in_progress`, `CardStatus::Blocked => status_blocked`, `CardStatus::Complete => status_complete` through `to_color`.
   - `pub fn status_glyph(status: CardStatus) -> &'static str`: maps `Gap => "[!]"`, `Planned => "[ ]"`, `InProgress => "[~]"`, `Blocked => "[X]"`, `Complete => "[✓]"`.
   - `pub fn markdown_line_style(theme: &Theme, line: &str) -> Style`:
     - Trimmed line starting with `"#"` → `Style::default().fg(to_color(theme.palette.md_heading)).add_modifier(Modifier::BOLD)`.
     - Trimmed line starting with `` "```" `` or `"    "` (4 spaces) → `Style::default().fg(to_color(theme.palette.md_code))`.
     - Trimmed line containing `"ERROR"` or `"BLOCKED"` → `Style::default().fg(to_color(theme.palette.alert_error)).add_modifier(Modifier::BOLD)`.
     - Trimmed line containing `"WARN"` or `"TODO"` → `Style::default().fg(to_color(theme.palette.alert_warn))`.
     - Otherwise → `Style::default().fg(to_color(theme.palette.foreground))`.
3. Tests in `src/tui/style.rs`:
   - `card_border_color_maps_complete_to_green_and_gap_to_gap_color`: load `default_theme().unwrap()`; assert `card_border_color(&theme, CardStatus::Complete) == to_color(theme.palette.status_complete)` and `card_border_color(&theme, CardStatus::Gap) == to_color(theme.palette.status_gap)`.
   - `markdown_line_style_differentiates_headings_code_and_alerts`: load `default_theme().unwrap()`; assert `markdown_line_style(&theme, "# Overview").fg == Some(to_color(theme.palette.md_heading))`, `markdown_line_style(&theme, "```rust").fg == Some(to_color(theme.palette.md_code))`, and `markdown_line_style(&theme, "BLOCKED: missing view").fg == Some(to_color(theme.palette.alert_error))`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn card_border_color\b' src/tui/style.rs && grep -qE 'pub fn markdown_line_style\b' src/tui/style.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 3C: Top-Down 3-Column TUI Layout, Header, List, and Detail Breakdown

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 3C: Implement the top-down 3-column Ratatui layout (header bar, Left Column component list, Middle Column canvas frame, Right Column detail breakdown, footer) in src/tui/ui.rs with TestBackend render tests.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/ui.rs (NEW)
  - src/tui/mod.rs
READ_ONLY_REFS:
  - src/tui/app.rs:1-140 (App, FocusColumn, InputMode, ListFilter)
  - src/tui/style.rs:1-85 (base_style, header_style, panel_border_style, selected_row_style, card_border_color, status_glyph, markdown_line_style)
  - src/audit.rs:30-75 (compute_card_status, task_progress)
  - src/model.rs:50-135 (Component, Connection, FeatureItem, ExternalTaskRef)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No snap-grid card or vector-line rendering yet (Middle Column renders a clean bordered placeholder frame stating grid dimensions and component count; full canvas arrives in Phase 4).
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub fn card_border_color\b' src/tui/style.rs && grep -qE 'pub fn markdown_line_style\b' src/tui/style.rs

[MUTATION_SPEC]
1. src/tui/mod.rs:2 — anchor `pub mod style;` → add `pub mod ui;` directly beneath `pub mod style;`.
2. src/tui/ui.rs (NEW) — implement top-down container tree and panel renderers:
   - `pub fn render(frame: &mut ratatui::Frame, app: &App)`:
     - Fills full `frame.area()` with `Block::default().style(style::base_style(&app.theme))`.
     - Root vertical split (`Layout::vertical([Constraint::Length(3), Constraint::Min(0), Constraint::Length(1)])`):
       - `[0]` → `render_header(frame, chunks[0], app)`
       - `[1]` → Body horizontal 3-column split (`Layout::horizontal([Constraint::Percentage(24), Constraint::Percentage(48), Constraint::Percentage(28)])`):
         - `[0]` → `render_component_list(frame, cols[0], app)`
         - `[1]` → `render_canvas_placeholder(frame, cols[1], app)`
         - `[2]` → `render_detail_panel(frame, cols[2], app)`
       - `[2]` → `render_footer(frame, chunks[2], app)`
   - `fn render_header(frame: &mut Frame, area: Rect, app: &App)`: bordered block showing `" ROCKET FACTORY :: {project.config.name} | MODE: {mode:?} | GAPS: {app.gap_count()} | {app.status_message}"` with alert styling on the gap badge when `app.gap_count() > 0`.
   - `fn render_component_list(frame: &mut Frame, area: Rect, app: &App)`: bordered block titled `" Components "` (or `" Components [GAPS] "` when `app.filter == ListFilter::GapsOnly`), border styled with `panel_border_style(&app.theme, app.focus == FocusColumn::List)`. Renders each visible component as a `ListItem` showing `"{glyph} {comp.name} ({progress.complete}/{progress.total})"` colored by `card_border_color` (and highlighted with `selected_row_style` for `app.selected_index`). When empty, renders `" (no components) "`.
   - `fn render_canvas_placeholder(frame: &mut Frame, area: Rect, app: &App)`: bordered block titled `" Snap Grid ({cols}x{rows}) "`, border styled with `panel_border_style(&app.theme, app.focus == FocusColumn::Canvas)`. Displays centered summary lines: `"{count} staged component(s), {edges} connection(s)"` and `"Snap Grid Canvas — interactive cards & connectors in Phase 4"`.
   - `fn render_detail_panel(frame: &mut Frame, area: Rect, app: &App)`: bordered block titled `" Component Details "`, border styled with `panel_border_style(&app.theme, app.focus == FocusColumn::Detail)`. If `app.selected_component()` is `Some(comp)`, builds styled `Vec<Line>` containing:
     - `Name: {comp.name} ({comp.id})`
     - `Kind: {:?} | Status: {:?} | Grid: ({}, {})`
     - `Path: {relative_path or "-"}`
     - `Tags: {joined tags or "-"}`
     - `Description: {comp.description}`
     - Section `Connections:` listing outgoing (`-> to [kind]`) and incoming (`<- from [kind]`) edges from `app.project.config.connections`.
     - Section `Features:` listing `[pushed]` / `[local]` + `feature.title`.
     - Section `External Tasks:` listing `[status]` + `task.external_id` + `task.title`.
     - Section `Specification:` rendering each line of `comp.markdown_body` with `style::markdown_line_style(&app.theme, line)`.
     - Renders as `Paragraph::new(lines).wrap(Wrap { trim: false }).scroll((app.detail_scroll, 0))`.
     - If `None`, renders `"Select a component to inspect details."`.
   - `fn render_footer(frame: &mut Frame, area: Rect, app: &App)`: renders `" [Tab] Focus  [j/k ↑/↓] Navigate/Scroll  [f] Gaps Filter  [m] Move  [c] Connect  [q] Quit"` using `muted_style`.
3. Tests in `src/tui/ui.rs`:
   - `render_three_column_layout_displays_header_list_and_details`: build `App` with `"view_box"` (gap) and `"core_bus"` (1 `Complete` external task) using `default_theme().unwrap()`; draw onto `Terminal::new(TestBackend::new(120, 35))`; collect rendered buffer text; assert text contains `"ROCKET FACTORY"`, `"GAPS: 1"`, `"Components"`, `"Snap Grid"`, `"Component Details"`, and `"view_box"`.
   - `render_gaps_filter_hides_tracked_component`: call `app.toggle_gaps_filter()`; draw onto `TestBackend::new(120, 35)`; assert rendered text contains `"Components [GAPS]"` and `"view_box"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn render\b' src/tui/ui.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 3D: Terminal Lifecycle Manager and `rf` TUI Launch Wiring

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 3D: Implement terminal lifecycle management (raw mode, alternate screen, panic hook, $EDITOR suspend/resume, event loop) in src/tui/terminal.rs and wire default `rf` launch in src/main.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/terminal.rs (NEW)
  - src/tui/mod.rs
  - src/main.rs
READ_ONLY_REFS:
  - src/tui/app.rs:1-140 (App, handle_key)
  - src/tui/ui.rs:1-30 (render)
  - src/storage.rs:199-265 (load_project)
  - src/theme.rs:65-95 (resolve_theme)
  - src/main.rs:1-35 (main)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not alter any CLI subcommand handling (`Some(command)` arm) in src/main.rs.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub fn render\b' src/tui/ui.rs && grep -qE 'fn main\b' src/main.rs

[MUTATION_SPEC]
1. src/tui/mod.rs:3 — anchor `pub mod ui;` → add `pub mod terminal;` and `pub use terminal::{default_theme_dirs, run_tui, suspend_for_editor};`.
2. src/tui/terminal.rs (NEW) — implement terminal lifecycle and main TUI event loop:
   - `pub type TuiTerminal = ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::Stdout>>;`
   - `pub fn default_theme_dirs(root: &std::path::Path) -> Vec<std::path::PathBuf>`: returns `[root.join(".rocket/themes")]`, plus `$HOME/.config/rocket-factory/themes` if `HOME` env var is non-empty.
   - `pub fn install_panic_hook()`: wraps `std::panic::take_hook()` so that on panic it calls `let _ = crossterm::terminal::disable_raw_mode();` and `let _ = crossterm::execute!(std::io::stdout(), crossterm::terminal::LeaveAlternateScreen);` before delegating to the original hook.
   - `pub fn enter_terminal() -> RfResult<TuiTerminal>`: enables raw mode, executes `EnterAlternateScreen` on stdout, constructs `Terminal::new(CrosstermBackend::new(std::io::stdout()))`, and maps any I/O error to `RfError::Io { path: PathBuf::from("<terminal>"), source }`.
   - `pub fn restore_terminal(terminal: &mut TuiTerminal) -> RfResult<()>`: disables raw mode, executes `LeaveAlternateScreen`, calls `terminal.show_cursor()`, mapping I/O errors to `RfError::Io`.
   - `pub fn suspend_for_editor(terminal: &mut TuiTerminal, file_path: &std::path::Path) -> RfResult<()>`: calls `restore_terminal(terminal)?`, reads `std::env::var("EDITOR")` (defaulting to `"vi"` if unset/empty), spawns and waits on `Command::new(&editor).arg(file_path)`, re-enters raw mode + `EnterAlternateScreen` + `terminal.clear()`, and returns an error if the editor exited non-zero (`RfError::Io` with `ErrorKind::Other`).
   - `pub fn run_tui(root: &std::path::Path, theme_dirs: &[std::path::PathBuf]) -> RfResult<()>`: loads project via `crate::storage::load_project(root)?`, resolves theme via `crate::theme::resolve_theme(&project.config.theme, theme_dirs)?`, constructs `App::new(root.to_path_buf(), project, theme)`, calls `install_panic_hook()`, enters terminal, runs loop (`terminal.draw(|f| ui::render(f, &app))`, polls `crossterm::event::poll(Duration::from_millis(100))`, reads `Event::Key(key)` with `key.kind == KeyEventKind::Press` and calls `app.handle_key(key)` until `app.should_quit`), always restores terminal before returning.
3. src/main.rs:28 — anchor `None => {` → replace the `None => { ... }` arm so it calls `let theme_dirs = rocket_factory::tui::default_theme_dirs(&cli.path);` and `rocket_factory::tui::run_tui(&cli.path, &theme_dirs)`, returning `ExitCode::SUCCESS` on `Ok(())` and printing `eprintln!("error: {err}");` + `ExitCode::FAILURE` on `Err(err)`.
4. Tests in `src/tui/terminal.rs`:
   - `default_theme_dirs_includes_project_local_dir`: call `default_theme_dirs(Path::new("/tmp/rf_demo"))`; assert `dirs[0] == PathBuf::from("/tmp/rf_demo/.rocket/themes")`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo run --quiet --bin rf -- --help | grep -qE 'Rocket Factory' && grep -qE 'pub fn run_tui\b' src/tui/terminal.rs && grep -qE 'pub fn suspend_for_editor\b' src/tui/terminal.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 4 Step Blocks

### STEP 4A: Snap Grid Geometry and Viewport Projection

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 4A: Implement cell-based snap grid constants, CanvasViewport, card rectangle projection, viewport panning, and card anchor geometry in src/tui/canvas.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/canvas.rs (NEW)
  - src/tui/mod.rs
READ_ONLY_REFS:
  - src/model.rs:1-10 (GridPos)
  - src/tui/mod.rs:1-8 (module exports)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No edge routing or widget rendering in src/tui/canvas.rs yet (belongs to STEP 4B).
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub mod ui;' src/tui/mod.rs && grep -qE 'pub struct GridPos\b' src/model.rs

[MUTATION_SPEC]
1. src/tui/mod.rs:1 — anchor `pub mod app;` → add `pub mod canvas;` directly beneath `pub mod app;`.
2. src/tui/canvas.rs (NEW) — define snap-grid layout constants, viewport, and projection helpers:
   - `pub const CARD_WIDTH: u16 = 22;`
   - `pub const CARD_HEIGHT: u16 = 5;`
   - `pub const GUTTER_X: u16 = 4;`
   - `pub const GUTTER_Y: u16 = 2;`
   - `pub const CELL_STRIDE_X: u16 = CARD_WIDTH + GUTTER_X;`
   - `pub const CELL_STRIDE_Y: u16 = CARD_HEIGHT + GUTTER_Y;`
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct CanvasViewport { pub scroll_col: u16, pub scroll_row: u16 }`
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct CardAnchors { pub top: (u16, u16), pub bottom: (u16, u16), pub left: (u16, u16), pub right: (u16, u16) }`
   - `pub fn card_rect(inner: ratatui::layout::Rect, viewport: CanvasViewport, pos: crate::model::GridPos) -> Option<ratatui::layout::Rect>`:
     - If `pos.col < viewport.scroll_col || pos.row < viewport.scroll_row`, return `None`.
     - Compute `rel_col = pos.col - viewport.scroll_col` and `rel_row = pos.row - viewport.scroll_row`.
     - Compute `x = inner.x.saturating_add(1).saturating_add(rel_col.saturating_mul(CELL_STRIDE_X))` and `y = inner.y.saturating_add(1).saturating_add(rel_row.saturating_mul(CELL_STRIDE_Y))`.
     - If `x.saturating_add(CARD_WIDTH) > inner.x.saturating_add(inner.width)` or `y.saturating_add(CARD_HEIGHT) > inner.y.saturating_add(inner.height)`, return `None`.
     - Return `Some(Rect { x, y, width: CARD_WIDTH, height: CARD_HEIGHT })`.
   - `pub fn visible_grid_capacity(inner: ratatui::layout::Rect) -> (u16, u16)`: computes `cols = inner.width.saturating_sub(1).saturating_add(GUTTER_X) / CELL_STRIDE_X` (at least 1) and `rows = inner.height.saturating_sub(1).saturating_add(GUTTER_Y) / CELL_STRIDE_Y` (at least 1).
   - `pub fn ensure_visible(inner: ratatui::layout::Rect, viewport: &mut CanvasViewport, pos: crate::model::GridPos)`:
     - Computes `(vis_cols, vis_rows) = visible_grid_capacity(inner)`.
     - If `pos.col < viewport.scroll_col`, sets `viewport.scroll_col = pos.col`; else if `pos.col >= viewport.scroll_col.saturating_add(vis_cols)`, sets `viewport.scroll_col = pos.col.saturating_sub(vis_cols.saturating_sub(1))`.
     - Same for `pos.row` / `viewport.scroll_row` / `vis_rows`.
   - `pub fn card_anchor_points(rect: ratatui::layout::Rect) -> CardAnchors`:
     - `mid_x = rect.x + rect.width / 2`, `mid_y = rect.y + rect.height / 2`
     - `top = (mid_x, rect.y)`, `bottom = (mid_x, rect.y + rect.height.saturating_sub(1))`, `left = (rect.x, mid_y)`, `right = (rect.x + rect.width.saturating_sub(1), mid_y)`.
3. Tests in `src/tui/canvas.rs`:
   - `card_rect_projects_grid_positions_and_culls_offscreen`: use `inner = Rect::new(0, 0, 60, 20)` and default `viewport`; assert `card_rect(inner, viewport, GridPos { col: 0, row: 0 }) == Some(Rect::new(1, 1, 22, 5))`, `card_rect(inner, viewport, GridPos { col: 1, row: 1 }) == Some(Rect::new(27, 8, 22, 5))`, and `card_rect(inner, viewport, GridPos { col: 5, row: 0 }).is_none()`.
   - `ensure_visible_pans_viewport_to_target`: use `inner = Rect::new(0, 0, 60, 20)` and default `viewport`; call `ensure_visible(inner, &mut viewport, GridPos { col: 4, row: 3 })`; assert `card_rect(inner, viewport, GridPos { col: 4, row: 3 }).is_some()`.
   - `card_anchor_points_centers_edges`: use `Rect::new(10, 4, 22, 5)`; assert `anchors.top == (21, 4)`, `anchors.bottom == (21, 8)`, `anchors.left == (10, 6)`, `anchors.right == (31, 6)`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub struct CanvasViewport\b' src/tui/canvas.rs && grep -qE 'pub fn card_rect\b' src/tui/canvas.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 4B: Orthogonal Unicode Connector Router and Snap Grid Card Renderer

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 4B: Implement orthogonal Unicode box-drawing connector routing and component card rendering in src/tui/canvas.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/canvas.rs
READ_ONLY_REFS:
  - src/tui/app.rs:1-120 (App, FocusColumn, selected_component, visible_component_indices)
  - src/tui/style.rs:1-85 (base_style, muted_style, panel_border_style, card_border_color, status_glyph)
  - src/audit.rs:30-75 (compute_card_status, task_progress)
  - src/model.rs:50-135 (Component, Connection, EdgeKind)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub struct CanvasViewport\b' src/tui/canvas.rs && grep -qE 'pub fn card_anchor_points\b' src/tui/canvas.rs

[MUTATION_SPEC]
1. src/tui/canvas.rs — add orthogonal edge router and canvas renderer:
   - `#[derive(Debug, Clone, PartialEq, Eq)] pub struct RoutedEdge { pub segments: Vec<(u16, u16, char)>, pub label_pos: Option<(u16, u16)>, pub label: Option<String> }`
   - `pub fn route_orthogonal_edge(from_rect: Rect, to_rect: Rect, label: Option<&str>, bounds: Rect) -> RoutedEdge`:
     - Computes `from_a = card_anchor_points(from_rect)` and `to_a = card_anchor_points(to_rect)`.
     - Chooses horizontal-first routing when `to_rect.x >= from_rect.x + from_rect.width` (start at `(from_a.right.0 + 1, from_a.right.1)`, end at `(to_a.left.0.saturating_sub(1), to_a.left.1)` with arrow `'▶'`) or `from_rect.x >= to_rect.x + to_rect.width` (start at `(from_a.left.0.saturating_sub(1), from_a.left.1)`, end at `(to_a.right.0 + 1, to_a.right.1)` with arrow `'◀'`).
     - Otherwise chooses vertical routing: downward if `to_rect.y >= from_rect.y + from_rect.height` (start `(from_a.bottom.0, from_a.bottom.1 + 1)`, end `(to_a.top.0, to_a.top.1.saturating_sub(1))`, arrow `'▼'`), else upward (start `(from_a.top.0, from_a.top.1.saturating_sub(1))`, end `(to_a.bottom.0, to_a.bottom.1 + 1)`, arrow `'▲'`).
     - Emits orthogonal segments using `'─'`, `'│'`, and corner characters (`'┌'`, `'┐'`, `'└'`, `'┘'`) via a midpoint gutter bend when both `x` and `y` differ, placing the directional arrow at the final endpoint cell. Filters all `(x, y, ch)` to lie inside `bounds`.
     - If `label` is `Some(text)` and `!text.is_empty()` and `!segments.is_empty()`, sets `label_pos` to the midpoint segment coordinate `(mid.0, mid.1)` and `label = Some(text.to_string())`.
   - `fn truncate_text(s: &str, max_chars: usize) -> String`: truncates cleanly at character boundary with `'…'` when `s.chars().count() > max_chars` (and `max_chars >= 1`).
   - `pub fn render_canvas(frame: &mut ratatui::Frame, area: Rect, app: &crate::tui::app::App, viewport: CanvasViewport)`:
     - Renders outer bordered block titled `format!(" Snap Grid ({}x{}) ", app.project.config.grid.cols, app.project.config.grid.rows)` with `panel_border_style(&app.theme, app.focus == FocusColumn::Canvas)` and computes `inner = block.inner(area)`.
     - Collects `(comp_idx, Rect)` for all visible components (`app.visible_component_indices()`) via `card_rect(inner, viewport, comp.position)` into a map keyed by `comp.id.as_str()`.
     - Determines `selected_id = app.selected_component().map(|c| c.id.as_str())`.
     - Draws routed edges for each `conn` in `&app.project.config.connections` whose `from` and `to` rects are both visible: writes each `(x, y, ch)` directly into `frame.buffer_mut()[(x, y)]` using accent color if `selected_id == Some(conn.from.as_str()) || selected_id == Some(conn.to.as_str())`, else `muted_style`; writes optional `conn.label` (or short edge kind tag) clipped inside `inner`.
     - Draws each visible component card on top of the connectors:
       - `status = compute_card_status(comp)`, `progress = task_progress(comp)`, `glyph = style::status_glyph(status)`, `is_selected = selected_id == Some(comp.id.as_str())`.
       - Uses `BorderType::Double` when `is_selected`, `BorderType::Plain` otherwise; border color from `style::card_border_color(&app.theme, status)` (adding `Modifier::BOLD` when selected).
       - Renders 3 lines inside the card (`Paragraph` with `Block::bordered()`):
         1. `truncate_text(&format!("{glyph} {}", comp.name), inner_w)`
         2. `truncate_text(&format!("Tasks {}/{} [{:?}]", progress.complete, progress.total, comp.kind), inner_w)`
         3. `truncate_text(&comp.description, inner_w)`
2. Tests in `src/tui/canvas.rs`:
   - `route_horizontal_edge_emits_line_and_right_arrow`: route from `Rect::new(1, 1, 22, 5)` to `Rect::new(27, 1, 22, 5)` inside `Rect::new(0, 0, 80, 25)`; assert `edge.segments.iter().any(|&(_, _, ch)| ch == '─')` and `edge.segments.last().map(|&(_, _, ch)| ch) == Some('▶')`.
   - `route_l_bend_edge_emits_corners_and_arrow`: route from `Rect::new(1, 1, 22, 5)` to `Rect::new(27, 8, 22, 5)` inside `Rect::new(0, 0, 80, 25)` with `Some("events")`; assert `edge.segments.iter().any(|&(_, _, ch)| ch == '│')`, `edge.segments.last().map(|&(_, _, ch)| ch) == Some('▶')`, and `edge.label.as_deref() == Some("events")`.
   - `route_vertical_edge_emits_down_arrow`: route from `Rect::new(1, 1, 22, 5)` to `Rect::new(1, 8, 22, 5)` inside `Rect::new(0, 0, 80, 25)`; assert `edge.segments.last().map(|&(_, _, ch)| ch) == Some('▼')`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn route_orthogonal_edge\b' src/tui/canvas.rs && grep -qE 'pub fn render_canvas\b' src/tui/canvas.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 4C: Wire Snap Grid Canvas into 3-Column TUI Layout

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 4C: Add CanvasViewport and connect_source_id to App and wire render_canvas into the Middle Column of src/tui/ui.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app.rs
  - src/tui/ui.rs
READ_ONLY_REFS:
  - src/tui/canvas.rs:1-40 (CanvasViewport, render_canvas)
  - src/tui/app.rs:25-65 (App struct and App::new)
  - src/tui/ui.rs:1-40 (render, render_canvas_placeholder)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No keyboard MoveCard/Connect logic changes in src/tui/app.rs yet (belongs to STEP 4D).
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub fn render_canvas\b' src/tui/canvas.rs && grep -qE 'pub fn render\b' src/tui/ui.rs

[MUTATION_SPEC]
1. src/tui/app.rs:5 — add `use crate::tui::canvas::CanvasViewport;` and at anchor `pub audit_findings: Vec<AuditFinding>,` → add directly beneath it:
   - `pub viewport: CanvasViewport,`
   - `pub connect_source_id: Option<String>,`
   Initialize both in `App::new` (`viewport: CanvasViewport::default()`, `connect_source_id: None`).
2. src/tui/ui.rs:32 — anchor `render_canvas_placeholder(frame, cols[1], app);` → replace with `crate::tui::canvas::render_canvas(frame, cols[1], app, app.viewport);` and remove the now-unused `fn render_canvas_placeholder` function (and unused `Alignment` import if no longer used).
3. Tests in `src/tui/ui.rs`:
   - Add `render_canvas_draws_component_cards_and_connectors`: build `make_test_app()` with a `Connection { from: "view_box".into(), to: "core_bus".into(), kind: EdgeKind::DataFlow, label: Some("events".into()) }`; draw onto `TestBackend::new(140, 35)`; assert rendered text contains `"view_box"`, `"core_bus"`, `"Tasks 1/1"`, and `'▶'`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub viewport: CanvasViewport' src/tui/app.rs && grep -qE 'render_canvas\(' src/tui/ui.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 4D: Keyboard-Only Canvas Controls (Directional Navigation, Move Card, Connect Mode)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 4D: Implement keyboard-only directional selection, MoveCard snap-grid placement with collision detection, and Connect mode edge toggling in src/tui/app.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app.rs
READ_ONLY_REFS:
  - src/model.rs:1-85 (GridPos, Connection, EdgeKind, Project)
  - src/storage.rs:138-165 (save_project_config, save_component, ROCKET_DIR)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub viewport: CanvasViewport' src/tui/app.rs && grep -qE 'pub connect_source_id: Option<String>' src/tui/app.rs

[MUTATION_SPEC]
1. src/tui/app.rs — add helper methods on `App`:
   - `pub fn select_in_direction(&mut self, dcol: i32, drow: i32)`: finds the visible component in `self.visible_component_indices()` whose `(col - cur_col, row - cur_row)` has positive dot product with `(dcol, drow)` and minimizes Manhattan distance `|dx| + |dy|` (tie-breaking by index). Updates `self.selected_index` and resets `self.detail_scroll = 0`. If no neighbor exists in that direction, leaves selection unchanged.
   - `pub fn move_selected_card(&mut self, dcol: i32, drow: i32)`: computes target `(new_col, new_row)` clamped to `0..self.project.config.grid.cols.saturating_sub(1)` and `0..self.project.config.grid.rows.saturating_sub(1)`. Checks if any other component occupies `GridPos { col: new_col, row: new_row }`; if occupied, sets `self.status_message = "Cell occupied".to_string()` and returns. Otherwise updates the selected component's `position`, sets `self.status_message = format!("Moved '{}' to ({new_col}, {new_row})", id)`, and if `self.root.join(crate::storage::ROCKET_DIR).is_dir()` persists via `crate::storage::save_component(&self.root, comp)` (recording error text in `self.status_message` on failure).
   - `pub fn toggle_connection_to_selected(&mut self)`: requires `self.connect_source_id` and `self.selected_component()`. If source == target, sets `self.status_message = "Cannot connect component to itself".to_string()` and returns. Otherwise checks `self.project.config.connections` for an existing connection with `from == src && to == dst`: if present, removes it and sets `status_message = format!("Disconnected {src} -> {dst}")`; if absent, pushes `Connection { from: src, to: dst, kind: EdgeKind::DependsOn, label: None }` and sets `status_message = format!("Connected {src} -> {dst}")`. Persists `project.toml` via `crate::storage::save_project_config(&self.root, &self.project.config)` when `self.root.join(crate::storage::ROCKET_DIR).is_dir()`, calls `self.refresh_audit()`, clears `self.connect_source_id = None`, and sets `self.mode = InputMode::Navigate`.
2. src/tui/app.rs — update `handle_key`:
   - `KeyCode::Esc` → clears `self.connect_source_id = None`, sets `self.mode = InputMode::Navigate`, `self.status_message = "Mode: Navigate".to_string()`.
   - `KeyCode::Char('c')` → captures `self.connect_source_id = self.selected_component().map(|c| c.id.clone())`, sets `self.mode = InputMode::Connect`, and updates `self.status_message` with the source ID (or `"Select a component first"` if none).
   - `KeyCode::Enter` when `self.mode == InputMode::Connect` → calls `self.toggle_connection_to_selected()`.
   - Arrow / `hjkl` keys:
     - When `self.mode == InputMode::MoveCard`: `Left|'h' => move_selected_card(-1, 0)`, `Right|'l' => move_selected_card(1, 0)`, `Up|'k' => move_selected_card(0, -1)`, `Down|'j' => move_selected_card(0, 1)`.
     - When `self.mode != InputMode::MoveCard` and `self.focus == FocusColumn::Canvas`: `Left|'h' => select_in_direction(-1, 0)`, `Right|'l' => select_in_direction(1, 0)`, `Up|'k' => select_in_direction(0, -1)`, `Down|'j' => select_in_direction(0, 1)`.
     - Keep existing `List` and `Detail` `j`/`k`/`Up`/`Down` behavior unchanged.
3. Tests in `src/tui/app.rs`:
   - `move_card_updates_grid_pos_and_blocks_collision`: place `"a"` at `(0, 0)` and `"b"` at `(1, 0)`; press `'m'` then `Right` (assert `"a"` stays at `(0, 0)` and `app.status_message == "Cell occupied"`); press `Down` (assert `"a"` moves to `(0, 1)`).
   - `connect_mode_adds_and_removes_edge`: place `"a"` at `(0, 0)` and `"b"` at `(1, 0)`; press `'c'` (assert `connect_source_id.as_deref() == Some("a")`); move selection to `"b"` and press `Enter` (assert `connections.len() == 1`, `from == "a"`, `to == "b"`, `mode == InputMode::Navigate`); repeat `'c'` from `"a"` to `"b"` + `Enter` (assert `connections.is_empty()`).
   - `canvas_directional_selection_picks_neighbor`: place `"a"` at `(0, 0)` and `"b"` at `(2, 0)`; set `focus = FocusColumn::Canvas`; press `Right`; assert `app.selected_component().unwrap().id == "b"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn move_selected_card\b' src/tui/app.rs && grep -qE 'pub fn toggle_connection_to_selected\b' src/tui/app.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 5 Step Blocks

### STEP 4E: Fix Horizontal Edge Label Overwriting Arrowhead (`BUG-0001`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 4E: Fix edge label rendering in src/tui/canvas.rs so labels never overwrite connector arrowheads or card interiors (BUG-0001).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/canvas.rs
READ_ONLY_REFS:
  - src/tui/canvas.rs (render_canvas, route_orthogonal_edge)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal:
  Resolve BUG-0001 so connection labels rendered by `render_canvas` do not overwrite the connector arrowhead cell or bleed into component card rectangles.

Contract & Behavior:
  - Keep existing `route_orthogonal_edge` and `render_canvas` public signatures intact.
  - Place edge labels cleanly off the arrowhead cell (e.g., on the row above a horizontal segment when inside canvas bounds) and clip/skip any character cell that would fall outside `inner`, onto the arrowhead cell, or inside any visible component card `Rect`.
  - Short or long labels must degrade gracefully via truncation/clipping without panicking or corrupting card borders.

Tests:
  - Add unit test(s) in `src/tui/canvas.rs` rendering `render_canvas` onto a `TestBackend` with a labeled horizontal edge between two cards:
    - Verify the arrowhead (`'▶'`) is always preserved.
    - Verify the label is rendered in available space (using card spacing or label length where the label fits, and/or verifying adjacent-card clipping preserves card borders and the arrowhead).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 4F: Wire Snap Grid Canvas and Keyboard-Only Canvas Controls

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 4F: Wire render_canvas into the middle column of src/tui/ui.rs and implement keyboard-only canvas controls (directional selection, MoveCard with collision detection, Connect mode edge toggling) in src/tui/app.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app.rs
  - src/tui/ui.rs
READ_ONLY_REFS:
  - src/tui/canvas.rs (CanvasViewport, render_canvas)
  - src/model.rs (GridPos, Connection, EdgeKind, Project)
  - src/storage.rs (save_project_config, save_component, ROCKET_DIR)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No modal implementation yet (belongs to STEP 5A–5B).
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal:
  Replace the canvas placeholder with the live Snap Grid Canvas and add keyboard-only spatial navigation, card repositioning, and connection toggling.

Contract & Behavior:
  - `App` fields (public, initialized in `App::new`):
    - `pub viewport: CanvasViewport` (default)
    - `pub connect_source_id: Option<String>` (`None`)
  - UI wiring (`src/tui/ui.rs`):
    - Replace the middle-column placeholder in `render` with `crate::tui::canvas::render_canvas(frame, cols[1], app, app.viewport)` and remove unused placeholder code/imports.
  - Canvas controls (`src/tui/app.rs`):
    - Directional selection (`Left`/`Right`/`Up`/`Down` or `h`/`j`/`k`/`l` when focused on `FocusColumn::Canvas` and not in `MoveCard`): move selection to the nearest visible component in the pressed direction (minimizing Manhattan distance; leave selection unchanged if none exists; reset `detail_scroll = 0`). Keep existing `List` and `Detail` navigation unchanged.
    - MoveCard mode (`m` toggles `InputMode::MoveCard`; arrows/`hjkl` move the selected card by 1 cell): clamp to grid bounds (`0..cols`, `0..rows`), refuse occupied cells with a clear `status_message`, update position, and persist via `save_component` when `<root>/.rocket` exists (surfacing any I/O error in `status_message`).
    - Connect mode (`c` captures selected component ID into `connect_source_id` and enters `InputMode::Connect`; `Enter` toggles a `Connection` from source to currently selected component): reject self-connections, remove an existing matching `(from, to)` edge or add a new `EdgeKind::DependsOn` edge, persist via `save_project_config` when `<root>/.rocket` exists, call `refresh_audit()`, clear `connect_source_id`, and return to `InputMode::Navigate`.
    - `Esc` clears `connect_source_id`, returns to `InputMode::Navigate`, and updates `status_message`.

Tests:
  - In `src/tui/ui.rs`: render a test `App` with two connected components onto `TestBackend` and verify component names, task progress, and connector arrow appear.
  - In `src/tui/app.rs`: test directional canvas selection, MoveCard movement + occupied-cell collision blocking, and Connect mode adding then removing an edge.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 5A: Interactive Modal Forms (New Component, Edit Component, Edit Connection)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 5A: Implement structured TUI modal form state and key handling in src/tui/modal.rs and expose it from src/tui/mod.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/modal.rs (NEW)
  - src/tui/mod.rs
READ_ONLY_REFS:
  - src/archetype.rs (ARCHETYPES, ArchetypeSpec, scaffold_component)
  - src/model.rs (Component, ComponentKind, EdgeKind, FeatureItem, GridPos)
  - src/storage.rs (validate_component_id)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No App or ui.rs edits in this step (belongs to STEP 5B).
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal:
  Create a self-contained, testable modal form state machine supporting component creation from archetypes, structured component editing (including adding a feature), and connection editing.

Contract & Behavior:
  - Expose `pub mod modal;` in `src/tui/mod.rs`.
  - Public types in `src/tui/modal.rs`:
    - `pub const EDGE_KINDS: &[EdgeKind]` covering all `EdgeKind` variants.
    - `pub enum ModalState` with variants `NewComponent(NewComponentForm)`, `EditComponent(EditComponentForm)`, and `EditConnection(EditConnectionForm)` (with public form fields needed by `ui.rs` to render labels, values, active field index, and validation errors).
    - `pub enum ModalAction` with variants:
      - `None`
      - `Cancel`
      - `CreateComponent { id: String, name: String, kind: ComponentKind }`
      - `UpdateComponent { component_id: String, name: String, description: String, relative_path: Option<String>, tags: Vec<String>, add_feature: Option<String> }`
      - `UpdateConnection { from: String, to: String, kind: EdgeKind, label: Option<String> }`
  - `ModalState` constructors & methods:
    - `new_component()`, `edit_component(comp: &Component)`, `edit_connection(from: &str, to: &str, kind: EdgeKind, label: Option<&str>)`, `title(&self) -> &'static str`, and `handle_key(&mut self, key: crossterm::event::KeyEvent) -> ModalAction`.
  - Key handling invariants:
    - `Esc` returns `ModalAction::Cancel`.
    - `Tab`/`Down` and `BackTab`/`Up` cycle active fields with wrap-around.
    - `Left`/`Right` cycle selector fields (archetype in `NewComponent`, edge kind in `EditConnection`).
    - Printable chars (without Ctrl/Alt) append to the active text field; `Backspace` pops the last char.
    - `Enter` validates inputs: `NewComponent` validates ID via `validate_component_id` and requires non-empty trimmed name (setting `error` and returning `ModalAction::None` on failure); `EditComponent` splits comma-separated tags (trimming empties) and turns non-empty new feature title into `add_feature: Some(...)`; `EditConnection` returns `UpdateConnection` with trimmed optional label.

Tests:
  - Unit tests in `src/tui/modal.rs` covering:
    - `NewComponent` validation rejection on empty/invalid input, then valid submission returning `CreateComponent`.
    - `EditComponent` comma-separated tag parsing and optional `add_feature`.
    - `EditConnection` kind cycling and label update, plus `Esc` cancellation.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 5B: Wire Interactive Modals and Centered Overlay into App and UI

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 5B: Wire ModalState into App ('n', 'e', 'E') and render centered modal overlays in src/tui/ui.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app.rs
  - src/tui/ui.rs
READ_ONLY_REFS:
  - src/tui/modal.rs (ModalState, ModalAction, EDGE_KINDS)
  - src/archetype.rs (ARCHETYPES, scaffold_component)
  - src/storage.rs (save_project_config, save_component, ROCKET_DIR)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub enum ModalState\b' src/tui/modal.rs

[MUTATION_SPEC]
Goal:
  Connect the modal forms to `App` keybindings and persistence, and render active modals as a centered overlay on top of the 3-column layout.

Contract & Behavior:
  - `App` state (`src/tui/app.rs`):
    - Add `pub modal: Option<crate::tui::modal::ModalState>` (initialized to `None`).
    - When `self.modal` is `Some` (and key is not `Ctrl+c`), intercept all key events in `handle_key`, delegate to `modal.handle_key(key)`, and apply the resulting `ModalAction`:
      - `Cancel` closes the modal and returns to `InputMode::Navigate`.
      - `CreateComponent` rejects duplicate IDs cleanly, scaffolds via `scaffold_component` at the first unoccupied grid position, persists via `save_component` when `<root>/.rocket` exists, appends and selects the new component, calls `refresh_audit()`, and closes the modal.
      - `UpdateComponent` updates component fields, appends a new `FeatureItem` when `add_feature` is `Some`, persists via `save_component` when `<root>/.rocket` exists, calls `refresh_audit()`, and closes the modal.
      - `UpdateConnection` updates the matching connection in `project.config.connections`, persists `project.toml` when `<root>/.rocket` exists, calls `refresh_audit()`, and closes the modal.
    - Non-modal keybindings:
      - `'n'` opens `ModalState::new_component()` (`InputMode::Modal`).
      - `'e'` opens `ModalState::edit_component` for the selected component (`InputMode::Modal`).
      - `'E'` opens `ModalState::edit_connection` for the selected component's first outgoing connection (`InputMode::Modal`), or sets a helpful `status_message` if none exists.
  - Overlay rendering (`src/tui/ui.rs`):
    - When `app.modal` is `Some(modal)`, render a centered bordered overlay on top of the main UI using `ratatui::widgets::Clear`, showing `modal.title()`, all fields with the active field highlighted, any validation error in the theme's error color, and a concise keybinding footer hint (`Tab`, `←/→`, `Enter`, `Esc`).

Tests:
  - In `src/tui/app.rs`: drive `'n'` through typing an ID/name and pressing `Enter`, verifying the new component is scaffolded, added, selected, and the modal closes back to `Navigate`.
  - In `src/tui/ui.rs`: render an `App` with an open modal onto `TestBackend` and verify the modal title and keybinding hints appear.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 5C: Suspend-to-`$EDITOR` Markdown Workflow with Automatic Reload

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 5C: Wire suspend-to-$EDITOR Markdown editing ('v' key) in App and run_event_loop with automatic disk reload and audit refresh.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app.rs
  - src/tui/terminal.rs
READ_ONLY_REFS:
  - src/tui/terminal.rs (suspend_for_editor, run_event_loop)
  - src/storage.rs (ROCKET_DIR, COMPONENTS_DIR, save_component)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal:
  Allow the user to press `'v'` on any selected component to open its `.rocket/components/<id>.md` spec in `$EDITOR`, then automatically reload the edited Markdown and refresh audit state upon return.

Contract & Behavior:
  - `src/tui/app.rs`:
    - Add `pub pending_editor_component: Option<String>` to `App` (initialized to `None`).
    - In non-modal `handle_key`: `'v'` queues the selected component's ID into `pending_editor_component` and updates `status_message`.
    - Add `pub fn reload_component_markdown(&mut self, component_id: &str) -> crate::RfResult<()>`: reads `<root>/.rocket/components/<component_id>.md`, updates that component's `markdown_body`, calls `refresh_audit()`, and updates `status_message`.
  - `src/tui/terminal.rs`:
    - In `run_event_loop`, after `app.handle_key(key)`, drain `app.pending_editor_component.take()`:
      - Ensure the target `.md` file exists on disk (persisting the component via `save_component` first if missing).
      - Invoke `suspend_for_editor(terminal, &md_path)`.
      - On `Ok(())`, call `app.reload_component_markdown(&comp_id)` (capturing any error in `app.status_message`); on `Err(err)`, record the error in `app.status_message` without crashing the TUI.

Tests:
  - In `src/tui/app.rs`: using a `tempfile::tempdir()` workspace, save a component, modify its `.rocket/components/<id>.md` file on disk, press `'v'` (asserting `pending_editor_component` is set), call `reload_component_markdown`, and assert `markdown_body` matches the updated file.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 6 Step Blocks

### STEP 6A: Editor Path-Containment Parity, `$EDITOR` Args, and Unit-Tested Editor Flow (`BUG-0002`, `TASK-0027`, `TASK-0028`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 6A: Enforce ID validation and canonical path containment before $EDITOR launch, support $EDITOR arguments, and extract + unit-test the editor workflow in src/tui/terminal.rs (BUG-0002, TASK-0027, TASK-0028).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/terminal.rs
READ_ONLY_REFS:
  - src/tui/terminal.rs:68-174 (suspend_for_editor, run_event_loop)
  - src/storage.rs:12-106 (validate_component_id, ensure_contained, save_component, COMPONENTS_DIR, ROCKET_DIR)
  - src/tui/app.rs:90-125 (reload_component_markdown)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal:
  Close BUG-0002 (path-containment parity before launching $EDITOR), resolve TASK-0027 (unit-test the editor orchestration flow), and fix TASK-0028 item (6) ($EDITOR strings with arguments).

Contract & Behavior:
  - `$EDITOR` parsing:
    - Split the `$EDITOR` value on ASCII whitespace into `(program, args)` (defaulting to `"vi"` with empty args when unset/blank) so values like `"code --wait"` execute `Command::new("code").args(["--wait"]).arg(file_path)`.
  - Path containment parity & component validation:
    - Before launching the editor for a queued `comp_id`:
      1. Validate `comp_id` with `crate::storage::validate_component_id(&comp_id)`.
      2. Confirm the component exists in `app.project.component(&comp_id)` (never launch `$EDITOR` on a nonexistent component or nonexistent `.md` file; record a clear error in `app.status_message` and return).
      3. Ensure `<root>/.rocket/components/<comp_id>.md` exists on disk (persisting via `save_component` if missing; record any save error in `app.status_message` and return without launching `$EDITOR`).
      4. Canonicalize `<root>/.rocket/components` and the target `<comp_id>.md` path and verify `canon_md.starts_with(&canon_dir)` (rejecting symlink escapes or traversal with an error in `app.status_message` without launching `$EDITOR`).
  - Testable orchestration helper (no unwired scaffolding):
    - Extract a helper (e.g., `fn process_pending_editor_with<F>(app: &mut App, mut run_editor: F) where F: FnMut(&Path) -> RfResult<()>`) that drains `app.pending_editor_component.take()`, runs the validation/auto-save/containment checks, invokes `run_editor(&canon_md)`, and calls `app.reload_component_markdown(&comp_id)` on `Ok(())` (surfacing reload or editor errors in `app.status_message`).
    - Wire `run_event_loop` to call `process_pending_editor_with(app, |path| suspend_for_editor(terminal, path))`.

Tests:
  - Unit tests in `src/tui/terminal.rs` covering:
    - `$EDITOR` parsing with arguments (e.g. `"code --wait"`) and blank/default fallback (`"vi"`).
    - Auto-saving a missing `.md` file, invoking the mock editor closure to modify the file, and verifying `app.project` reloads the updated `markdown_body`.
    - Rejecting an invalid component ID (e.g. `"../escape"`), an unknown component ID, and a symlink pointing outside `.rocket/components/` — verifying the mock editor closure is never called and `app.status_message` reports the error.
    - Surfacing a mock editor `Err(...)` in `app.status_message` without panicking.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 6B: Transactional TUI Mutation Rollback, Canvas Viewport Panning & Phase 5 Polish (`BUG-0003`, `BUG-0004`, `TASK-0028`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 6B: Wire CanvasViewport auto-panning via ensure_visible, add rollback on disk-save failure for TUI mutations, and resolve remaining Phase 5 polish items in src/tui/app.rs, src/tui/ui.rs, and src/tui/canvas.rs (BUG-0003, BUG-0004, TASK-0028).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app.rs
  - src/tui/ui.rs
  - src/tui/canvas.rs
READ_ONLY_REFS:
  - src/tui/app.rs:280-660 (move_selected_card, confirm_connect, first_unoccupied_grid_pos, apply_modal_action, handle_key)
  - src/tui/ui.rs:13-42,258-265,380-406 (render, render_footer, render_modal)
  - src/tui/canvas.rs:72-86,294-348 (ensure_visible, compute_label_pos)
  - src/tui/terminal.rs:110-120 (run_event_loop draw call passing &mut App)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal:
  Resolve BUG-0003 (wire `App::viewport` / `ensure_visible` so off-screen cards pan into view), BUG-0004 (prevent in-memory state desync when disk saves fail), and TASK-0028 items (1)–(5).

Contract & Behavior:
  - Canvas viewport panning (`BUG-0003`, no unwired scaffolding):
    - Update `src/tui/ui.rs` `pub fn render(frame: &mut Frame, app: &mut App)` (note `terminal.rs` already passes `app: &mut App`) so before calling `crate::tui::canvas::render_canvas(frame, cols[1], app, app.viewport)`, it computes the canvas inner `Rect` (`Block::default().borders(Borders::ALL).inner(cols[1])`) and calls `crate::tui::canvas::ensure_visible(canvas_inner, &mut app.viewport, selected.position)` whenever `app.selected_component()` is `Some(selected)`.
  - Transactional rollback on disk save failure (`BUG-0004`):
    - In `src/tui/app.rs`, ensure `move_selected_card`, `confirm_connect`, `ModalAction::UpdateComponent`, and `ModalAction::UpdateConnection` never leave `self.project` mutated in memory if `save_component` or `save_project_config` returns `Err`:
      - Validate/save a candidate clone (or restore the previous component / connection state on `Err`), keep `self.audit_findings` consistent via `refresh_audit()`, and record the failure in `self.status_message`.
  - Phase 5 polish (`TASK-0028` items 1–5):
    1. `src/tui/canvas.rs` `compute_label_pos`: avoid placing L-bend corner midpoint labels onto occupied horizontal segment cells (prefer placing above/below the corner or on a clear non-segment cell inside `bounds`).
    2. `src/tui/app.rs` `first_unoccupied_grid_pos`: return `Option<GridPos>` instead of silently falling back to `(0, 0)` when the grid is full; in `ModalAction::CreateComponent`, reject creation with a clear error message on the modal and `status_message` when no grid cell is free.
    3. `src/tui/ui.rs` `render_modal`: compute `popup_width` using `u32` arithmetic (`(u32::from(area.width) * 60 / 100) as u16`) before `.clamp(54, 76)` so wide terminals (`width > 1092`) cannot overflow `u16`.
    4. `src/tui/app.rs` `'v'` key handler: clear `self.connect_source_id = None` and set `self.mode = InputMode::Navigate` before queueing `pending_editor_component`.
    5. `src/tui/ui.rs` `render_footer`: include `[v] Edit MD` in the footer keybind hint bar.

Tests:
  - In `src/tui/ui.rs`:
    - Render an `App` with a selected component at an off-screen grid cell (e.g. `col: 4, row: 2`) onto `TestBackend::new(120, 35)`; assert `app.viewport` updated (`scroll_col > 0 || scroll_row > 0`) and the off-screen component's name appears in the rendered buffer.
    - Verify footer text includes `[v]`.
  - In `src/tui/app.rs`:
    - Test save-failure rollback for at least `move_selected_card`, `confirm_connect`, `UpdateComponent`, and `UpdateConnection` (e.g., making `.rocket/components` or `.rocket/project.toml` unwritable or a directory so save fails) and assert in-memory `self.project` remains unchanged.
    - Test `CreateComponent` on a full `1x1` grid rejects creation without overwriting `(0, 0)`.
    - Test pressing `'v'` while in `Connect` mode clears `connect_source_id` and returns to `InputMode::Navigate`.
  - In `src/tui/canvas.rs`:
    - Test L-bend labeled edge rendering preserves all horizontal/corner segment cells and arrowhead without label overwrite.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 6C: Live Adapter Sync in TUI (Startup Pull, Manual Pull `r`/`S`, Push `p`, and Optional Auto-Poll)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 6C: Implement live adapter sync in the TUI (startup pull, manual pull 'r'/'S', push selected 'p', and optional auto-poll interval) across src/tui/app.rs, src/tui/terminal.rs, and src/main.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app.rs
  - src/tui/terminal.rs
  - src/main.rs
READ_ONLY_REFS:
  - src/adapter.rs:75-265 (load_adapters_file, resolve_active_adapters, reconcile_status, run_push_component, run_push_feature, run_pull_status)
  - src/cli.rs:140-235 (push and pull execution semantics)
  - src/storage.rs:138-200 (save_component, ROCKET_DIR)
  - src/main.rs:1-39 (main, adapters_path)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not alter any CLI subcommand handling (`Some(command)` arm) in src/main.rs.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub fn run_pull_status\b' src/adapter.rs && grep -qE 'pub fn reconcile_status\b' src/adapter.rs

[MUTATION_SPEC]
Goal:
  Enable live external tracker synchronization inside the TUI: automatic pull on startup (when active adapters are configured), manual pull (`'r'` / `'S'`), manual push of the selected component and its unpushed features (`'p'`), and optional periodic auto-poll in the event loop.

Contract & Behavior:
  - `src/tui/app.rs`:
    - Define `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum SyncRequest { Pull, PushSelected }`.
    - Add `pub pending_sync: Option<SyncRequest>` to `App` (initialized to `None`).
    - In non-modal `handle_key`:
      - `'r'` or `'S'` clears `connect_source_id`, resets `mode` to `InputMode::Navigate`, queues `self.pending_sync = Some(SyncRequest::Pull)`, and sets `status_message = "Syncing status from active adapters...".to_string()`.
      - `'p'` clears `connect_source_id`, resets `mode` to `InputMode::Navigate`; if a component is selected, queues `self.pending_sync = Some(SyncRequest::PushSelected)` with a status message, else sets `"No component selected to push"`.
    - Add `pub fn sync_pull(&mut self, adapters_path: &Path) -> RfResult<String>`:
      - If `self.project.config.active_adapters.is_empty()`, sets `status_message = "No active adapters configured"` and returns `Ok(...)`.
      - Loads `adapters_path` via `load_adapters_file`, resolves `active_adapters`, runs `run_pull_status` on each adapter with `pull_status_cmd`, reconciles into a candidate/clone (or rolls back on `save_component` failure), persists updated components via `save_component` when `<root>/.rocket` exists, calls `refresh_audit()`, updates `status_message` with a summary (components updated, tasks synced, features linked), and returns `Ok(summary_msg)`.
    - Add `pub fn sync_push_selected(&mut self, adapters_path: &Path) -> RfResult<String>`:
      - Requires a selected component and non-empty `active_adapters` (returning clear status message if none).
      - Runs `run_push_component` (if configured) and `run_push_feature` for each unpushed feature (marking `pushed = true` and recording `external_id` on success), persists the component via `save_component` when `<root>/.rocket` exists (without leaving partial desync on save failure), calls `refresh_audit()`, updates `status_message`, and returns `Ok(summary_msg)`.
  - `src/tui/terminal.rs`:
    - Update `pub fn run_tui(root: &Path, theme_dirs: &[PathBuf], adapters_path: &Path, poll_interval: Option<Duration>) -> RfResult<()>`:
      - On startup, if `!app.project.config.active_adapters.is_empty()`, run an initial `app.sync_pull(adapters_path)` (recording any error in `app.status_message` without aborting TUI startup).
      - Pass `adapters_path` and `poll_interval` into `run_event_loop`.
    - Extract a testable helper `fn process_pending_sync(app: &mut App, adapters_path: &Path)` that drains `app.pending_sync.take()` and dispatches `SyncRequest::Pull` / `SyncRequest::PushSelected`, surfacing any `Err(err)` in `app.status_message`.
    - In `run_event_loop`, call `process_pending_sync(app, adapters_path)` after key handling; when `poll_interval` is `Some(interval)` and `!app.project.config.active_adapters.is_empty()` and `last_poll.elapsed() >= interval` (and no modal is open), trigger `app.sync_pull(adapters_path)` (recording errors in `app.status_message`) and reset `last_poll`.
  - `src/main.rs`:
    - In the `None =>` TUI launch arm, read optional `RF_POLL_INTERVAL_SECS` env var (parsing positive `u64` seconds into `Some(Duration::from_secs(secs))`, otherwise `None`) and pass `&adapters_path` and `poll_interval` to `rocket_factory::tui::run_tui`.

Tests:
  - In `src/tui/app.rs`:
    - Verify `'r'`, `'S'`, and `'p'` queue the expected `SyncRequest` variants.
    - Using `tempfile::tempdir()` and a mock `sh` adapter in `adapters.toml`, test `sync_pull` updates `external_tasks`, flips component `CardStatus` to `Complete`, persists to disk, and updates `status_message`.
    - Using a mock `sh` adapter, test `sync_push_selected` marks unpushed features as `pushed = true` with returned `external_id` and persists to disk.
  - In `src/tui/terminal.rs`:
    - Test `process_pending_sync` executes queued `Pull` and surfaces adapter errors into `app.status_message` without panicking.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 6D: Path-Safe Theme Resolution and RON Theme Discovery (`src/theme.rs`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 6D: Add path-traversal validation to resolve_theme and implement list_available_themes in src/theme.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/theme.rs
READ_ONLY_REFS:
  - src/theme.rs:62-125 (default_theme, load_theme_file, resolve_theme)
  - src/storage.rs:12-23 (validate_component_id style)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No ratatui dependency in src/theme.rs (keep core theme module UI-library-agnostic).
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub fn resolve_theme\b' src/theme.rs

[MUTATION_SPEC]
Goal:
  Ensure theme name resolution enforces path-containment parity and provide deterministic discovery of available `.ron` themes for the interactive theme switcher.

Contract & Behavior:
  - Path-safe theme name validation in `src/theme.rs`:
    - Validate `theme_name` inside `resolve_theme` (and helper `pub fn validate_theme_name(name: &str) -> RfResult<()>`): reject empty names, names containing path separators (`'/'`, `'\\'`), `".."`, or characters outside `[a-zA-Z0-9_-]`.
    - When resolving `<dir>/<theme_name>.ron`, verify canonical path containment (`canonicalize(&candidate)` starts with `canonicalize(dir)`) before calling `load_theme_file`, returning `RfError::PathEscape` on symlink escape.
  - `pub fn list_available_themes(search_dirs: &[PathBuf]) -> Vec<String>`:
    - Always includes `"crt_amber"`.
    - Scans each existing directory in `search_dirs` for `.ron` files whose file stem passes `validate_theme_name` and whose canonical path is contained within that directory.
    - Deduplicates and returns sorted theme names (`Vec<String>`).

Tests:
  - Unit tests in `src/theme.rs` covering:
    - `resolve_theme` rejects traversal names (`"../secret"`, `"a/b"`, `""`) and symlink escapes pointing outside the search dir.
    - `list_available_themes` always includes `"crt_amber"`, discovers custom `.ron` files across multiple dirs, ignores non-`.ron` files and invalid names, and returns deduplicated sorted names.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn list_available_themes\b' src/theme.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 6E: Keyboard Help Overlay (`?`) and RON Theme Switcher Modal (`t`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 6E: Implement the '?' keyboard help overlay and 't' RON theme switcher modal across src/tui/modal.rs, src/tui/app.rs, and src/tui/ui.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/modal.rs
  - src/tui/app.rs
  - src/tui/ui.rs
READ_ONLY_REFS:
  - src/theme.rs:62-140 (resolve_theme, list_available_themes, Theme)
  - src/tui/terminal.rs:28-36 (default_theme_dirs)
  - src/tui/modal.rs:1-150 (ModalState, ModalAction, handle_key)
  - src/tui/ui.rs:258-406 (render_footer, render_modal)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub fn list_available_themes\b' src/theme.rs && grep -qE 'pub enum ModalState\b' src/tui/modal.rs

[MUTATION_SPEC]
Goal:
  Provide an in-app `?` keyboard reference overlay and an interactive `t` RON theme switcher modal that applies and persists the selected theme.

Contract & Behavior:
  - `src/tui/modal.rs`:
    - Add `#[derive(Debug, Clone, PartialEq, Eq)] pub struct ThemeSwitcherForm { pub themes: Vec<String>, pub selected_index: usize, pub error: Option<String> }` with helper `pub fn selected_theme(&self) -> Option<&str>`.
    - Extend `ModalState` with:
      - `Help`
      - `ThemeSwitcher(ThemeSwitcherForm)`
    - Extend `ModalAction` with:
      - `SelectTheme { name: String }`
    - Add constructors `ModalState::help()` and `ModalState::theme_switcher(themes: Vec<String>, current_theme: &str)` (pre-selecting `current_theme` if present).
    - Update `title(&self)` (`"Keyboard Help"`, `"Switch Theme"`) and `handle_key`:
      - `Help`: `Esc`, `Enter`, `'?'`, or `'q'` returns `ModalAction::Cancel`.
      - `ThemeSwitcher`: `Up`/`'k'` and `Down`/`'j'` move `selected_index` with wrap-around; `Enter` returns `ModalAction::SelectTheme { name }` (or `Cancel` if empty); `Esc` returns `ModalAction::Cancel`.
  - `src/tui/app.rs`:
    - Add `pub theme_dirs: Vec<PathBuf>` to `App`, initialized in `App::new` to `crate::tui::terminal::default_theme_dirs(&root)` (preserving `App::new` signature).
    - Non-modal `handle_key`:
      - `'?'` clears `connect_source_id`, opens `ModalState::help()`, sets `mode = InputMode::Modal`, and updates `status_message`.
      - `'t'` clears `connect_source_id`, discovers themes via `crate::theme::list_available_themes(&self.theme_dirs)`, opens `ModalState::theme_switcher(themes, &self.project.config.theme)`, sets `mode = InputMode::Modal`, and updates `status_message`.
    - In `apply_modal_action`, handle `ModalAction::SelectTheme { name }`:
      - Resolve the theme via `crate::theme::resolve_theme(&name, &self.theme_dirs)`. On error, display error in the modal and `status_message` without closing.
      - Persist updated `project.config.theme = name` via `save_project_config` when `<root>/.rocket` exists — rolling back `project.config.theme` and keeping the previous `self.theme` if saving fails (BUG-0004 parity).
      - On success, update `self.theme`, close modal, return to `InputMode::Navigate`, and set `status_message = format!("Theme switched to {name}")`.
  - `src/tui/ui.rs`:
    - Render `ModalState::Help` in `render_modal` with a concise, organized list of all TUI keybindings (`Tab/Shift+Tab`, `hjkl`/Arrows, `n`, `e`, `E`, `m`, `c`, `v`, `f`, `r`/`S`, `p`, `t`, `?`, `Esc`, `q`).
    - Render `ModalState::ThemeSwitcher` in `render_modal` listing available themes with the selected row highlighted, active marker for current theme, error line if any, and `[↑/↓] Select  [Enter] Apply  [Esc] Cancel` footer hint.
    - Update `render_footer` to include concise hints for `[r/S] Sync`, `[p] Push`, `[t] Theme`, and `[?] Help`.

Tests:
  - In `src/tui/modal.rs`: test `Help` dismissal (`Esc`/`?`) and `ThemeSwitcher` navigation + `Enter` returning `ModalAction::SelectTheme`.
  - In `src/tui/app.rs`: write a custom `amber_alt.ron` in a tempdir, set `app.theme_dirs`, drive `'t'` → select `amber_alt` → `Enter`, and verify `app.theme.name == "amber_alt"`, `project.config.theme == "amber_alt"`, and persisted `project.toml` reflects `"amber_alt"`.
  - In `src/tui/ui.rs`: render both `ModalState::Help` and `ModalState::ThemeSwitcher` onto `TestBackend` and assert titles and keybind/theme entries appear.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 6F: End-to-End Integration Test Suite (`tests/e2e.rs`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 6F: Add end-to-end integration tests in tests/e2e.rs covering CLI workflows, mock adapter push/pull scripts, live TUI sync, theme switching, and Ratatui TestBackend snapshot rendering.

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/e2e.rs (NEW)
READ_ONLY_REFS:
  - src/lib.rs (public module exports)
  - src/cli.rs (Command, ExportKind, execute_command)
  - src/tui/app.rs (App, sync_pull, sync_push_selected, handle_key)
  - src/tui/ui.rs (render)
  - src/theme.rs (DEFAULT_CRT_AMBER_RON, resolve_theme)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/ or tests/.
  - Test fixtures must use reserved placeholder data only (`example.com`, `192.0.2.0/24`, `testuser`).

[PRE_GATE]
grep -qE 'pub fn sync_pull\b' src/tui/app.rs && grep -qE 'pub fn list_available_themes\b' src/theme.rs

[MUTATION_SPEC]
Goal:
  Verify the complete Rocket Factory platform end-to-end from the public library API across CLI commands, subprocess mock adapters, persistence, live TUI sync, overlays, and Ratatui `TestBackend` rendering.

Contract & Behavior:
  - Create `tests/e2e.rs` with integration tests exercising:
    1. **CLI lifecycle + mock adapter roundtrip**:
       - `init` a workspace in a `tempfile::tempdir()`.
       - Scaffold and save components (`view_box`, `data_stream`) with a connection and an unpushed feature.
       - Run `Command::Audit { strict: true }` and assert non-zero exit code when a gap component exists.
       - Run `Command::Export` for `Manifest`, `Roadmap`, and `Json` formats and verify key output fields.
       - Configure a mock `sh` adapter in `adapters.toml` and run `Command::Push` followed by `Command::Pull`, verifying features become `pushed = true` with `external_id` and `external_tasks` reconcile to `TaskStatus::Complete`.
       - Re-run `Command::Audit { strict: true }` after closing gaps and assert exit code `0`.
    2. **TUI live sync + complete-green border snapshot**:
       - Load the workspace into `App`, trigger `sync_pull` against a mock `sh` adapter returning `Complete` tasks for a component, render onto `TestBackend::new(140, 40)` via `rocket_factory::tui::ui::render`, and assert:
         - Rendered buffer shows the component name, `Tasks 1/1`, connector arrow, and zero gaps.
         - At least one border cell of the completed card uses the theme's `status_complete` RGB color (`Color::Rgb(r, g, b)` with `g > r`).
    3. **TUI interactive workflows snapshot (viewport panning, modals, theme switch, help)**:
       - Place a component off-screen (e.g. `col: 4, row: 2`), select it, render onto `TestBackend::new(120, 35)`, and assert viewport pans and renders the off-screen component.
       - Drive `'t'` to switch to a custom `.ron` theme file in a tempdir, verify persistence in `.rocket/project.toml`, and render onto `TestBackend` verifying the new theme's background/foreground RGB color appears in the buffer.
       - Drive `'?'` and verify the `"Keyboard Help"` overlay renders with keybinding documentation.

Tests:
  - All integration tests in `tests/e2e.rs` must pass under `cargo test --workspace` with zero clippy warnings.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' src/ tests/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 7 Step Blocks

### STEP 7A: Propagate `theme_dirs` in `run_tui` and Preserve Modal State on Edit Save Failure (`BUG-0005`, `BUG-0006`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 7A: Propagate caller-supplied theme_dirs into App inside run_tui and keep EditComponent/EditConnection modals open with form.error on disk-save failure (BUG-0005, BUG-0006).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/terminal.rs
  - src/tui/app.rs
READ_ONLY_REFS:
  - src/tui/terminal.rs:180-206 (run_tui)
  - src/tui/app.rs:615-745 (apply_modal_action: UpdateComponent, UpdateConnection, SelectTheme)
  - src/tui/modal.rs:15-95 (EditComponentForm, EditConnectionForm error fields)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub fn run_tui\b' src/tui/terminal.rs && grep -qE 'pub theme_dirs:' src/tui/app.rs

[MUTATION_SPEC]
Goal:
  Close BUG-0005 (`run_tui` ignoring caller-provided `theme_dirs` for the `t` theme switcher) and BUG-0006 (`UpdateComponent` and `UpdateConnection` discarding user edits by closing the modal on disk-save failure).

Contract & Behavior:
  - `src/tui/terminal.rs` (`BUG-0005`):
    - Extract a testable helper `fn build_tui_app(root: &Path, theme_dirs: &[PathBuf]) -> RfResult<App>` that loads the project via `crate::storage::load_project(root)?`, resolves the initial theme via `crate::theme::resolve_theme(&project.config.theme, theme_dirs)?`, constructs `App::new(root.to_path_buf(), project, theme)`, and sets `app.theme_dirs = theme_dirs.to_vec()`.
    - Wire `run_tui` to call `let mut app = build_tui_app(root, theme_dirs)?;` (no unwired scaffolding).
  - `src/tui/app.rs` (`BUG-0006`):
    - In `apply_modal_action`, for `ModalAction::UpdateComponent`:
      - On `Err(err)` from `save_component`: format `msg = format!("Failed to save {name}: {err}")`, set `form.error = Some(msg.clone())` on `ModalState::EditComponent(ref mut form)`, set `self.status_message = msg`, re-attach `self.modal = Some(modal)`, keep `self.mode = InputMode::Modal`, leave `self.project` unchanged, and `return`.
    - In `apply_modal_action`, for `ModalAction::UpdateConnection`:
      - On `Err(err)` from `save_project_config`: format `msg = format!("Failed to save connections: {err}")`, set `form.error = Some(msg.clone())` on `ModalState::EditConnection(ref mut form)`, set `self.status_message = msg`, re-attach `self.modal = Some(modal)`, keep `self.mode = InputMode::Modal`, leave `self.project.config` unchanged, and `return`.

Tests:
  - In `src/tui/terminal.rs`:
    - Unit test `build_tui_app` with a custom theme directory containing a valid `.ron` file (e.g. `cobalt_custom.ron`), asserting `app.theme_dirs == custom_dirs` and `crate::theme::list_available_themes(&app.theme_dirs)` contains `"cobalt_custom"`.
  - In `src/tui/app.rs`:
    - Update/add save-failure rollback tests for `UpdateComponent` and `UpdateConnection` asserting that on disk-save error: `self.project` is unchanged, `app.mode == InputMode::Modal`, `app.modal.is_some()`, and `form.error.is_some()`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 7B: Dynamic Modal Width for Unclipped 80-Column Keyboard Help (`BUG-0007`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 7B: Size render_modal popup width from rendered line widths so Keyboard Help renders without wrapping or footer clipping on 80-column terminals (BUG-0007).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/ui.rs
READ_ONLY_REFS:
  - src/tui/ui.rs:385-505 (ModalState::Help lines and render_modal sizing)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'ModalState::Help =>' src/tui/ui.rs

[MUTATION_SPEC]
Goal:
  Close BUG-0007 so `ModalState::Help` (and all other modals) render cleanly on standard 80x24 terminals without horizontal line wrapping pushing the footer hint below the modal border.

Contract & Behavior:
  - In `src/tui/ui.rs` `render_modal`:
    - Compute `content_width` from the longest rendered line in `lines` (`lines.iter().map(Line::width).max().unwrap_or(0)`) plus border/padding allowance (`4` cols), converted safely via `u16::try_from(...).unwrap_or(u16::MAX)`.
    - Compute the target `popup_width` as `((u32::from(area.width) * 60 / 100) as u16).max(content_width).clamp(54, 76)` capped by `area.width.saturating_sub(2)` (when `area.width > 2`, else `area.width`), preserving overflow safety on wide terminals (`width > 1092`).
    - Ensure every line in `ModalState::Help` fits within `72` display columns (and `<= 70` cols) so at `80x24` no line wraps and the bottom footer hint `[Esc/?/Enter/q] Close` remains fully visible inside the modal border.

Tests:
  - In `src/tui/ui.rs`:
    - Add a `TestBackend::new(80, 24)` test rendering `ModalState::Help` and asserting `"Keyboard Help"`, `"New component / Edit component / Edit edge"`, and `"[Esc/?/Enter/q] Close"` all appear intact in the buffer.
    - Keep existing `render_modal_handles_wide_terminal_without_overflow` (`1200x35`) passing.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 7C: Fix Multi-Adapter Feature Push Across CLI and TUI + E2E Verification (`TASK-0035`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 7C: Fix multi-adapter feature push short-circuiting in src/cli.rs and src/tui/app.rs and add E2E integration coverage in tests/e2e.rs (TASK-0035).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/cli.rs
  - src/tui/app.rs
  - tests/e2e.rs
READ_ONLY_REFS:
  - src/cli.rs:153-195 (Command::Push loop)
  - src/tui/app.rs:195-258 (sync_push_selected)
  - src/adapter.rs:135-225 (run_push_component, run_push_feature)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/ or tests/.
  - No `.unwrap()` or `.expect()` in non-test code.
  - Test fixtures must use reserved placeholder data only (`example.com`, `192.0.2.0/24`, `testuser`).

[PRE_GATE]
grep -qE 'pub fn sync_push_selected\b' src/tui/app.rs && grep -qE 'Command::Push' src/cli.rs

[MUTATION_SPEC]
Goal:
  Close TASK-0035 so configuring multiple active adapters pushes every unpushed feature to all active adapters (instead of short-circuiting after the first adapter flips `feature.pushed = true`), and verify both multi-adapter push and 80-column help rendering end-to-end.

Contract & Behavior:
  - `src/cli.rs` (`Command::Push`):
    - For each target component, snapshot the indices of features where `!feature.pushed` before iterating across `active_adapters` (or push per-component across all `active_adapters` before marking `feature.pushed = true`).
    - For each unpushed feature index, invoke `adapter::run_push_feature` on every active adapter that has `push_feature_cmd.is_some()`, incrementing `features_pushed` for each successful push and recording the first non-`None` `external_id` returned.
    - Only after all active adapters with `push_feature_cmd` succeed for a component's unpushed features, mark those features `pushed = true` (with their recorded `external_id`) and persist via `storage::save_component`.
  - `src/tui/app.rs` (`sync_push_selected`):
    - Apply the exact same multi-adapter feature-push semantics on the candidate `Project` clone: collect unpushed feature indices for `comp_id` up front, run `run_push_feature` across every active adapter with `push_feature_cmd.is_some()`, mark pushed + first non-`None` `external_id` once pushed, persist via `save_component(&self.root, comp)?`, and commit `self.project = candidate` only after disk save succeeds (preserving BUG-0004 rollback).
  - `tests/e2e.rs`:
    - Add an end-to-end test configuring two mock `sh` adapters (`tracker_a`, `tracker_b`) that each log pushed feature payloads to separate temp files, run both CLI `Command::Push` and TUI `sync_push_selected` (on separate components), and assert both adapters received the unpushed features, `features_pushed == 2`, and `external_id` / `pushed = true` persisted to disk.
    - Add an 80x24 `TestBackend` snapshot assertion for `ModalState::Help` verifying the footer hint `[Esc/?/Enter/q] Close` is visible.

Tests:
  - Unit tests in `src/cli.rs` and `src/tui/app.rs` verifying 2 active mock `sh` adapters both receive unpushed features.
  - Integration tests in `tests/e2e.rs` passing under `cargo test --workspace`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' src/ tests/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 8 Step Blocks

### STEP 8A: Shared Multi-Adapter Feature Push Helper (`TASK-0039`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 8A: Extract a shared push_unpushed_features helper in src/adapter.rs and refactor src/cli.rs and src/tui/app.rs to use it (TASK-0039).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/adapter.rs
  - src/cli.rs
  - src/tui/app.rs
READ_ONLY_REFS:
  - src/adapter.rs:230-260 (run_push_feature)
  - src/cli.rs:150-225 (Command::Push loop)
  - src/tui/app.rs:215-285 (sync_push_selected)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub fn run_push_feature\b' src/adapter.rs && grep -qE 'pub fn sync_push_selected\b' src/tui/app.rs

[MUTATION_SPEC]
Goal:
  Close TASK-0039 by eliminating the duplicated ~45-line multi-adapter feature-push loop between CLI (`Command::Push`) and TUI (`sync_push_selected`) while preserving identical behavior and rollback guarantees.

Contract & Behavior:
  - `src/adapter.rs`:
    - Define `#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct FeaturePushSummary { pub features_pushed: usize, pub modified: bool }`.
    - Define `pub fn push_unpushed_features(adapters: &[&AdapterConfig], workdir: &Path, component: &mut Component) -> RfResult<FeaturePushSummary>`:
      - Filter `adapters` to those with `push_feature_cmd.is_some()`. If empty, return `Ok(FeaturePushSummary::default())`.
      - Snapshot indices of features in `component.features` where `!feature.pushed`. If empty, return `Ok(FeaturePushSummary::default())`.
      - For each unpushed feature index, invoke `run_push_feature(active, workdir, &component.id, feature)?` across every filtered adapter, incrementing `features_pushed` and recording the first non-`None` `external_id`.
      - Only after all adapter calls succeed for every unpushed feature, mark those features `pushed = true`, assign the recorded `external_id` if `Some`, and set `modified = true`.
      - Return `Ok(FeaturePushSummary { features_pushed, modified })`.
  - `src/cli.rs` (`Command::Push`):
    - Replace the inline unpushed-feature loop with a call to `adapter::push_unpushed_features(&active_adapters, root, comp)?`, accumulating `features_pushed` and persisting via `storage::save_component(root, comp)?` when `summary.modified` is true.
  - `src/tui/app.rs` (`sync_push_selected`):
    - Replace the inline unpushed-feature loop with a call to `push_unpushed_features(&active_adapters, &self.root, comp)?` on the `candidate` project clone, preserving disk-save-before-commit rollback (`BUG-0004`).

Tests:
  - In `src/adapter.rs`:
    - Unit test `push_unpushed_features_sends_to_all_adapters_and_records_first_id` using 2 mock `sh` adapters.
    - Unit test `push_unpushed_features_leaves_unpushed_on_second_adapter_error` verifying `feature.pushed` stays `false` and `external_id` stays `None` when the second adapter exits non-zero.
  - All existing CLI, TUI, and E2E multi-adapter tests must continue to pass without modification.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn push_unpushed_features\b' src/adapter.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 8B: Confirm-Delete Modal State and Key Handling

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 8B: Add ConfirmDelete modal state, target enum, and confirmation key handling in src/tui/modal.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/modal.rs
READ_ONLY_REFS:
  - src/tui/modal.rs:107-160 (ModalState, ModalAction)
  - src/tui/modal.rs:200-350 (ModalState::title, handle_modal_key)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub enum ModalState\b' src/tui/modal.rs && grep -qE 'pub enum ModalAction\b' src/tui/modal.rs

[MUTATION_SPEC]
Goal:
  Provide a pure, testable confirmation modal for deleting components or connections so destructive TUI actions require explicit confirmation (`Enter`/`y`) and can display disk-error feedback without closing.

Contract & Behavior:
  - In `src/tui/modal.rs`:
    - Define `#[derive(Debug, Clone, PartialEq, Eq)] pub enum ConfirmDeleteTarget`:
      - `Component { id: String, name: String, affected_connections: usize }`
      - `Connection { from: String, to: String }`
    - Define `#[derive(Debug, Clone, PartialEq, Eq)] pub struct ConfirmDeleteForm { pub target: ConfirmDeleteTarget, pub error: Option<String> }`.
    - Add variant `ModalState::ConfirmDelete(ConfirmDeleteForm)`.
    - Add variants to `ModalAction`:
      - `DeleteComponent { id: String }`
      - `DeleteConnection { from: String, to: String }`
    - Add constructors on `ModalState`:
      - `pub fn confirm_delete_component(id: impl Into<String>, name: impl Into<String>, affected_connections: usize) -> Self`
      - `pub fn confirm_delete_connection(from: impl Into<String>, to: impl Into<String>) -> Self`
    - Update `ModalState::title(&self)` to return `"Delete Component"` for `ConfirmDeleteTarget::Component { .. }` and `"Delete Connection"` for `ConfirmDeleteTarget::Connection { .. }`.
    - Update `handle_modal_key`:
      - For `ModalState::ConfirmDelete(form)`:
        - `KeyCode::Enter | KeyCode::Char('y' | 'Y')`: clear `form.error = None` and return `ModalAction::DeleteComponent { id }` or `ModalAction::DeleteConnection { from, to }`.
        - `KeyCode::Esc | KeyCode::Char('n' | 'N')`: return `ModalAction::Cancel`.
        - All other keys: return `ModalAction::None`.

Tests:
  - In `src/tui/modal.rs`:
    - Unit tests verifying `Enter` and `'y'` emit `ModalAction::DeleteComponent` / `ModalAction::DeleteConnection`, `'n'` and `Esc` emit `ModalAction::Cancel`, and unrelated keys emit `ModalAction::None`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub enum ConfirmDeleteTarget\b' src/tui/modal.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 8C: Wire Delete Component (`d`) and Delete Connection (`D`) in TUI + E2E Verification

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 8C: Wire d (delete component) and D (delete connection) keybinds, atomic rollback persistence, ConfirmDelete/Help modal rendering, and E2E tests in src/tui/app.rs, src/tui/ui.rs, and tests/e2e.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app.rs
  - src/tui/ui.rs
  - tests/e2e.rs
READ_ONLY_REFS:
  - src/tui/modal.rs (ConfirmDeleteForm, ConfirmDeleteTarget, ModalAction::DeleteComponent, ModalAction::DeleteConnection)
  - src/storage.rs:165-197 (delete_component, save_project_config)
  - src/tui/ui.rs:385-510 (ModalState::Help, render_modal)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/ or tests/.
  - No `.unwrap()` or `.expect()` in non-test code.
  - Test fixtures must use reserved placeholder data only (`example.com`, `192.0.2.0/24`, `testuser`).

[PRE_GATE]
grep -qE 'pub enum ConfirmDeleteTarget\b' src/tui/modal.rs && grep -qE 'pub fn delete_component\b' src/storage.rs

[MUTATION_SPEC]
Goal:
  Complete TUI CRUD workflows by enabling safe, confirmation-guarded deletion of components (`d`, including cleanup of incident connections) and connections (`D`), with disk-failure rollback and unclipped 80x24 help rendering.

Contract & Behavior:
  - `src/tui/app.rs`:
    - In `InputMode::Navigate`:
      - `'d'`: if a component is selected, count `affected_connections` where `conn.from == comp.id || conn.to == comp.id`, open `ModalState::confirm_delete_component(comp.id.clone(), comp.name.clone(), affected_connections)`, set `self.mode = InputMode::Modal`, and set status `"Confirm delete component {}"`. If no component is selected, set status `"No component selected to delete"`.
      - `'D'`: if a component is selected, locate the first connection on it (preferring outgoing `conn.from == comp.id`, falling back to incoming `conn.to == comp.id`, matching `'E'`), open `ModalState::confirm_delete_connection(conn.from.clone(), conn.to.clone())`, set `self.mode = InputMode::Modal`, and set status `"Confirm delete connection {} -> {}"`. If none exists, set status `"No connection on selected component to delete"`.
    - In `apply_modal_action`:
      - `ModalAction::DeleteComponent { id }`:
        - Build `candidate_config` with all connections where `conn.from == id || conn.to == id` removed.
        - When `self.root.join(ROCKET_DIR).exists()`:
          - Delete component files via `crate::storage::delete_component(&self.root, &id)`.
          - On `Err(err)`: set `form.error = Some(msg.clone())`, `self.status_message = msg`, re-attach `self.modal = Some(modal)`, keep `self.mode = InputMode::Modal`, leave `self.project` unchanged, and return.
          - If `candidate_config.connections.len() != self.project.config.connections.len()`, persist `save_project_config(&self.root, &candidate_config)`. On `Err(err)`: best-effort re-save the deleted component via `save_component`, set `form.error = Some(msg.clone())`, re-attach modal, keep `InputMode::Modal`, leave `self.project` unchanged, and return.
        - On success: remove the component from `self.project.components`, commit `self.project.config = candidate_config`, call `self.clamp_selection()`, reset `self.detail_scroll = 0`, call `self.refresh_audit()`, set `self.mode = InputMode::Navigate`, and set status `"Deleted component {id}"`.
      - `ModalAction::DeleteConnection { from, to }`:
        - Build `candidate_config` with the `(from, to)` connection removed.
        - When `self.root.join(ROCKET_DIR).exists()`, persist `save_project_config(&self.root, &candidate_config)`. On `Err(err)`: set `form.error = Some(msg.clone())`, `self.status_message = msg`, re-attach `self.modal = Some(modal)`, keep `self.mode = InputMode::Modal`, leave `self.project.config` unchanged, and return.
        - On success: commit `self.project.config = candidate_config`, call `self.refresh_audit()`, set `self.mode = InputMode::Navigate`, and set status `"Deleted connection {from} -> {to}"`.
  - `src/tui/ui.rs`:
    - Handle `ModalState::ConfirmDelete(form)` in `render_modal`:
      - For `ConfirmDeleteTarget::Component { id, name, affected_connections }`: display `"  Delete component '{name}' ({id})?"` and when `affected_connections > 0`, a warning line noting that `{affected_connections}` connection(s) will also be removed.
      - For `ConfirmDeleteTarget::Connection { from, to }`: display `"  Delete connection '{from} -> {to}'?"`.
      - Return `form.error.as_deref()` for standard error rendering and use footer hint `"  [Enter/y] Confirm Delete  [Esc/n] Cancel"`.
    - Update `ModalState::Help` under `"  Editing & Canvas"` to document `d / D` (`"    d / D             Delete component / Delete edge"`) while keeping every Help line `<= 70` cols and total Help popup height `<= 22` rows so `80x24` terminals render unclipped with `"[Esc/?/Enter/q] Close"` visible.
  - `tests/e2e.rs`:
    - Add E2E test `e2e_tui_delete_connection_and_component_persists_to_disk` driving `'D'` + `'y'` to delete a connection, `'d'` + `'n'` to cancel component deletion, and `'d'` + `'y'` to delete a component with incident edges, verifying `.rocket/` on disk via `storage::load_project` after each step.

Tests:
  - Unit tests in `src/tui/app.rs` for delete component (including incident connection cleanup), delete connection, cancel via `Esc`/`n`, and save-failure rollback keeping modal open with `form.error`.
  - Unit tests in `src/tui/ui.rs` verifying `ModalState::ConfirmDelete` rendering and `80x24` `ModalState::Help` rendering with both `"Delete component / Delete edge"` and `"[Esc/?/Enter/q] Close"` intact.
  - E2E test in `tests/e2e.rs` passing under `cargo test --workspace`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' src/ tests/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 8D: User & Adapter Documentation (`README.md`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 8D: Create README.md documenting Rocket Factory installation, CLI commands, TUI keybindings, .rocket/ workspace layout, RON themes, and external adapter contracts.

[SCOPE_LOCK]
ALLOWED_FILES:
  - README.md (NEW)
READ_ONLY_REFS:
  - Rocket Factory.md (product overview)
  - src/cli.rs (CLI subcommands and flags)
  - src/main.rs (RF_POLL_INTERVAL_SECS, default paths)
  - src/tui/ui.rs (ModalState::Help keybindings)
  - src/adapter.rs (AdaptersFile, AdapterConfig, PushFeaturePayload, PushResponse, PullStatusResponse)
  - src/theme.rs (DEFAULT_CRT_AMBER_RON, theme search paths)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No sensitive data (use only reserved placeholders: `example.com`, `192.0.2.0/24`, `testuser`).
  - No marketing, sales, or hype language; list only features, flags, keybindings, and contracts verified directly in the current codebase.

[PRE_GATE]
test ! -f README.md && grep -qE 'Delete component / Delete edge' src/tui/ui.rs

[MUTATION_SPEC]
Goal:
  Provide strictly factual, informative documentation at the repository root covering only features, commands, keybindings, file formats, and adapter contracts actually implemented and verifiable in the codebase (no sales or hype).

Contract & Behavior:
  - Create `README.md` with sections:
    1. **Overview & Quickstart**: build/install (`cargo build --release`, `cargo install --path .`), `rf init --name <name> --description <desc>`, launching TUI (`rf --path <dir>`).
    2. **CLI Reference**: `rf init`, `rf audit [--strict]`, `rf export --format <manifest|roadmap|json> [--component <id>]`, `rf push [--component <id>] [--adapter <name>]`, `rf pull [--adapter <name>]`, global flags (`--path`, `--adapters-file`), and environment variables (`RF_POLL_INTERVAL_SECS`, `$EDITOR`).
    3. **TUI Keyboard Reference**: complete table matching `ModalState::Help` (`Tab`/`Shift+Tab`, `hjkl`/Arrows, `f`, `n`/`e`/`E`, `d`/`D`, `m`/`c`, `v`, `r`/`S`, `p`, `t`, `?`, `Esc`/`q`).
    4. **Workspace Layout**: `.rocket/project.toml`, `.rocket/components/<id>.toml`, `.rocket/components/<id>.md`, and `.rocket/themes/*.ron`.
    5. **RON Themes**: search order (`.rocket/themes/`, `~/.config/rocket-factory/themes/`, built-in `crt_amber`) and minimal custom `.ron` example.
    6. **External Adapters (`adapters.toml`)**: default path (`~/.config/rocket-factory/adapters.toml`), `AdapterConfig` schema, and JSON stdin/stdout contracts for `push_component_cmd`, `push_feature_cmd`, and `pull_status_cmd`.

[POST_GATE]
test -s README.md && grep -q 'rf init' README.md && grep -q 'adapters.toml' README.md && grep -q 'Delete component' README.md && cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 8E: Confirmation-Guarded Delete Component (`d`) & Delete Connection (`D`) with Graceful Connection Cleanup (`TASK-0044`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 8E: Add ConfirmDelete modal state/actions, wire d (delete component with graceful incident-connection cleanup) and D (delete connection) keybinds, exhaustive match arms, rendering, and E2E verification across src/tui/modal.rs, src/tui/app.rs, src/tui/ui.rs, and tests/e2e.rs (supersedes STEP 8B + STEP 8C, closes TASK-0044).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/modal.rs
  - src/tui/app.rs
  - src/tui/ui.rs
  - tests/e2e.rs
READ_ONLY_REFS:
  - src/tui/modal.rs:120-160 (ModalState, ModalAction)
  - src/tui/modal.rs:224-247 (ModalState::title, ModalState::handle_key)
  - src/tui/app.rs:545-755 (apply_modal_action)
  - src/tui/app.rs:764-898 (handle_key)
  - src/tui/ui.rs:308-511 (render_modal, ModalState::Help)
  - src/storage.rs:165-197 (delete_component, save_project_config)
  - src/audit.rs:120-135 (DanglingConnection check)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/ or tests/.
  - No `.unwrap()` or `.expect()` in non-test code.
  - Test fixtures must use reserved placeholder data only (`example.com`, `192.0.2.0/24`, `testuser`).

[PRE_GATE]
grep -qE 'pub enum ModalState\b' src/tui/modal.rs && grep -qE 'pub fn delete_component\b' src/storage.rs

[MUTATION_SPEC]
Goal:
  Resolve TASK-0044 by implementing the ConfirmDelete modal and its exhaustive consumers in a single atomic step, completing TUI CRUD deletion for components (`d`) and connections (`D`) while breaking incident connections gracefully on disk and in memory with transactional rollback and zero dangling-connection audit findings.

Contract & Behavior:
  - `src/tui/modal.rs`:
    - Define `#[derive(Debug, Clone, PartialEq, Eq)] pub enum ConfirmDeleteTarget`:
      - `Component { id: String, name: String, affected_connections: usize }`
      - `Connection { from: String, to: String }`
    - Define `#[derive(Debug, Clone, PartialEq, Eq)] pub struct ConfirmDeleteForm { pub target: ConfirmDeleteTarget, pub error: Option<String> }`.
    - Add variant `ModalState::ConfirmDelete(ConfirmDeleteForm)`.
    - Add variants to `ModalAction`:
      - `DeleteComponent { id: String }`
      - `DeleteConnection { from: String, to: String }`
    - Add constructors on `ModalState`:
      - `pub fn confirm_delete_component(id: impl Into<String>, name: impl Into<String>, affected_connections: usize) -> Self`
      - `pub fn confirm_delete_connection(from: impl Into<String>, to: impl Into<String>) -> Self`
    - Update `ModalState::title(&self)` to return `"Delete Component"` for `ConfirmDeleteTarget::Component { .. }` and `"Delete Connection"` for `ConfirmDeleteTarget::Connection { .. }`.
    - Update `ModalState::handle_key(&mut self, key: KeyEvent) -> ModalAction` with a helper `handle_confirm_delete_key(form: &mut ConfirmDeleteForm, key: KeyEvent) -> ModalAction`:
      - `KeyCode::Enter | KeyCode::Char('y' | 'Y')`: clear `form.error = None` and return `ModalAction::DeleteComponent { id }` or `ModalAction::DeleteConnection { from, to }`.
      - `KeyCode::Esc | KeyCode::Char('n' | 'N')`: return `ModalAction::Cancel`.
      - All other keys: return `ModalAction::None`.
  - `src/tui/app.rs`:
    - In `handle_key` (non-modal mode):
      - `KeyCode::Char('d')`: clear `self.connect_source_id = None`; if a component is selected, count `affected_connections` where `conn.from == comp.id || conn.to == comp.id`, open `ModalState::confirm_delete_component(comp.id.clone(), comp.name.clone(), affected_connections)`, set `self.mode = InputMode::Modal`, and set status `"Confirm delete component {}"`. If no component is selected, set status `"No component selected to delete"`.
      - `KeyCode::Char('D')`: clear `self.connect_source_id = None`; if a component is selected, locate the first connection on it (preferring outgoing `conn.from == comp.id`, falling back to incoming `conn.to == comp.id`), open `ModalState::confirm_delete_connection(conn.from.clone(), conn.to.clone())`, set `self.mode = InputMode::Modal`, and set status `"Confirm delete connection {} -> {}"`. If none exists, set status `"No connection on selected component to delete"`.
    - In `apply_modal_action` (exhaustive match on `ModalAction`):
      - `ModalAction::DeleteComponent { id }`:
        - Build `candidate_config = self.project.config.clone()` with all incident connections removed (`candidate_config.connections.retain(|c| c.from != id && c.to != id)`).
        - Track `connections_changed = candidate_config.connections.len() != self.project.config.connections.len()`.
        - When `self.root.join(ROCKET_DIR).exists()`:
          - Break connections on disk first: if `connections_changed`, persist `save_project_config(&self.root, &candidate_config)`. On `Err(err)`: set `form.error = Some(msg.clone())`, `self.status_message = msg`, re-attach `self.modal = Some(modal)`, keep `self.mode = InputMode::Modal`, leave `self.project` unchanged, and return.
          - Delete component files via `crate::storage::delete_component(&self.root, &id)`. On `Err(err)`: if `connections_changed`, best-effort restore `let _ = save_project_config(&self.root, &self.project.config);`; set `form.error = Some(msg.clone())`, `self.status_message = msg`, re-attach `self.modal = Some(modal)`, keep `self.mode = InputMode::Modal`, leave `self.project` unchanged, and return.
        - On success: remove the component from `self.project.components`, commit `self.project.config = candidate_config`, clear `self.connect_source_id = None`, clear `self.pending_editor_component` if it equals `Some(&id)`, call `self.clamp_selection()`, reset `self.detail_scroll = 0`, call `self.refresh_audit()`, set `self.mode = InputMode::Navigate`, and set status `"Deleted component {id}"`.
      - `ModalAction::DeleteConnection { from, to }`:
        - Build `candidate_config = self.project.config.clone()` removing the first matching `(c.from == from && c.to == to)` connection.
        - When `self.root.join(ROCKET_DIR).exists()`, persist `save_project_config(&self.root, &candidate_config)`. On `Err(err)`: set `form.error = Some(msg.clone())`, `self.status_message = msg`, re-attach `self.modal = Some(modal)`, keep `self.mode = InputMode::Modal`, leave `self.project.config` unchanged, and return.
        - On success: commit `self.project.config = candidate_config`, clear `self.connect_source_id = None`, call `self.refresh_audit()`, set `self.mode = InputMode::Navigate`, and set status `"Deleted connection {from} -> {to}"`.
  - `src/tui/ui.rs`:
    - Handle `ModalState::ConfirmDelete(form)` in both `match modal` blocks in `render_modal`:
      - For `ConfirmDeleteTarget::Component { id, name, affected_connections }`: display `"  Delete component '{name}' ({id})?"` and when `affected_connections > 0`, a warning line noting that `{affected_connections}` connection(s) will also be removed.
      - For `ConfirmDeleteTarget::Connection { from, to }`: display `"  Delete connection '{from} -> {to}'?"`.
      - Return `form.error.as_deref()` for standard error rendering and use footer hint `"  [Enter/y] Confirm Delete  [Esc/n] Cancel"`.
    - Update `ModalState::Help` under `"  Editing & Canvas"` to document `d / D` (`"    d / D             Delete component / Delete edge"`) while keeping every Help line `<= 70` cols and total Help popup height `<= 22` rows so `80x24` terminals render unclipped with `"[Esc/?/Enter/q] Close"` visible.
  - `tests/e2e.rs`:
    - Add E2E test `e2e_tui_delete_connection_and_component_persists_to_disk` driving `'D'` + `'y'` to delete a connection, `'d'` + `'n'` to cancel component deletion, and `'d'` + `'y'` to delete a component with incident edges, verifying `.rocket/` on disk via `storage::load_project` and verifying `audit::audit_project(&loaded)` reports no `DanglingConnection` findings after each step.

Tests:
  - In `src/tui/modal.rs`: unit tests verifying `Enter`/`'y'` emit `ModalAction::DeleteComponent` / `ModalAction::DeleteConnection`, `'n'`/`Esc` emit `ModalAction::Cancel`, and unrelated keys emit `ModalAction::None`.
  - In `src/tui/app.rs`: unit tests for delete component (including incident connection cleanup and zero `DanglingConnection` audit findings), delete connection (both outgoing and incoming fallback), cancel via `Esc`/`n`, and save-failure rollback keeping modal open with `form.error` and `self.project` unchanged.
  - In `src/tui/ui.rs`: unit tests verifying `ModalState::ConfirmDelete` rendering (component with affected connections + connection target) and `80x24` `ModalState::Help` rendering with both `"Delete component / Delete edge"` and `"[Esc/?/Enter/q] Close"` intact.
  - In `tests/e2e.rs`: `e2e_tui_delete_connection_and_component_persists_to_disk` passing under `cargo test --workspace`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub enum ConfirmDeleteTarget\b' src/tui/modal.rs && grep -qE 'Delete component / Delete edge' src/tui/ui.rs && ! grep -rqi 'nebulous' src/ tests/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 9 Step Blocks

### STEP 9A: Preserve Mode & Connect State on No-Op `d` / `D` Key Presses

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 9A: Fix no-op d and D key handling in src/tui/app.rs so connect_source_id is only cleared when opening a ConfirmDelete modal (matching e/E), and add unit tests.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app.rs
READ_ONLY_REFS:
  - src/tui/app.rs:864-961 (handle_key arms for 'e', 'E', 'd', 'D')
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE "KeyCode::Char\('d'\)" src/tui/app.rs && grep -qE "KeyCode::Char\('D'\)" src/tui/app.rs

[MUTATION_SPEC]
Goal:
  Prevent a no-op `d` or `D` press (when no deletable component or connection exists) from clearing `self.connect_source_id` while `self.mode` remains `InputMode::Connect`.

Contract & Behavior:
  - `src/tui/app.rs` (`App::handle_key`):
    - In `KeyCode::Char('d')`: move `self.connect_source_id = None;` inside the `if let Some(comp) = self.selected_component()` branch right before setting `self.mode = InputMode::Modal`. When no component is selected, leave `self.mode` and `self.connect_source_id` untouched and set status `"No component selected to delete"`.
    - In `KeyCode::Char('D')`: move `self.connect_source_id = None;` inside the `if let Some(conn) = target_conn` branch right before setting `self.mode = InputMode::Modal`. When no component or no incident connection exists, leave `self.mode` and `self.connect_source_id` untouched and set status `"No connection on selected component to delete"`.

Tests:
  - In `src/tui/app.rs`:
    - Add unit test `app_noop_delete_in_connect_mode_preserves_connect_source` verifying:
      1. In `InputMode::Connect` with `connect_source_id = Some("alpha")` and no connections on `"alpha"`, pressing `'D'` keeps `app.mode == InputMode::Connect` and `app.connect_source_id.as_deref() == Some("alpha")`.
      2. With an empty filtered/component list in `InputMode::Connect` and `connect_source_id = Some("alpha")`, pressing `'d'` keeps `app.mode == InputMode::Connect` and `app.connect_source_id.as_deref() == Some("alpha")`.
      3. Pressing `'d'` when a component IS selected clears `connect_source_id` and enters `InputMode::Modal`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 9B: Crate Packaging Metadata, `LICENSE`, and Offline Package Verification

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 9B: Complete Cargo.toml crate packaging metadata and exclusions, add MIT LICENSE file, and verify offline cargo package output.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - LICENSE (NEW)
READ_ONLY_REFS:
  - Cargo.toml:1-26 (current package manifest)
  - README.md:1-35 (package overview)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not modify dependency versions or Cargo.lock.
  - No references to the string "nebulous" (case-insensitive) anywhere in Cargo.toml or LICENSE.

[PRE_GATE]
test -f Cargo.toml && test -f README.md

[MUTATION_SPEC]
Goal:
  Make `rocket-factory` cleanly packageable with `cargo package` by populating required crates.io metadata, adding a root `LICENSE` file, and excluding internal planning/workflow/tracker directories from the packaged tarball.

Contract & Behavior:
  - `LICENSE` (NEW):
    - Add standard MIT License text.
  - `Cargo.toml` (`[package]`):
    - Keep `name = "rocket-factory"`, `version = "0.1.0"`, `edition = "2021"`, and `description`.
    - Add `license = "MIT"`, `readme = "README.md"`, `repository = "https://github.com/TheInfoMoose/Rocket-Factory"`.
    - Add `keywords = ["tui", "architecture", "planning", "ratatui", "cli"]` and `categories = ["command-line-utilities", "development-tools"]`.
    - Add `exclude = [".agents/**", ".github/**", ".orrery/**", ".phased/**", ".rocket/**", ".tracker/**", "scripts/**", "Rocket Factory.md", "STEPPED_IMPLEMENTATION_PLAN.md"]` so internal tracker, orchestration, and plan files are omitted from packaged tarballs.
  - Verification:
    - Confirm `cargo package --list --allow-dirty` includes `Cargo.toml`, `Cargo.lock`, `LICENSE`, `README.md`, `src/`, and `tests/`, and excludes `.tracker/`, `.orrery/`, `.phased/`, `scripts/`, and `STEPPED_IMPLEMENTATION_PLAN.md`.
    - Confirm `cargo package --offline --allow-dirty` succeeds (builds and verifies the packaged crate from the local dependency cache without network access) and remove any generated `target/package/` artifact if desired (it is gitignored under `target/`).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && test -s LICENSE && cargo package --list --allow-dirty | grep -q '^LICENSE$' && cargo package --list --allow-dirty | grep -q '^README.md$' && ! cargo package --list --allow-dirty | grep -qE '^(\.tracker/|\.orrery/|\.phased/|scripts/|STEPPED_IMPLEMENTATION_PLAN\.md)' && cargo package --offline --allow-dirty && ! grep -rqi 'nebulous' Cargo.toml LICENSE

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 9C: GitHub Actions CI Workflow (Format, Clippy, Test, Package)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 9C: Add GitHub Actions CI workflow in .github/workflows/ci.yml enforcing cargo fmt, cargo clippy, cargo test, and cargo package.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/ci.yml (NEW)
READ_ONLY_REFS:
  - Cargo.toml (package metadata and edition)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No references to the string "nebulous" (case-insensitive) anywhere in .github/.
  - No secrets, tokens, or host-specific paths.

[PRE_GATE]
grep -qE '^license\s*=' Cargo.toml && test -s LICENSE

[MUTATION_SPEC]
Goal:
  Automate quality and packaging gates in GitHub Actions so every push and pull request verifies formatting, lints, unit/E2E tests, and crate packaging.

Contract & Behavior:
  - `.github/workflows/ci.yml` (NEW):
    - Name: `CI`.
    - Triggers: `push` (branches `master`, `main`) and `pull_request`.
    - Permissions: `contents: read`.
    - Single `check` job on `ubuntu-latest` with `CARGO_TERM_COLOR: always`:
      1. Checkout (`actions/checkout@v4`).
      2. Install stable Rust toolchain (`dtolnay/rust-toolchain@stable` with `components: rustfmt, clippy`).
      3. Cache Cargo registry/build (`Swatinem/rust-cache@v2`).
      4. `cargo fmt --all -- --check`
      5. `cargo clippy --workspace --all-targets -- -D warnings`
      6. `cargo test --workspace`
      7. `cargo package --locked`

[POST_GATE]
test -s .github/workflows/ci.yml && grep -q 'cargo fmt --all -- --check' .github/workflows/ci.yml && grep -q 'cargo clippy --workspace --all-targets -- -D warnings' .github/workflows/ci.yml && grep -q 'cargo test --workspace' .github/workflows/ci.yml && grep -q 'cargo package --locked' .github/workflows/ci.yml && cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' .github/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 10 Step Blocks

### STEP 10A: Linux Git Build & Install Smoke-Test CI Job

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 10A: Extend .github/workflows/ci.yml with workflow_dispatch and a Linux git build/install smoke-test job verifying release build, cargo install --git, and installed rf CLI execution.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/ci.yml
READ_ONLY_REFS:
  - .github/workflows/ci.yml:1-41 (existing CI workflow)
  - Cargo.toml:1-42 (package metadata and rf binary target)
  - src/cli.rs:10-60 (CLI flags and subcommands)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not weaken or remove any step in the existing `check` job.
  - No references to the string "nebulous" (case-insensitive) anywhere in .github/.
  - No secrets, tokens, or host-specific paths.

[PRE_GATE]
test -s .github/workflows/ci.yml && grep -q 'cargo package --locked' .github/workflows/ci.yml

[MUTATION_SPEC]
Goal:
  Verify on Linux (`ubuntu-latest`) in GitHub Actions that Rocket Factory builds cleanly in release mode from a git checkout, installs via `cargo install --git ... --locked`, and runs core CLI commands cleanly from the installed `rf` binary.

Contract & Behavior:
  - `.github/workflows/ci.yml`:
    - Keep `name: CI`, `permissions: contents: read`, and the existing `check` job intact (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo package --locked`).
    - Under `on:`, preserve `push` (`master`, `main`) and `pull_request`, and add `workflow_dispatch:` for manual runs.
    - Add a second job `linux-git-build` (`name: Linux Git Build & Install`, `runs-on: ubuntu-latest`, `env: CARGO_TERM_COLOR: always`) with steps:
      1. Checkout (`actions/checkout@v4`).
      2. Install Rust toolchain (`dtolnay/rust-toolchain@stable`).
      3. Cache Cargo (`Swatinem/rust-cache@v2`).
      4. Build release binary (`cargo build --release --locked`) and verify `test -x target/release/rf`.
      5. Install from the checked-out git repository into an isolated root:
         `cargo install --git "file://${GITHUB_WORKSPACE}" --rev "$(git rev-parse HEAD)" --locked --root "${RUNNER_TEMP}/rf-install"`
      6. Smoke-test the installed Linux `rf` binary (`RF_BIN="${RUNNER_TEMP}/rf-install/bin/rf"`, `WS="${RUNNER_TEMP}/smoke-ws"`):
         - `"$RF_BIN" --help`
         - `"$RF_BIN" --path "$WS" init --name "smoke-test" --description "Linux CI smoke test"`
         - `"$RF_BIN" --path "$WS" audit --strict`
         - `"$RF_BIN" --path "$WS" export --format json`
         - `"$RF_BIN" --path "$WS" export --format roadmap`

[POST_GATE]
test -s .github/workflows/ci.yml && grep -q 'workflow_dispatch:' .github/workflows/ci.yml && grep -q 'linux-git-build:' .github/workflows/ci.yml && grep -q 'cargo build --release --locked' .github/workflows/ci.yml && grep -q 'cargo install --git' .github/workflows/ci.yml && grep -q 'audit --strict' .github/workflows/ci.yml && grep -q 'cargo fmt --all -- --check' .github/workflows/ci.yml && grep -q 'cargo clippy --workspace --all-targets -- -D warnings' .github/workflows/ci.yml && grep -q 'cargo test --workspace' .github/workflows/ci.yml && grep -q 'cargo package --locked' .github/workflows/ci.yml && cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' .github/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 10B: Fix Install & Quick Start Instructions in `README.md`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 10B: Fix the Prerequisites, Installation, and Quickstart sections in README.md so Linux/Unix users can install from Git or source and initialize/launch Rocket Factory without missing steps.

[SCOPE_LOCK]
ALLOWED_FILES:
  - README.md
READ_ONLY_REFS:
  - README.md:1-60 (current Overview & Quickstart and CLI Reference)
  - Cargo.toml:1-30 (repository URL, crate name, rf binary name)
  - src/cli.rs:10-88 (exact CLI flags and init command behavior)
  - src/storage.rs:107-136 (init_workspace auto-creation of target directory)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not alter CLI Reference, TUI Keyboard Reference, Workspace Layout, RON Themes, or External Adapters sections except where needed for heading/link consistency.
  - No references to the string "nebulous" (case-insensitive) anywhere in README.md.
  - No real user credentials, hostnames, IPs, or local machine paths.

[PRE_GATE]
test -s README.md && grep -q '## Overview & Quickstart' README.md

[MUTATION_SPEC]
Goal:
  Replace the incomplete `Overview & Quickstart` section in `README.md` with accurate, self-contained Prerequisites, Installation (direct Git install and clone-from-source paths), PATH verification, and Quickstart instructions that match the actual `rf` binary behavior.

Contract & Behavior:
  - `README.md` (`## Overview & Quickstart` / `## Installation` / `## Quick Start` at top of file, above `## CLI Reference`):
    - **Prerequisites**: state that Rust (stable toolchain via `rustup`) and `git` are required.
    - **Install directly from Git (recommended)**:
      ```bash
      cargo install --git https://github.com/TheInfoMoose/Rocket-Factory.git --locked
      ```
    - **Build and install from a local clone**:
      ```bash
      git clone https://github.com/TheInfoMoose/Rocket-Factory.git
      cd Rocket-Factory

      # Install `rf` into ~/.cargo/bin
      cargo install --path . --locked

      # Or build the release binary without installing (target/release/rf)
      cargo build --release --locked
      ```
    - **Verify installation & PATH**: note that `cargo install` places `rf` in `~/.cargo/bin` (ensure `$HOME/.cargo/bin` is on `PATH`) and show `rf --help` to confirm the binary is available.
    - **Quick Start** (clear, sequential steps):
      1. Initialize a workspace (`rf --path ./my-project init --name "my-project" --description "Service architecture blueprint"` — noting `./my-project/.rocket/` is created automatically — or `rf init --name "my-project"` inside an existing project directory).
      2. Launch the TUI (`rf --path ./my-project`, or `rf` inside the workspace directory), noting that `rf` requires an initialized `.rocket/` workspace (`rf init` must be run first).
      3. Briefly note first interactive keys (`n` to add a component, `?` for keyboard help, `q` to quit) and optional CLI verification (`rf --path ./my-project audit`).
    - Preserve all existing sections from `## CLI Reference` through the end of `README.md` intact.

[POST_GATE]
test -s README.md && grep -q 'cargo install --git https://github.com/TheInfoMoose/Rocket-Factory.git --locked' README.md && grep -q 'git clone https://github.com/TheInfoMoose/Rocket-Factory.git' README.md && grep -q 'cargo install --path . --locked' README.md && grep -q 'cargo build --release --locked' README.md && grep -q 'rf --help' README.md && grep -q '## CLI Reference' README.md && cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' README.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 11 Step Blocks

### STEP 11A: Modular Component Hierarchy (`parent_id`), `EdgeKind::Contains` & Lightweight Archetypes

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 11A: Extend the domain model with optional parent_id and EdgeKind::Contains, replace rigid upfront archetypes with lightweight mutable prototyping archetypes (retaining legacy TOML compatibility), and update existing struct literals and helpers to compile cleanly.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/model.rs
  - src/archetype.rs
  - src/export.rs
  - src/tui/modal.rs
  - src/tui/canvas.rs
  - src/storage.rs
  - src/audit.rs
  - src/adapter.rs
  - src/cli.rs
  - src/tui/app.rs
  - src/tui/terminal.rs
  - src/tui/ui.rs
  - tests/e2e.rs
READ_ONLY_REFS:
  - src/model.rs:1-130 (ComponentKind, EdgeKind, Component, Project)
  - src/archetype.rs:1-164 (ARCHETYPES, archetype_for, scaffold_component)
  - src/export.rs:25-45 (map_component_type)
  - src/tui/modal.rs:1-25 (EDGE_KINDS, edge_kind_label)
  - src/tui/canvas.rs:400-420 (edge_kind_tag)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change TUI keybindings, layout proportions, zoom, or modal flows in this step (only add `parent_id: None` to existing `Component { ... }` test literals in storage/audit/adapter/cli/app/terminal/ui).
  - Do not break deserialization of existing `.rocket/components/*.toml` files using legacy `ComponentKind` values (`ui_view`, `data_stream`, `service_core`, `cli_tool`, `storage`, `custom`) or omitting `parent_id`.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub struct Component\b' src/model.rs && grep -qE 'pub const ARCHETYPES:' src/archetype.rs

[MUTATION_SPEC]
Goal:
  Support modular parent/child component hierarchies stored uniformly as `.rocket/components/<id>.toml` and shift archetypes from rigid upfront templates to lightweight prototyping defaults that remain backwards-compatible with legacy TOML files.

Contract & Behavior:
  1. `src/model.rs`:
     - Extend `ComponentKind` with broad prototyping variants `#[default] Concept`, `Interface`, `Logic`, `Data`, `Integration`, while preserving `UiView`, `DataStream`, `ServiceCore`, `CliTool`, `Storage`, and `Custom` for backwards-compatible TOML deserialization and existing tests.
     - Extend `EdgeKind` with `Contains` (`#[serde(rename_all = "snake_case")]` -> `"contains"`).
     - Add `#[serde(default)] pub parent_id: Option<String>` to `Component`.
     - Add helper `impl Project { pub fn sub_components(&self, parent_id: &str) -> Vec<&Component> }` returning all components whose `parent_id.as_deref() == Some(parent_id)`.
     - Add unit tests verifying TOML roundtrip with `parent_id = Some("parent_a")` and backwards-compatible deserialization of TOML omitting `parent_id` (defaults to `None`) and using legacy `ComponentKind` strings.
  2. `src/archetype.rs`:
     - Replace `ARCHETYPES` with 6 lightweight, broad prototyping archetypes in order:
       1. `ComponentKind::Concept` (`label: "Concept"`, `summary: ""`, `default_tags: &[]`, `starter_features: &[]`, `markdown_template: "## Notes\n\n"`) — index 0 so new components default to a blank/minimal concept.
       2. `ComponentKind::Interface` (`label: "Interface"`, concise summary, `default_tags: &["interface"]`, `starter_features: &[]`, lightweight markdown template).
       3. `ComponentKind::Logic` (`label: "Logic"`, concise summary, `default_tags: &["logic"]`, `starter_features: &[]`, lightweight markdown template).
       4. `ComponentKind::Data` (`label: "Data"`, concise summary, `default_tags: &["data"]`, `starter_features: &[]`, lightweight markdown template).
       5. `ComponentKind::Integration` (`label: "Integration"`, concise summary, `default_tags: &["integration"]`, `starter_features: &[]`, lightweight markdown template).
       6. `ComponentKind::Custom` (`label: "Custom"`, concise summary, `default_tags: &[]`, `starter_features: &[]`, lightweight markdown template).
     - Update `archetype_for(kind)` to map all 6 broad variants directly and map legacy variants to their broad counterparts (`UiView | CliTool => Interface`, `ServiceCore => Logic`, `DataStream | Storage => Data`).
     - Update `scaffold_component` to set `parent_id: None`, and add `pub fn scaffold_sub_component(id: &str, name: &str, kind: ComponentKind, position: GridPos, parent_id: &str) -> Component`.
     - Update `src/archetype.rs` unit tests to cover all `ComponentKind` variants (broad + legacy), verify `Concept` scaffolds with empty features/tags/description, and verify `scaffold_sub_component` sets `parent_id`.
  3. `src/export.rs`, `src/tui/modal.rs`, `src/tui/canvas.rs`:
     - `src/export.rs`: update `map_component_type` for `Concept`, `Interface`, `Logic`, `Data`, `Integration` (preserving existing mappings for legacy variants).
     - `src/tui/modal.rs`: add `EdgeKind::Contains` to `EDGE_KINDS` and `edge_kind_label` (`"contains"`). Update any test that asserts `NewComponentForm` archetype cycling (index 0 is now `Concept`, index 1 is `Interface`).
     - `src/tui/canvas.rs`: add `EdgeKind::Contains => "sub"` to `edge_kind_tag`.
  4. Mechanical literal & test fixture updates:
     - Add `parent_id: None` to all existing `Component { ... }` struct literals in `src/storage.rs`, `src/audit.rs`, `src/adapter.rs`, `src/cli.rs`, `src/tui/app.rs`, `src/tui/terminal.rs`, `src/tui/modal.rs`, `src/tui/canvas.rs`, and `src/tui/ui.rs` (and update `src/tui/app.rs` test asserting new-component default/cycled archetype if it previously expected `DataStream`).
     - In `src/cli.rs` and `tests/e2e.rs`, update tests that previously relied on `scaffold_component` populating non-empty `starter_features` (e.g., `cli_init_and_export_roadmap`, `cli_push_sends_unpushed_features_to_all_active_adapters`, and `tests/e2e.rs` push/reconcile/roadmap tests) to push explicit `FeatureItem` entries onto the scaffolded components.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub parent_id: Option<String>' src/model.rs && grep -qE '\bContains\b' src/model.rs && grep -qE '\bConcept\b' src/model.rs && grep -qE 'pub fn scaffold_sub_component\b' src/archetype.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 11B: Editable Archetype, Sub-Component Modal & Human-Readable Edge Preview

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 11B: Extend NewComponentForm for optional parent_id (sub-component creation), add mutable Archetype and Add Sub-component fields to EditComponentForm, and render human-readable edge direction previews in EditConnection modal.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/modal.rs
  - src/tui/ui.rs
  - src/tui/app.rs
READ_ONLY_REFS:
  - src/archetype.rs:1-120 (ARCHETYPES, archetype_for)
  - src/model.rs:1-95 (ComponentKind, EdgeKind, Component)
  - src/tui/modal.rs:1-545 (forms, ModalState, ModalAction, handlers)
  - src/tui/ui.rs:290-400 (render_modal for NewComponent, EditComponent, EditConnection)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - In `src/tui/app.rs`, ONLY update the `ModalAction::CreateComponent` / `ModalAction::UpdateComponent` destructuring arms so the crate compiles cleanly; full expand/collapse, collision shifting, and sub-component ingestion logic belongs in STEP 11C.
  - Do not alter footer rendering, Help modal rows, or canvas zoom in this step.
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub parent_id: Option<String>' src/model.rs && grep -qE 'pub fn scaffold_sub_component\b' src/archetype.rs

[MUTATION_SPEC]
Goal:
  Allow users to create sub-components via modal, change a component's archetype later in Edit Component, add a sub-component directly from Edit Component, and see an unambiguous human-readable relationship preview in Edit Connection.

Contract & Behavior:
  1. `src/tui/modal.rs`:
     - Add `pub fn edge_relationship_preview(from: &str, to: &str, kind: EdgeKind) -> String`:
       - `DependsOn` -> `"{from} depends on {to}"`
       - `DataFlow` -> `"{from} sends data to {to}"`
       - `Renders` -> `"{from} renders {to}"`
       - `Invokes` -> `"{from} invokes {to}"`
       - `Contains` -> `"{from} contains {to} (sub-component)"`
       - `Custom` -> `"{from} -> {to}"`
     - `NewComponentForm`: add `pub parent_id: Option<String>`.
       - Add constructor `ModalState::new_sub_component(parent_id: impl Into<String>) -> Self`.
       - `ModalState::title(&self)` returns `"New Sub-Component"` when `NewComponentForm.parent_id.is_some()`, otherwise `"New Component"`.
       - `ModalAction::CreateComponent` includes `parent_id: Option<String>`.
     - `EditComponentForm`:
       - Add `pub archetype_index: usize` (initialized from `ARCHETYPES` matching `archetype_for(comp.kind).kind`, defaulting to 0) and `pub new_sub_component: String`.
       - Field order (`FIELD_COUNT = 7`): `0: Name`, `1: Archetype` (`←`/`→` cycles `ARCHETYPES`), `2: Description`, `3: Path`, `4: Tags`, `5: Add Feature`, `6: Add Sub-component`.
       - `ModalAction::UpdateComponent` includes `kind: ComponentKind` and `add_sub_component: Option<String>`.
     - Unit tests in `src/tui/modal.rs`:
       - Verify `new_sub_component` sets title `"New Sub-Component"` and emits `parent_id: Some(...)`.
       - Verify `EditComponentForm` cycles archetype with `←`/`→`, preserves existing fields, and parses optional `add_sub_component`.
       - Verify `edge_relationship_preview` for all `EdgeKind` variants including `DependsOn` and `Contains`.
  2. `src/tui/ui.rs`:
     - In `render_modal`:
       - `NewComponent`: if `form.parent_id` is `Some(pid)`, render a muted `  Parent: {pid}` header line above `ID`.
       - `EditComponent`: render `Archetype: < label >` (field 1) and `Add Sub-component` (field 6) with active-row highlighting.
       - `EditConnection`: render `  Edge: {}` using `edge_relationship_preview(&form.from, &form.to, form.selected_kind())`.
     - Add/update UI modal rendering tests in `src/tui/ui.rs` to verify `EditComponent` renders `Archetype:` and `Add Sub-component:` and `EditConnection` renders `depends on`.
  3. `src/tui/app.rs`:
     - Update `ModalAction::CreateComponent { id, name, kind, parent_id }` and `ModalAction::UpdateComponent { component_id, name, kind, description, relative_path, tags, add_feature, add_sub_component }` pattern matches so `cargo test --workspace` compiles and passes (applying `candidate.kind = kind` without touching `description`, `features`, or `markdown_body`).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn new_sub_component\b' src/tui/modal.rs && grep -qE 'pub fn edge_relationship_preview\b' src/tui/modal.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 11C: Expand/Collapse, Proximity Placement, Collision Shifting, Sub-Component Ingestion & Connect Prompt Clarity

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 11C: Implement sub-component expand/collapse, proximity auto-placement with collision shifting, sub-component creation/ingestion (via `a`, Edit Component, and `EdgeKind::Contains`), parent deletion detachment, and explicit `<A> depends on <target>` connect prompts in src/tui/app.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app.rs
READ_ONLY_REFS:
  - src/model.rs:1-140 (Component, EdgeKind::Contains, GridPos, Project::sub_components)
  - src/archetype.rs:90-140 (scaffold_component, scaffold_sub_component)
  - src/tui/modal.rs:150-240 (ModalState::new_sub_component, ModalAction)
  - src/tui/app.rs:250-1040 (App state, visibility, move, connect, modal apply, handle_key)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not alter footer/canvas rendering or zoom levels (handled in STEP 11D and Phase 12).
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub fn new_sub_component\b' src/tui/modal.rs && grep -qE 'pub fn scaffold_sub_component\b' src/archetype.rs

[MUTATION_SPEC]
Goal:
  Enable modular sub-component workflows on the single snap grid: expanding/collapsing parents without ever overwriting/obscuring another card, creating sub-components via `a` or Edit Component, ingesting/detaching existing cards via `EdgeKind::Contains`, and clarifying Connect mode direction.

Contract & Behavior:
  1. Expand/collapse state & hierarchical visibility:
     - Add `pub expanded_components: std::collections::HashSet<String>` to `App` (initially empty).
     - Add helper `pub fn has_sub_components(&self, component_id: &str) -> bool` and `pub fn is_expanded(&self, component_id: &str) -> bool`.
     - Update `visible_component_indices(&self) -> Vec<usize>`:
       - Include top-level components (`parent_id.is_none()`), and immediately after each expanded parent, recursively include its visible children (preserving `ListFilter::GapsOnly` filtering; if a component's parent is missing/dangling, treat it as top-level so no card is silently lost).
     - Add `pub fn toggle_expand_selected(&mut self)`:
       - If the selected component has sub-components, toggle its ID in `expanded_components`.
       - When expanding: for each newly revealed child, if its `position` collides with any OTHER currently visible card, shift the colliding card (preferring right, then down, expanding `project.config.grid` bounds if necessary so shifting never fails) and persist moved cards when `.rocket/` exists. Update `status_message` to indicate expanded/collapsed state.
     - Bind `KeyCode::Char(' ')` and `KeyCode::Enter` (when `self.mode == InputMode::Navigate`) to `self.toggle_expand_selected()` (preserving `KeyCode::Enter if self.mode == InputMode::Connect => self.confirm_connect()`).
  2. Proximity auto-placement & collision-free helper:
     - Add `fn find_proximity_grid_pos(&self, anchor: GridPos) -> GridPos`: searches cells in increasing Manhattan distance around `anchor` (preferring right/below `anchor` first, e.g., `(col+1, row)`, `(col, row+1)`, `(col+1, row+1)`, etc.), returning the first cell not occupied by any currently visible component (expanding `grid.cols`/`grid.rows` if needed).
     - Add `fn resolve_visible_collisions_for(&mut self, protected_id: &str)`: if any other visible component shares the same `position` as `protected_id`, shift that colliding component to the nearest unoccupied cell via `find_proximity_grid_pos` and persist it if `.rocket/` exists.
  3. Sub-component creation (`a` key & Edit Component `add_sub_component`):
     - Bind `KeyCode::Char('a')` in `Navigate` mode: if a component is selected, open `ModalState::new_sub_component(selected.id)` with `self.mode = InputMode::Modal`.
     - In `ModalAction::CreateComponent { id, name, kind, parent_id }`:
       - When `parent_id` is `Some(pid)`: place the new sub-component near its parent using `find_proximity_grid_pos(parent.position)`, build it via `scaffold_sub_component`, auto-insert `pid` into `expanded_components`, and resolve any collision.
       - When `parent_id` is `None`: place at `first_unoccupied_grid_pos` (or expand grid if full) and build via `scaffold_component`.
     - In `ModalAction::UpdateComponent`:
       - Apply `candidate.kind = kind` WITHOUT overwriting `description`, `features`, or `markdown_body`.
       - If `add_sub_component` is `Some(sub_name)`: derive a valid unique snake_case ID from `sub_name` (falling back to `{component_id}_sub_{n}` if slug is empty/invalid), create a `Concept` sub-component with `parent_id = Some(component_id)` placed near the parent, persist it, and report creation in `status_message` (leaving it ready to appear when the parent is expanded, or visible immediately if already expanded).
  4. Connection-driven sub-component ingestion (`EdgeKind::Contains`):
     - In `ModalAction::UpdateConnection { from, to, kind, label }`:
       - When `kind == EdgeKind::Contains`: reject cycles (do not allow `from` to be a descendant of `to`), set `to.parent_id = Some(from.clone())`, persist `to`, and if `from` is expanded ensure no grid collision.
       - When changing an existing `EdgeKind::Contains` edge to another `EdgeKind`: if `to.parent_id.as_deref() == Some(from.as_str())`, detach by setting `to.parent_id = None` and persist `to`.
  5. Safe parent deletion:
     - In `ModalAction::DeleteComponent { id }`: detach any children whose `parent_id.as_deref() == Some(id.as_str())` by setting `parent_id = None` (and persisting updated children when `.rocket/` exists) and remove `id` from `expanded_components`.
  6. Connect Component (`c`) prompt clarity:
     - Update the `KeyCode::Char('c')` status message to:
       `format!("Connect: select dependency for {name} ({name} depends on <target>), Enter to confirm")`
     - Update `confirm_connect` creation message to:
       `format!("Connected: {source_id} depends on {target_id}")`
  7. Unit tests in `src/tui/app.rs`:
     - `sub_component_expand_collapse_hides_and_shows_children`
     - `expand_shifts_colliding_card_without_overwriting`
     - `edit_component_changes_archetype_without_clobbering_and_adds_sub_component`
     - `edit_connection_contains_ingests_and_detaches_sub_component`
     - `delete_parent_detaches_sub_components`
     - `connect_prompt_states_dependency_direction`

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub expanded_components:' src/tui/app.rs && grep -qE 'pub fn toggle_expand_selected\b' src/tui/app.rs && grep -q 'depends on <target>' src/tui/app.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 11D: Render Sub-Component Indicators in List, Canvas & Component Details

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 11D: Render expand/collapse indicators and hierarchy indentation in Component List, sub-component badges on parent canvas cards, and Parent/Archetype/Sub-components sections in Component Details.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/ui.rs
  - src/tui/canvas.rs
READ_ONLY_REFS:
  - src/archetype.rs:70-100 (archetype_for)
  - src/model.rs:75-135 (Component::parent_id, Project::sub_components)
  - src/tui/app.rs:250-340 (visible_component_indices, has_sub_components, is_expanded)
  - src/tui/ui.rs:84-262 (render_component_list, render_detail_panel)
  - src/tui/canvas.rs:525-570 (card rendering)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change canvas zoom levels, column widths, footer mnemonic styling, or Help modal rows (those belong to Phase 12).
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub expanded_components:' src/tui/app.rs && grep -qE 'pub fn toggle_expand_selected\b' src/tui/app.rs

[MUTATION_SPEC]
Goal:
  Make parent/sub-component structure immediately legible across all three TUI columns: Component List, Snap Grid Canvas, and Component Details.

Contract & Behavior:
  1. `src/tui/ui.rs` — `render_component_list`:
     - For components with `parent_id.is_some()`, indent the list row with `"  └─ "` (depth-aware if nested).
     - For components that have sub-components (`app.has_sub_components(&comp.id)`), prefix with `"▾ "` when expanded or `"▸ "` when collapsed.
  2. `src/tui/ui.rs` — `render_detail_panel`:
     - Display `Archetype: {}` using `archetype_for(comp.kind).label` (instead of raw `{:?}` only).
     - If `comp.parent_id` is `Some(pid)`, render a `Parent: {pid}` metadata line.
     - Add a `Sub-components:` section listing each child from `app.project.sub_components(&comp.id)` (showing child name, id, and whether the parent is currently `[expanded]` or `[collapsed]`, or `(none)` when empty).
  3. `src/tui/canvas.rs` — `render_canvas`:
     - On parent cards that have `N > 0` sub-components, append a compact indicator on line 1 or line 2: `[+{N}]` when collapsed or `[-{N}]` when expanded, and display the human-readable archetype label (`archetype_for(comp.kind).label`) on line 2 instead of raw debug enum formatting.
  4. Tests in `src/tui/ui.rs` and `src/tui/canvas.rs`:
     - Verify `render_component_list` shows `▸` when collapsed, and `▾` + indented child when expanded.
     - Verify `render_detail_panel` displays `Parent:`, `Archetype:`, and `Sub-components:`.
     - Verify `render_canvas` displays `[+1]` when collapsed and `[-1]` when expanded.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'Sub-components:' src/tui/ui.rs && grep -q 'archetype_for' src/tui/canvas.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 12 Step Blocks

### STEP 12A: Widened Snap Grid, Zoom Levels (`Compact`/`Normal`/`Expanded`), Capacity Sizing & Top-Center Start

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 12A: Widen the middle Snap Grid column via capped sidebars, add explicit ZoomLevel presets (Compact/Normal/Expanded defaulting to Compact with >=4x4 capacity on >=114x26 terminals), bind `+`/`=` and `-`, compute an effective scrollable grid floor without mutating project.config during render, and start new top-level placement at top-center.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/canvas.rs
  - src/tui/app.rs
  - src/tui/ui.rs
READ_ONLY_REFS:
  - src/tui/canvas.rs:15-90 (card sizing constants, CanvasViewport, card_rect, visible_grid_capacity, ensure_visible)
  - src/tui/canvas.rs:418-589 (render_canvas)
  - src/tui/canvas.rs:595-900 (existing canvas tests assuming Normal 22x5 geometry)
  - src/tui/ui.rs:18-52 (render three-column layout)
  - src/tui/app.rs:58-105 (App struct and App::new)
  - src/tui/app.rs:495-560 (move_selected_card grid bounds)
  - src/tui/app.rs:632-648 (first_unoccupied_grid_pos)
  - src/tui/app.rs:895-960 (ModalAction::CreateComponent grid expansion and persistence)
  - src/tui/app.rs:1356-1565 (handle_key)
  - src/tui/app.rs:1860-1885 (create-component test asserting position)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not modify the `?` Keyboard Help modal rows or the footer mnemonic styling in this step (those belong to STEP 12B).
  - Do not modify `README.md` or `tests/e2e.rs` in this step.
  - Do not mutate `app.project.config.grid` inside `render()` (keep config persistence strictly tied to explicit mutations).
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub struct CanvasViewport\b' src/tui/canvas.rs && grep -q 'Sub-components:' src/tui/ui.rs

[MUTATION_SPEC]
Goal:
  Give the Snap Grid canvas primary screen real estate (~60%+ on standard/wide terminals via capped sidebars), introduce three explicit zoom levels (`Compact` / `Normal` / `Expanded`, defaulting to `Compact` so at least 4 cards wide × 4 cards high fit on terminals `>= 114x26`), bind `+`/`=` and `-` to zoom, compute an effective scrollable grid floor without mutating saved config during render, and place new top-level components starting from top-center.

Contract & Behavior:
  1. `src/tui/canvas.rs`:
     - Define `#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub enum ZoomLevel { #[default] Compact, Normal, Expanded }` with methods:
       - `pub fn zoom_in(self) -> Self` (`Compact -> Normal -> Expanded -> Expanded`)
       - `pub fn zoom_out(self) -> Self` (`Expanded -> Normal -> Compact -> Compact`)
       - `pub fn label(self) -> &'static str` (`"Compact"`, `"Normal"`, `"Expanded"`)
       - `pub fn metrics(self) -> CardMetrics` returning `pub struct CardMetrics { pub card_width: u16, pub card_height: u16, pub gutter_x: u16, pub gutter_y: u16 }` with `pub fn stride_x(self) -> u16` and `pub fn stride_y(self) -> u16`:
         - `Compact`: `card_width: 14, card_height: 4, gutter_x: 2, gutter_y: 1` (stride `16x5` — fits >=4×4 cards when canvas inner area is `>= 63x20`, i.e., terminal `>= 114x26`; renders 2 interior lines: line 1 `{glyph} {name}` + optional `[+N]`/`[-N]` badge, line 2 `Tasks {complete}/{total}`)
         - `Normal`: `card_width: 22, card_height: 5, gutter_x: 4, gutter_y: 2` (stride `26x7` — matches existing `CARD_WIDTH`/`CARD_HEIGHT`/`GUTTER_X`/`GUTTER_Y`; renders 3 interior lines: name + badge, `Tasks {c}/{t} [{archetype}]`, description)
         - `Expanded`: `card_width: 30, card_height: 7, gutter_x: 4, gutter_y: 2` (stride `34x9` — renders up to 5 interior lines: name + badge, `Tasks {c}/{t} [{archetype}]`, description, tags summary, features/sub-components count)
     - Add `pub zoom: ZoomLevel` to `CanvasViewport` (`Default` yields `scroll_col: 0, scroll_row: 0, zoom: ZoomLevel::Compact`).
     - Update `card_rect(inner: Rect, viewport: CanvasViewport, pos: GridPos) -> Option<Rect>` to use `viewport.zoom.metrics()`, WITH a narrow-canvas fallback: if `rel_col == 0 && rel_row == 0` and `inner.width >= 4 && inner.height >= 3` when `inner` is narrower/shorter than `metrics.card_width + 1` or `metrics.card_height + 1` (e.g. `Expanded` on a 60-col terminal), clamp the top-left visible card's width/height to fit inside `inner` so at least the selected/visible cell renders instead of drawing zero cards.
     - Add `pub fn visible_grid_capacity_for(inner: Rect, zoom: ZoomLevel) -> (u16, u16)` using `zoom.metrics()`. Keep `pub fn visible_grid_capacity(inner: Rect) -> (u16, u16)` delegating to `visible_grid_capacity_for(inner, ZoomLevel::Normal)` for backwards compatibility, and REQUIRE `ensure_visible(inner, &mut viewport, pos)` to call `visible_grid_capacity_for(inner, viewport.zoom)` (never Normal-only).
     - In `render_canvas`:
       - Compute `let grid = app.effective_grid();` and render the title as `format!(" Snap Grid ({}x{}) [{}] ", grid.cols, grid.rows, viewport.zoom.label())`.
       - In `ZoomLevel::Compact`, suppress edge text labels (pass `None` as label to `route_orthogonal_edge` while still drawing orthogonal edge lines and arrowheads `▶`/`◀`/`▼`/`▲`) so the 2-column gutter never clips `"dep"` to `"d…"` between adjacent cards. Render edge labels as before in `Normal` and `Expanded`.
       - Render card interior lines according to `viewport.zoom` (`Compact`: 2 lines, `Normal`: 3 lines, `Expanded`: 5 lines; gracefully clamp to available interior height when narrow-canvas fallback shrinks a card).
     - Existing tests in `src/tui/canvas.rs`: update `card_rect_projects_grid_positions_and_culls_offscreen` (`canvas.rs:602`), `render_canvas_buffer` (`canvas.rs:739`), and the `card_rect` helper calls at `canvas.rs:765, 782, 801, 840, 842` to use `CanvasViewport { zoom: ZoomLevel::Normal, ..Default::default() }` so all Normal-zoom geometry, label, and `[Logic]` badge tests continue verifying `Normal` zoom.
     - Add new unit tests in `src/tui/canvas.rs`:
       - `zoom_level_transitions_and_compact_4x4_capacity`: verifies `zoom_in`/`zoom_out` clamping, `Compact` fitting >=4×4 in `63x20`, `Compact` suppressing edge labels while preserving arrowheads, `Expanded` rendering extra metadata lines, and narrow-canvas fallback rendering a card even when `inner` is narrower than `Expanded` width.
  2. `src/tui/ui.rs`:
     - Add `pub fn column_layout(area: Rect) -> [Rect; 3]` replacing the fixed `24% / 48% / 28%` split:
       - Left sidebar width: `((u32::from(area.width) * 19 / 100) as u16).clamp(14, 22).min(area.width / 3)`
       - Right sidebar width: `((u32::from(area.width) * 25 / 100) as u16).clamp(18, 30).min(area.width / 3)`
       - Middle Snap Grid column: `Constraint::Min(0)` (receives all remaining width — ~57% at 120 cols, >=60% at 130+ cols, ~68% at 160 cols, ~74% at 200 cols).
     - In `render(frame, app)`:
       - Use `column_layout(chunks[1])`.
       - Compute `let (vis_cols, vis_rows) = visible_grid_capacity_for(canvas_inner, app.viewport.zoom);` and store `app.last_canvas_capacity = Some((vis_cols, vis_rows));` WITHOUT mutating `app.project.config.grid`.
     - Add unit test in `src/tui/ui.rs`:
       - `column_layout_widens_canvas_and_renders_4x4_compact_grid`: verifies `column_layout` gives middle column >=60% on a `140x40` terminal and `Compact` default renders a 4×4 grid of cards cleanly inside the canvas rect.
  3. `src/tui/app.rs`:
     - Add `pub last_canvas_capacity: Option<(u16, u16)>` to `App` (initialized to `None` in `App::new`).
     - Add `pub fn effective_grid(&self) -> GridConfig`: returns `GridConfig { cols: self.project.config.grid.cols.max(vis_cols), rows: self.project.config.grid.rows.max(vis_rows) }` where `(vis_cols, vis_rows) = self.last_canvas_capacity.unwrap_or((0, 0))`.
     - Add `pub fn zoom_in(&mut self)` and `pub fn zoom_out(&mut self)` updating `self.viewport.zoom` and setting `self.status_message = format!("Zoom: {}", self.viewport.zoom.label())`.
     - Bind `KeyCode::Char('+') | KeyCode::Char('=') => self.zoom_in()` and `KeyCode::Char('-') => self.zoom_out()` in `handle_key` (when no modal is open).
     - Update `first_unoccupied_grid_pos(&self) -> Option<GridPos>` to scan `effective_grid()` from **top-center outward** on each row (`row` in `0..grid.rows`, starting at `center_col = (span.saturating_sub(1)) / 2` where `span = self.last_canvas_capacity.map_or(grid.cols, |(c, _)| c.min(grid.cols)).max(1)`, alternating `center`, `center + 1`, `center - 1`, `center + 2`, `center - 2`, ... across `0..grid.cols`) so the first new top-level component lands at top-center while still returning `None` when the effective grid is completely full.
     - In `ModalAction::CreateComponent` (top-level branch) and `move_selected_card`: use `effective_grid()` as the movement/placement bounds, and whenever a created or moved card lands at `pos.col >= self.project.config.grid.cols` or `pos.row >= self.project.config.grid.rows`, expand `project.config.grid` to include `pos` and persist via `save_project_config` (when `.rocket/` exists) so saved configs stay consistent across reloads.
     - Update existing test in `src/tui/app.rs` (`app.rs:1877`): update expected position of the newly created `telemetry_bus` from `GridPos { col: 1, row: 0 }` to `GridPos { col: 3, row: 0 }` (top-center of the default 8-col grid).
     - Add unit tests in `src/tui/app.rs`:
       - `zoom_keys_cycle_between_compact_normal_and_expanded` (`+`, `=`, `-` clamping at bounds)
       - `first_unoccupied_grid_pos_starts_top_center` (verifies empty grid places first card at `row = 0` near center col, not `(0, 0)`, returns `None` on a full `1x1` grid, and persists `project.config.grid` expansion when a card lands in a floored cell outside saved `grid`).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub enum ZoomLevel\b' src/tui/canvas.rs && grep -qE 'pub fn visible_grid_capacity_for\b' src/tui/canvas.rs && grep -qE 'pub fn effective_grid\b' src/tui/app.rs && grep -qE 'pub fn zoom_in\b' src/tui/app.rs && grep -q "KeyCode::Char('+')" src/tui/app.rs && grep -q "KeyCode::Char('-')" src/tui/app.rs && grep -qE 'pub fn column_layout\b' src/tui/ui.rs && grep -q 'fn zoom_level_transitions_and_compact_4x4_capacity' src/tui/canvas.rs && grep -q 'fn column_layout_widens_canvas_and_renders_4x4_compact_grid' src/tui/ui.rs && grep -q 'fn zoom_keys_cycle_between_compact_normal_and_expanded' src/tui/app.rs && grep -q 'fn first_unoccupied_grid_pos_starts_top_center' src/tui/app.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 12B: Per-Action Keyboard Help Modal & Underlined-Key Mnemonic Footer

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 12B: Separate every distinct action onto its own row in the `?` Keyboard Help modal (fitting 80x24 without wrapping or clipping) and replace bracketed footer hints with real-case underlined-key mnemonic labels with 80-column priority in src/tui/ui.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/ui.rs
READ_ONLY_REFS:
  - src/tui/ui.rs:339-645 (render_footer, render_modal, ModalState::Help)
  - src/tui/ui.rs:730-895 (existing UI tests for footer and Help modal)
  - src/tui/app.rs:1356-1565 (active keybindings, case sensitivity, Enter-to-connect, Ctrl+C)
  - tests/e2e.rs:423-434 (help overlay assertions)
  - tests/e2e.rs:581-595 (80x24 help overlay close hint assertion)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change keybinding behavior in `src/tui/app.rs` or `src/tui/modal.rs`.
  - Do not break `tests/e2e.rs` assertions (`Keyboard Help`, `Tab / Shift+Tab`, `Switch RON theme`, `Pull status from active adapters`, `[Esc/?/Enter/q] Close` at `80x24`).
  - No references to the string "nebulous" (case-insensitive) anywhere in src/.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
grep -qE 'pub fn column_layout\b' src/tui/ui.rs

[MUTATION_SPEC]
Goal:
  Eliminate crammed multi-action keybinding rows in the `?` Help overlay and replace noisy bracketed footer hints (`[n/e/E] Edit`, `[v] Edit MD`) with accurate, real-case underlined-key mnemonic labels that degrade gracefully on 80-column terminals.

Contract & Behavior:
  1. `src/tui/ui.rs` — `render_footer`:
     - Replace the bracketed `[key] Label` string with a `Line` composed of styled `Span`s where each hotkey uses `Modifier::UNDERLINED` (in accent/foreground color) and is rendered in its **exact case-sensitive key**:
       - Core priority group (always fits inside 80 columns, ~65 chars total):
         `Tab focus` (`Tab` underlined), `new` (`n` underlined), `edit` (`e` underlined), `move` (`m` underlined), `conn` (`c` underlined), `filter` (`f` underlined), `+/- zoom` (`+/-` underlined), `? help` (`?` underlined), `quit` (`q` underlined).
       - Extended group (appended in order while each item fits within `area.width`, all visible at 120+ cols):
         `add sub` (`a` underlined), `Edit edge` (`E` underlined), `view MD` (`v` underlined), `r/S sync` (`r` and `S` underlined), `push` (`p` underlined), `theme` (`t` underlined).
     - No square brackets `[...]` around footer keys. Every underlined key matches its actual `handle_key` binding case (`e` vs `E`, `r`/`S`, lowercase `n`/`m`/`c`/`f`/`v`/`p`/`t`/`q`).
  2. `src/tui/ui.rs` — `ModalState::Help` in `render_modal`:
     - Separate every distinct action onto its own row — do NOT combine distinct actions like `n / e / E`, `d / D`, `m / c`, or `Esc / q` on the same row.
     - Keep ONLY truly identical/alias actions grouped on one row: `Tab / Shift+Tab`, `hjkl / Arrows`, `Space / Enter`, `+ / =`, `r / S`.
     - Render in a 2-column side-by-side layout sized to fit within `76` inner columns (popup width up to `78.min(max_popup_width)`) and `<= 22` rows so ALL rows plus `  [Esc/?/Enter/q] Close` fit cleanly at `80x24` with zero wrapping or clipping:
       - Left column (34 chars max, 15 lines; note `(List / Canvas / Detail)` is intentionally shortened to `Cycle focus` to fit 80 cols):
         - ` Navigation` (heading)
         - ` Tab / Shift+Tab  Cycle focus`
         - ` hjkl / Arrows    Move / Scroll`
         - ` f                Gaps Only filter`
         - ` Space / Enter    Expand/collapse`
         - ` Editing & Canvas` (heading)
         - ` n                New component`
         - ` a                Add sub-comp`
         - ` e                Edit component`
         - ` E                Edit edge`
         - ` d                Delete component`
         - ` D                Delete edge`
         - ` m                Move card mode`
         - ` c                Connect cards`
         - ` v                Edit Markdown`
       - Gap: 2 spaces (`34 + 2 + 40 = 76` inner cols).
       - Right column (40 chars max, 13 lines; note `& features` is intentionally shortened to `Push selected component` to fit 80 cols, and `Enter` connect confirm + `Ctrl+C` are included):
         - ` Zoom` (heading)
         - ` + / =  Zoom in`
         - ` -      Zoom out`
         - ` Sync & Display` (heading)
         - ` r / S  Pull status from active adapters`
         - ` p      Push selected component`
         - ` t      Switch RON theme`
         - ` General` (heading)
         - ` ?      Toggle this keyboard help`
         - ` Esc    Cancel current mode`
         - ` Enter  Confirm connect target`
         - ` q      Quit`
         - ` Ctrl+C Force quit`
  3. Unit tests in `src/tui/ui.rs`:
     - Update `render_three_column_layout_displays_header_list_and_details` and `render_help_and_theme_switcher_modals_display_entries_and_footer_hints` for the new real-case mnemonic footer (verifying `view MD`, `r/S sync`, `push`, `theme`, `? help`, and absence of `[v] Edit MD` / `[r/S] Sync`).
     - Add `render_footer_uses_real_case_underlined_mnemonics_and_fits_80_cols`: verifies hotkey cells on the footer row carry `Modifier::UNDERLINED` in their real case (`n`, `e`, `E`, `q`, etc.), and at `80x24` the core hints (`? help`, `quit`, `new`, `edit`) are rendered without clipping.
     - Update `render_help_modal_fits_80x24_without_wrapping_or_footer_clipping`: verifies separate per-action rows (`New component`, `Add sub-comp`, `Edit component`, `Edit edge`, `Delete component`, `Delete edge`, `Zoom in`, `Zoom out`, `Expand/collapse`, `Confirm connect target`, `Force quit`, and `[Esc/?/Enter/q] Close`) are all visible at `80x24` and the old combined row `New component / Edit component / Edit edge` does NOT appear in the rendered buffer.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'UNDERLINED' src/tui/ui.rs && grep -q 'fn render_footer_uses_real_case_underlined_mnemonics_and_fits_80_cols' src/tui/ui.rs && grep -q 'fn render_help_modal_fits_80x24_without_wrapping_or_footer_clipping' src/tui/ui.rs && ! grep -rqi 'nebulous' src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 12C: Documentation Update (`README.md`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 12C: Update README.md to split the local release build into its own code block, convert TUI Keyboard Reference to per-key rows, and document connect direction/toggle, sub-components, lightweight archetypes, zoom controls, effective grid floor, and top-center placement.

[SCOPE_LOCK]
ALLOWED_FILES:
  - README.md
READ_ONLY_REFS:
  - README.md:1-160 (Installation, TUI Keyboard Reference, Workspace Layout)
  - src/tui/app.rs:590-650 (connect toggle/remove, first_unoccupied_grid_pos top-center, effective_grid)
  - src/tui/app.rs:1356-1565 (active keybindings and connect prompt)
  - src/model.rs:10-98 (ComponentKind, EdgeKind, Component::parent_id)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not remove existing CLI Reference, RON Themes, or External Adapters sections.
  - No references to the string "nebulous" (case-insensitive) anywhere in README.md.

[PRE_GATE]
grep -qE 'pub fn zoom_in\b' src/tui/app.rs && test -s README.md

[MUTATION_SPEC]
Goal:
  Bring `README.md` into full parity with Phase 11 and Phase 12 behavior.

Contract & Behavior:
  1. `README.md` — `## Installation`:
     - Split `cargo build --release --locked` out of the `cargo install --path . --locked` fenced code block into its own separate fenced `bash` code block (with a brief heading/note explaining it builds `target/release/rf` without installing).
  2. `README.md` — `## TUI Keyboard Reference`:
     - Convert ALL FOUR grouped multi-action rows (`n` / `e` / `E`, `d` / `D`, `m` / `c`, `Esc` / `q`) into individual per-key rows, keeping only truly identical/alias bindings grouped (`Tab` / `Shift+Tab`, `hjkl` / Arrows, `Space` / `Enter`, `+` / `=`, `r` / `S`).
     - Document:
       - `a`: Add a sub-component under the selected component.
       - `Space` / `Enter`: Expand or collapse sub-components of the selected parent card (with automatic collision shifting on expand).
       - `+` / `=`: Zoom in (`Compact` → `Normal` → `Expanded`; defaults to `Compact`, fitting >=4×4 cards on `>= 114x26` terminals).
       - `-`: Zoom out (`Expanded` → `Normal` → `Compact`).
       - `c`: Connect components — explicitly state both direction (`<A> depends on <target>`, i.e. `from = <A>`, `to = <target>`) and toggle behavior (confirming `c` on an already-connected target removes the existing edge).
       - `Enter` (in Connect mode): Confirm connect target.
       - `Ctrl+C`: Force quit.
       - New top-level components (`n`) default to top-center placement on the canvas.
     - Add a brief note under Modal Controls covering `a` (New Sub-Component), mutable archetypes and `Add Sub-component` in `e` (Edit Component), and `EdgeKind::Contains` in `E` (Edit Edge) to ingest/detach existing cards as sub-components.
  3. `README.md` — `## Workspace Layout`:
     - Add `contains` to the documented `connections` `kind` list (`depends_on` | `data_flow` | `renders` | `invokes` | `contains` | `custom`).
     - Document the `grid` effective floor: `.rocket/project.toml` defaults to `8` × `6`, the canvas uses an effective grid floor of at least the visible canvas capacity (minus sidebars), and `project.toml` expands when a card is placed or moved beyond the saved bounds.
     - Document optional `parent_id` on `.rocket/components/<id>.toml`.
     - Document the lightweight prototyping `kind` values (`concept` default, `interface`, `logic`, `data`, `integration`, `custom`) and note backwards compatibility with legacy `kind` values (`ui_view`, `data_stream`, `service_core`, `cli_tool`, `storage`).

[POST_GATE]
test -s README.md && awk '/cargo install --path \. --locked/{in_install=1} /^```$/ && in_install{in_install=0; saw_close=1} /cargo build --release --locked/{if (saw_close) ok=1} END{exit !ok}' README.md && grep -q 'depends on <target>' README.md && grep -q 'parent_id' README.md && grep -q 'Compact' README.md && grep -q 'contains' README.md && grep -q 'concept' README.md && grep -q 'interface' README.md && grep -q 'integration' README.md && grep -qi 'top-center' README.md && ! grep -q '`n` / `e` / `E`' README.md && ! grep -q '`d` / `D`' README.md && ! grep -q '`m` / `c`' README.md && ! grep -q '`Esc` / `q`' README.md && cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -rqi 'nebulous' README.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 12D: End-to-End Integration Tests for Phase 11 & Phase 12 Workflows

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 12D: Add end-to-end integration tests in tests/e2e.rs covering sub-component creation/ingestion, expand/collapse collision shifting, mutable archetypes, zoom levels with canvas-rect assertions, underlined footer mnemonics, top-center placement, and connect semantics.

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/e2e.rs
READ_ONLY_REFS:
  - tests/e2e.rs:1-60 (helper functions buffer_to_string, render_app)
  - src/tui/app.rs:326-375 (toggle_expand_selected)
  - src/tui/app.rs:515-535 (move_selected_card checks all components including hidden children)
  - src/tui/app.rs:880-1215 (CreateComponent, UpdateComponent, UpdateConnection)
  - src/tui/app.rs:1409-1435 (`E` edits first outgoing connection from selected component)
  - src/tui/canvas.rs:15-100 (ZoomLevel, CanvasViewport, visible_grid_capacity_for)
  - src/tui/ui.rs:18-52 (column_layout)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not modify or weaken any existing E2E test in `tests/e2e.rs`.
  - No references to the string "nebulous" (case-insensitive) anywhere in tests/.
  - Use reserved placeholder names/domains/IPs only (`testuser`, `example.com`, `192.0.2.x`).

[PRE_GATE]
grep -qE 'pub enum ZoomLevel\b' src/tui/canvas.rs && grep -q 'UNDERLINED' src/tui/ui.rs

[MUTATION_SPEC]
Goal:
  Provide full disk-backed + rendered-TUI end-to-end regression coverage for every feature introduced in Phase 11 and Phase 12.

Contract & Behavior:
  Add four E2E integration tests to `tests/e2e.rs`:
  1. `e2e_sub_component_creation_expand_collapse_and_collision_shifting`:
     - Initialize a tempdir workspace with parent `api_gateway` at `(0, 0)` and neighbor `auth_svc` at `(1, 0)`.
     - Drive the TUI with `a` on `api_gateway` to create sub-component `rate_limiter` (`Rate Limiter`); assert `rate_limiter` is persisted on disk with `parent_id == Some("api_gateway")`, placed near `api_gateway` without colliding with `auth_svc`, and visible on the canvas with `[-1]` badge on `api_gateway`.
     - Press `Space` on `api_gateway` to collapse; assert `rate_limiter` is hidden from `visible_component_indices()` and rendered canvas shows `[+1]`.
     - Seed the collision by saving `auth_svc` at `rate_limiter`'s `GridPos` via `storage::save_component` and reloading via `storage::load_project` (since `m` prevents moving onto hidden cards), then press `Space` on `api_gateway` to expand; assert `rate_limiter` is revealed, `auth_svc` was shifted to a distinct unoccupied cell and persisted to disk, no two visible components share a `GridPos`, and `storage::load_project` reloads the hierarchy and shifted positions intact.
  2. `e2e_edge_contains_ingestion_mutable_archetype_and_connect_semantics`:
     - Initialize a tempdir workspace with `frontend` (`Concept`, custom description and markdown body), `backend` (`Concept`), and `widget_lib` (`Concept`).
     - Drive `c` on `frontend`, navigate to `backend`, and press `Enter`: assert the connect prompt contains `"depends on <target>"`, confirmation contains `"frontend depends on backend"`, and persisted `.rocket/project.toml` has `Connection { from: "frontend", to: "backend", kind: EdgeKind::DependsOn, .. }`.
     - Reselect `frontend` (since connect leaves selection on `backend`) and delete `frontend -> backend` via `D` + `y` so `E` targets the next outgoing edge cleanly (or use a separate source).
     - Drive `e` on `frontend`: change archetype to `Interface` and enter a new sub-component name in `Add Sub-component`; save and assert `frontend.kind == ComponentKind::Interface`, `frontend.description` and `frontend.markdown_body` are preserved, and the new sub-component is persisted with `parent_id == Some("frontend")`.
     - Reselect `frontend`, connect `frontend` -> `widget_lib` (`c` + navigate + `Enter`), reselect `frontend`, and drive `E` to set `EdgeKind::Contains`; assert `widget_lib.parent_id == Some("frontend")` on disk; then drive `E` again on `frontend` to change the edge to `EdgeKind::DependsOn` and assert `widget_lib.parent_id == None` on disk.
  3. `e2e_canvas_zoom_levels_and_compact_4x4_capacity`:
     - Initialize a tempdir workspace with 16 components with short names (<=10 chars, e.g. `C00`..`C33`) arranged across `(col: 0..4, row: 0..4)`.
     - Assert `App::new` defaults to `ZoomLevel::Compact`.
     - Render at `140x40`, slice the buffer strictly to the middle canvas rect (`column_layout(Rect::new(0, 3, 140, 36))[1]`), and assert `[Compact]` appears in the canvas title and all 16 short card names (`C00`..`C33`) appear inside the canvas rect (proving 4×4 canvas capacity rather than reading from the Component List).
     - Drive `+` (zoom to `Normal`, assert `[Normal]`), `=` (zoom to `Expanded`, assert `[Expanded]`), and `-` twice (return to `Compact`, assert `[Compact]`).
     - Inspect the bottom footer row (`y = 39`) of the rendered buffer and assert hotkey cells carry `Modifier::UNDERLINED` (and legacy `[v] Edit MD` brackets are absent).
  4. `e2e_top_center_default_placement_and_grid_expansion_persists`:
     - Initialize an empty tempdir workspace, launch `App`, render once at `140x40`, then drive `n` to create a top-level component `core_hub`; assert `core_hub.position.row == 0` and `core_hub.position.col > 0` (top-center, not `(0, 0)`), and verify `storage::load_project` reloads the same position from disk.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn e2e_sub_component_creation_expand_collapse_and_collision_shifting' tests/e2e.rs && grep -q 'fn e2e_edge_contains_ingestion_mutable_archetype_and_connect_semantics' tests/e2e.rs && grep -q 'fn e2e_canvas_zoom_levels_and_compact_4x4_capacity' tests/e2e.rs && grep -q 'fn e2e_top_center_default_placement_and_grid_expansion_persists' tests/e2e.rs && ! grep -rqi 'nebulous' tests/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 13 Step Blocks

### STEP 13A: Canvas Narrow-Fallback Row Fix, Zoom-Out Scroll Pullback & Compact L-Bend Coverage (`BUG-0013`, `BUG-0014`, `TASK-0061`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 13A: Fix narrow-canvas card_rect for non-zero rows/columns, clamp viewport scroll against occupied extent on zoom/resize, and add Compact L-bend test coverage.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/canvas.rs
  - src/tui/ui.rs
READ_ONLY_REFS:
  - src/tui/canvas.rs:120-195 (card_rect, visible_grid_capacity_for, ensure_visible)
  - src/tui/canvas.rs:890-935 (render_canvas_buffer_with_zoom, render_canvas_buffer)
  - src/tui/ui.rs:45-62 (render layout, ensure_visible call site)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change ZoomLevel metrics or render_footer in this step.
  - No references to "nebulous" (case-insensitive).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: A selected card on row > 0 or col > 0 in the first visible column/row renders on narrow canvases (`BUG-0014`), zooming out or widening the terminal pulls `scroll_col`/`scroll_row` back so all fitting cards are visible (`BUG-0013`), and `ZoomLevel::Compact` L-bend edge routing is tested (`TASK-0061`).

Contract & Behavior:
  1. `src/tui/canvas.rs` (`card_rect`):
     - When `inner.width >= 4 && inner.height >= 3`, clamp width and height independently for the first visible column (`rel_col == 0`) and first visible row (`rel_row == 0`) instead of requiring `rel_col == 0 && rel_row == 0` simultaneously.
     - Specifically: if `rel_col == 0`, clamp available width (`metrics.card_width.min(max_x.saturating_sub(x))`, requiring `>= 3`); otherwise require `x.saturating_add(metrics.card_width) <= max_x`. Independently, if `rel_row == 0`, clamp available height (`metrics.card_height.min(max_y.saturating_sub(y))`, requiring `>= 2`); otherwise require `y.saturating_add(metrics.card_height) <= max_y`.
  2. `src/tui/canvas.rs` (`pub fn clamp_viewport_scroll(inner: Rect, viewport: &mut CanvasViewport, occupied_cols: u16, occupied_rows: u16)`):
     - Compute `(vis_cols, vis_rows) = visible_grid_capacity_for(inner, viewport.zoom)`.
     - Clamp `viewport.scroll_col` to at most `occupied_cols.saturating_sub(vis_cols)` and `viewport.scroll_row` to at most `occupied_rows.saturating_sub(vis_rows)`.
  3. `src/tui/ui.rs` (`render`):
     - Compute `occupied_cols` (max `c.position.col + 1` across `app.project.components`, or `0` if empty) and `occupied_rows` (max `c.position.row + 1`, or `0` if empty).
     - Call `crate::tui::canvas::clamp_viewport_scroll(canvas_inner, &mut app.viewport, occupied_cols, occupied_rows)` before `ensure_visible`.
  4. `src/tui/canvas.rs` (tests):
     - Add unit tests for `BUG-0014` (`card_rect_narrow_canvas_draws_selected_row_one`), `BUG-0013` (`zoom_out_pulls_scroll_back_to_show_all_fitting_cards` driven through `+`/`-` keys and `ui::render`), and `TASK-0061` (`render_canvas_compact_renders_l_bend_edge` using `ZoomLevel::Compact`).

Must still work:
  - Existing `Normal` and `Expanded` card rendering and `ensure_visible` panning to off-screen selections.
  - Existing `render_canvas_*` unit tests.

Drops: none

Tests:
  - `card_rect_narrow_canvas_draws_selected_row_one`: `60x24` terminal, card at `(0, 1)`, `ZoomLevel::Expanded`, `viewport` at `(0, 0)` -> `card_rect` returns `Some` and rendered canvas contains the card.
  - `zoom_out_pulls_scroll_back_to_show_all_fitting_cards`: `140x40` terminal, 4 cards in `col 0..4, row 0`, select `col 3`, drive `+` `+` (render) then `-` `-` (render) -> `scroll_col == 0` and all 4 cards appear in canvas buffer.
  - `render_canvas_compact_renders_l_bend_edge`: two cards at `(0, 0)` and `(1, 1)` rendered at `ZoomLevel::Compact` -> routed L-bend box-drawing corner and arrowhead `▶` (or `▼`) appear in buffer.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'pub fn clamp_viewport_scroll' src/tui/canvas.rs && grep -q 'fn card_rect_narrow_canvas_draws_selected_row_one' src/tui/canvas.rs && grep -q 'fn zoom_out_pulls_scroll_back_to_show_all_fitting_cards' src/tui/canvas.rs && grep -q 'fn render_canvas_compact_renders_l_bend_edge' src/tui/canvas.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 13B: Grid-Config Failure Rollback, Out-of-Grid Forward Move & App Real-Render Tests (`BUG-0015`, `BUG-0016`, `BUG-0017`, `TASK-0061`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 13B: Roll back component writes when grid config save fails on create or move, prevent backward jumps on out-of-grid forward moves, and update app.rs tests to render before input.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app.rs
READ_ONLY_REFS:
  - src/storage.rs:138-175 (save_project_config, save_component, delete_component)
  - src/tui/app.rs:510-595 (move_selected_component)
  - src/tui/app.rs:960-1040 (NewComponent submit)
  - src/tui/app.rs:1945-1985,3270-3297 (existing app.rs tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not modify src/storage.rs or src/tui/ui.rs.
  - No references to "nebulous" (case-insensitive).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Failed `save_project_config` during top-level create, sub-component create, or card move leaves disk and memory consistent without half-saved component files (`BUG-0015`, `BUG-0016`); `Right`/`Down` never moves an out-of-grid card backwards (`BUG-0017`); and `app.rs` Phase 12 tests drive `crate::tui::ui::render` before input instead of injecting `last_canvas_capacity` (`TASK-0061`).

Contract & Behavior:
  1. `src/tui/app.rs` (`NewComponent` submit for both top-level and sub-component):
     - Share one save-and-rollback path when `self.root.join(ROCKET_DIR).exists()` and `grid_expanded_config` is `Some`: if `save_component(&self.root, &comp)` succeeds and `save_project_config(&self.root, cfg)` fails, call `delete_component(&self.root, &comp.id)` to remove the newly written component file before returning with the modal error and leaving `self.project` unchanged.
  2. `src/tui/app.rs` (`move_selected_component`):
     - When `self.root.join(ROCKET_DIR).exists()` and `expanded` is true: keep `previous = self.project.components[comp_idx].clone()`. If `save_component(&self.root, &candidate)` succeeds and `save_project_config(&self.root, &candidate_config)` fails, call `save_component(&self.root, &previous)` to restore the prior component file before returning with `status_message` and leaving `self.project` unchanged.
  3. `src/tui/app.rs` (`move_selected_component` target calculation):
     - For `Direction::Right`, compute `current_pos.col.saturating_add(1).min(max_col.max(current_pos.col))`.
     - For `Direction::Down`, compute `current_pos.row.saturating_add(1).min(max_row.max(current_pos.row))`.
     - If `target_pos == current_pos`, return without modifying state or disk.
  4. `src/tui/app.rs` (tests):
     - Update the existing tests around lines 1950–1985 and 3270–3297 to render via `crate::tui::ui::render` before sending `n` keystrokes (removing `app.last_canvas_capacity = Some((4, 4))` injection and asserting the real rendered placement).
     - Add failure-path tests for top-level create rollback, sub-component create rollback, and card move rollback when `.rocket/project.toml` is read-only (restoring permissions before tempdir cleanup), plus an out-of-grid `Right`/`Down` no-backward-move test.

Must still work:
  - Normal top-level create, sub-component create, and card move with grid expansion when `project.toml` is writable.
  - Collision checks when moving a card into an occupied cell.

Drops: none

Tests:
  - `create_top_level_rolls_back_component_when_config_save_fails`: make `.rocket/project.toml` read-only, fill 1x1 grid, render at `140x40`, drive `n` to create `beta` -> modal stays open with error, `app.project.component("beta").is_none()`, and `load_project` after restoring permissions shows `beta` absent on disk.
  - `create_sub_component_rolls_back_component_when_config_save_fails`: make `.rocket/project.toml` read-only, fill 1x1 grid, drive `a` to create sub-component, then `Esc` -> `load_project` shows sub-component absent on disk.
  - `move_card_rolls_back_component_when_config_save_fails`: make `.rocket/project.toml` read-only, card at `(0, 0)` on `1x1` saved grid, render at `140x40`, drive `m` + `Right` -> `app.project` keeps `(0, 0)` and `load_project` shows `(0, 0)` on disk.
  - `move_out_of_grid_card_forward_does_not_jump_backwards`: card at `(20, 0)` on `8x8` effective grid, drive `m` + `Right` -> card remains at `(20, 0)` (not `7`).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn create_top_level_rolls_back_component_when_config_save_fails' src/tui/app.rs && grep -q 'fn create_sub_component_rolls_back_component_when_config_save_fails' src/tui/app.rs && grep -q 'fn move_card_rolls_back_component_when_config_save_fails' src/tui/app.rs && grep -q 'fn move_out_of_grid_card_forward_does_not_jump_backwards' src/tui/app.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 13C: Narrow Help Modal Sizing, Component List Count Preservation & UI Key-Path Tests (`BUG-0011`, `BUG-0012`, `TASK-0060`, `TASK-0061`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 13C: Fix Keyboard Help modal wrapping/height on 68-79 column terminals, preserve nested task counts in narrow component lists, and update ui.rs tests to use real key paths.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/ui.rs
READ_ONLY_REFS:
  - src/tui/ui.rs:18-33 (column_layout)
  - src/tui/ui.rs:155-190 (render_component_list)
  - src/tui/ui.rs:354-410 (render_footer, TASK-0060 accepted layout)
  - src/tui/ui.rs:548-718 (ModalState::Help, render_modal)
  - src/tui/ui.rs:920-1120 (existing ui.rs tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not widen left sidebar beyond its 22-column cap or shorten render_footer hints (TASK-0060 accepts the 117-column footer).
  - No references to "nebulous" (case-insensitive).

[PRE_GATE]
grep -q 'pub fn clamp_viewport_scroll' src/tui/canvas.rs

[MUTATION_SPEC]
Goal: Pressing `?` on `68x24`–`79x24` terminals shows `[Esc/?/Enter/q] Close` without clipping (`BUG-0011`), nested component labels like depth-2 `worker_pool (0/0)` never lose their `(complete/total)` suffix in the narrower list (`BUG-0012`), and `ui.rs` tests open Help via `?` and zoom via `+` (`TASK-0061`).

Contract & Behavior:
  1. `src/tui/ui.rs` (`ModalState::Help` in `render_modal`):
     - When `area.width < 80`, format Help in a single column (or compact rows) so rows fit comfortably within `area.width.saturating_sub(4)`.
     - Compute `popup_inner_width = popup_width.saturating_sub(2)` and derive `popup_height` from the wrapped line count at `popup_inner_width` (e.g., `Paragraph::line_count(popup_inner_width)` + `2` borders, clamped to `area.height`), so `[Esc/?/Enter/q] Close` is never clipped when lines wrap.
  2. `src/tui/ui.rs` (`render_component_list`):
     - Compute the list inner width (`area.width.saturating_sub(2)`).
     - Preserve `{indent}{expand_prefix}{glyph} ` and ` ({}/{})` (`(complete/total)`) intact; if the full label exceeds inner width, truncate `comp.name` (with `…` when space permits) so the count suffix remains visible inside the list rect.
  3. `src/tui/ui.rs` (`render_footer`, `TASK-0060`):
     - Keep the existing 117-column mnemonic footer unchanged (accepted in plan so `? help` and `q quit` remain visible at 80 columns).
  4. `src/tui/ui.rs` (tests):
     - Update tests around lines 927, 1002, and 1091 to open Help via `app.handle_key(KeyCode::Char('?'))` and zoom to `Normal` via `app.handle_key(KeyCode::Char('+'))` instead of setting `app.modal` or `app.viewport.zoom` directly.
     - Add `render_help_modal_shows_close_hint_at_68_and_79_cols` (pressing `?`, asserting `[Esc/?/Enter/q] Close` at both `68x24` and `79x24`) and `render_component_list_preserves_task_count_when_narrow` (at `120x35` with depth-2 `worker_pool`, asserting `(0/0)` inside the list rect `column_layout(Rect::new(0, 3, 120, 31))[0]`).

Must still work:
  - Two-column Help modal at `80x24` and wider (`120x35`).
  - Footer underlined-key mnemonics at `80x24` and `120x35`.

Drops:
  - At `80` columns the footer omits `E`, `v`, and `r/S` hints, and at `112–116` columns it omits the theme hint (`TASK-0060`, accepted in plan to keep `? help` and `q quit` visible at `80` columns).

Tests:
  - `render_help_modal_shows_close_hint_at_68_and_79_cols`: drive `KeyCode::Char('?')`, render at `68x24` and `79x24` -> buffer contains `Keyboard Help` and `[Esc/?/Enter/q] Close`.
  - `render_component_list_preserves_task_count_when_narrow`: create depth-2 `worker_pool` under `bus_worker` under `core_bus`, render at `120x35`, slice buffer to left list rect -> row contains `(0/0)`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn render_help_modal_shows_close_hint_at_68_and_79_cols' src/tui/ui.rs && grep -q 'fn render_component_list_preserves_task_count_when_narrow' src/tui/ui.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 13D: Phase 12 E2E Test Hardening for Key Navigation, Zoom Scroll Pullback & Grid Expansion (`TASK-0062`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 13D: Upgrade Phase 12 E2E tests to navigate via real keys, verify zoom-out scroll pullback from a scrolled selection, and verify grid expansion persistence on disk.

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/e2e.rs
READ_ONLY_REFS:
  - tests/e2e.rs:716-745 (key, type_text, select_component_by_id, rect_to_string)
  - tests/e2e.rs:1060-1161 (e2e_canvas_zoom_levels_and_compact_4x4_capacity, e2e_top_center_default_placement_and_grid_expansion_persists)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not modify src/ files in this step.
  - No references to "nebulous" (case-insensitive) or real hostnames/emails (use testuser@example.com).

[PRE_GATE]
grep -q 'pub fn clamp_viewport_scroll' src/tui/canvas.rs && grep -q 'fn render_help_modal_shows_close_hint_at_68_and_79_cols' src/tui/ui.rs

[MUTATION_SPEC]
Goal: E2E tests navigate components using real key events instead of mutating `selected_index`, verify zoom-out restores all fitting cards from a scrolled selection, and verify grid expansion actually grows and persists `grid` on disk (`TASK-0062`).

Contract & Behavior:
  1. `tests/e2e.rs` (`select_component_by_id`):
     - Replace direct `app.selected_index = vis_idx` assignment with real `Down` / `Up` (or `j` / `k`) key events via `app.handle_key(...)` until the target component is selected (asserting it reaches `id`).
  2. `tests/e2e.rs` (`e2e_canvas_zoom_levels_and_compact_4x4_capacity`):
     - After zooming to `Expanded` (`+`, `=`), select a card at `col 3` (e.g. `C30`) via key navigation and render at `140x40` so `app.viewport.scroll_col > 0`.
     - Then zoom out twice (`-`, `-`) back to `Compact`, render at `140x40`, and assert inside `canvas_rect` that `app.viewport.scroll_col == 0` and all 4 cards on row 0 (`C00`, `C10`, `C20`, `C30`) are visible in the canvas rect.
  3. `tests/e2e.rs` (`e2e_top_center_default_placement_and_grid_expansion_persists`):
     - Set or start with a `1x1` saved grid (or fill the initial grid) and render at `140x40`, then create components via `n` beyond the saved `grid` bounds so `app.project.config.grid` expands (assert `cols > 1` or `rows > 1` or `> initial_grid`), and reload via `storage::load_project` to assert the expanded `grid` dimensions persisted on disk.

Must still work:
  - All existing E2E tests in `tests/e2e.rs` pass without weakening assertions.

Drops: none

Tests:
  - `e2e_canvas_zoom_levels_and_compact_4x4_capacity`: zooms `+`, `=`, navigates to `C30` (`scroll_col > 0` after render), zooms `-`, `-` -> `scroll_col == 0` and `C00..C30` all appear in `canvas_rect`.
  - `e2e_top_center_default_placement_and_grid_expansion_persists`: creates top-level component at top-center, expands saved `1x1` grid via `n` after render -> `app.project.config.grid` and `storage::load_project` both reflect expanded grid dimensions.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn e2e_canvas_zoom_levels_and_compact_4x4_capacity' tests/e2e.rs && grep -q 'fn e2e_top_center_default_placement_and_grid_expansion_persists' tests/e2e.rs && ! grep -q 'app.selected_index = vis_idx' tests/e2e.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 14 Step Blocks

### STEP 14A: Keyboard Help Connect-Direction Clarity & Canvas Scale Verification (`FEAT-0002`, `FEAT-0003`, `FEAT-0004`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 14A: Clarify Connect dependency direction in the Keyboard Help modal and add unit tests verifying Help direction clarity, >= 60% Snap Grid width, and 114x26 4x4 Compact capacity.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/ui.rs
READ_ONLY_REFS:
  - src/tui/ui.rs:18-33 (column_layout)
  - src/tui/ui.rs:659-765 (ModalState::Help wide and narrow row tables)
  - src/tui/ui.rs:1157-1190 (render_help_modal_fits_80x24_without_wrapping_or_footer_clipping)
  - src/tui/ui.rs:1413-1441 (render_help_modal_shows_close_hint_at_68_and_79_cols)
  - src/tui/canvas.rs:40-93,187-202 (ZoomLevel, visible_grid_capacity_for)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change column_layout proportions, render_footer items, or Help modal close keys.
  - No references to "nebulous" (case-insensitive) or real hostnames/emails (use testuser@example.com).

[PRE_GATE]
grep -q 'fn render_help_modal_shows_close_hint_at_68_and_79_cols' src/tui/ui.rs

[MUTATION_SPEC]
Goal: Pressing `?` shows explicit Connect dependency direction (`Connect (A depends on B)`) in the Keyboard Help modal across narrow and wide terminals without wrapping or clipping the close hint, and unit tests verify the >= 60% Snap Grid width and 114x26 4x4 Compact capacity (`FEAT-0002`, `FEAT-0003`, `FEAT-0004`).

Contract & Behavior:
  1. `src/tui/ui.rs` (`render_modal` -> `ModalState::Help`):
     - In both the narrow (`area.width < 80`) and wide (`area.width >= 80`) Help modal row tables, replace the `c` action text `"Connect cards"` with `"Connect (A depends on B)"`:
       - Narrow (`area.width < 80`): `" c          Connect (A depends on B)"`
       - Wide (`area.width >= 80`): `" c                Connect (A depends on B)"`
     - Keep all existing per-key rows, column alignments, and `[Esc/?/Enter/q] Close` footer hint intact so `68x24`, `79x24`, and `80x24` terminals render the entire Help modal with zero wrapping and zero footer clipping.
  2. `src/tui/ui.rs` (`mod tests`):
     - Add unit test `render_help_modal_clarifies_connect_dependency_direction` exercising the real `?` key event (`app.handle_key`) and rendering via `TestBackend` at both `80x24` and `68x24`, asserting both `"Connect (A depends on B)"` and `"[Esc/?/Enter/q] Close"` appear in the rendered buffer without clipping.
     - Add unit test `column_layout_gives_canvas_at_least_60_percent_at_140_cols_and_4x4_at_114x26` asserting that `column_layout(Rect::new(0, 3, 140, 36))[1].width * 100 / 140 >= 60` and that at `114x26` (body `Rect::new(0, 3, 114, 22)`), `visible_grid_capacity_for(canvas_inner, ZoomLevel::Compact)` returns `>= (4, 4)`.

Must still work:
  - `render_help_modal_fits_80x24_without_wrapping_or_footer_clipping` and `render_help_modal_shows_close_hint_at_68_and_79_cols` continue passing with no wrapping or clipping.
  - All other modal, footer, list, and detail panel tests in `src/tui/ui.rs` continue passing unchanged.

Drops: none

Tests:
  - `render_help_modal_clarifies_connect_dependency_direction`: sends real `?` key to `make_test_app()` and renders at `80x24` and `68x24` -> both buffers contain `"Connect (A depends on B)"` and `"[Esc/?/Enter/q] Close"`.
  - `column_layout_gives_canvas_at_least_60_percent_at_140_cols_and_4x4_at_114x26`: evaluates `column_layout` at `140x36` and `114x22` + `visible_grid_capacity_for(..., ZoomLevel::Compact)` -> middle column >= 60% width at 140 cols and capacity >= `(4, 4)` at `114x26`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'Connect (A depends on B)' src/tui/ui.rs && grep -q 'fn render_help_modal_clarifies_connect_dependency_direction' src/tui/ui.rs && grep -q 'fn column_layout_gives_canvas_at_least_60_percent_at_140_cols_and_4x4_at_114x26' src/tui/ui.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 14B: E2E Regression Coverage for `FEAT-0002`–`FEAT-0005`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 14B: Add E2E tests in tests/e2e.rs covering vertical zoom scroll & 114x26 4x4 Compact capacity, Help/Connect/Edit-Edge rendered direction clarity, and README.md release/feature docs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/e2e.rs
READ_ONLY_REFS:
  - tests/e2e.rs:716-760 (key, type_text, select_component_by_id, rect_to_string)
  - tests/e2e.rs:1054-1160 (e2e_canvas_zoom_levels_and_compact_4x4_capacity)
  - src/tui/ui.rs:637-735 (EditConnection preview and Help modal rows)
  - README.md:18-35,103-177 (local release build block, TUI keyboard reference, workspace layout)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not modify src/ files or README.md in this step.
  - No references to "nebulous" (case-insensitive) or real hostnames/emails (use testuser@example.com).

[PRE_GATE]
grep -q 'Connect (A depends on B)' src/tui/ui.rs && grep -q 'fn render_help_modal_clarifies_connect_dependency_direction' src/tui/ui.rs

[MUTATION_SPEC]
Goal: End-to-end tests verify the remaining acceptance criteria of `FEAT-0002` (vertical scroll + zoom-out pullback + 114x26 4x4 Compact capacity + >= 60% canvas width), `FEAT-0003` & `FEAT-0004` (Help modal via `?`, Connect header prompt via `c`, Edit Connection preview via `E`), and `FEAT-0005` (`README.md` separate local release build block and updated docs).

Contract & Behavior:
  1. `tests/e2e.rs` (`e2e_vertical_scroll_and_minimum_4x4_compact_canvas`):
     - Initializes a temp workspace (`testuser@example.com`) with a 4x4 grid of components (`c00`..`c33`, names `C00`..`C33`) at `(col, row)` for `row in 0..4, col in 0..4`.
     - Verifies `column_layout(Rect::new(0, 3, 140, 36))[1].width * 100 / 140 >= 60`.
     - Renders at `114x26` in default `ZoomLevel::Compact` and asserts all 16 card names `C00`..`C33` appear inside `column_layout(Rect::new(0, 3, 114, 22))[1]`.
     - Zooms in via `+` and `=` to `ZoomLevel::Expanded`, selects row-3 card `c30` via `select_component_by_id` (real key navigation), renders at `140x40`, and asserts `app.viewport.scroll_row > 0`.
     - Zooms out twice via `-` back to `ZoomLevel::Compact`, renders at `140x40`, and asserts `app.viewport.scroll_row == 0` and all 4 column-0 cards (`C00`, `C10`, `C20`, `C30`) appear inside the canvas rect.
  2. `tests/e2e.rs` (`e2e_help_modal_connect_direction_and_edit_edge_preview`):
     - Initializes a temp workspace named `"rf-e2e"` (`testuser@example.com`) with `frontend` (`"Frontend"`) and `backend` (`"Backend"`).
     - Presses `?` via `app.handle_key`, renders at `80x24` and `140x40`, asserts `"Keyboard Help"`, `"Connect (A depends on B)"`, `"Zoom in"`, `"Zoom out"`, and `"[Esc/?/Enter/q] Close"` appear, then presses `?` again and asserts `app.modal.is_none()`.
     - Selects `frontend` via `select_component_by_id`, presses `c`, renders at `140x40`, and asserts the rendered header rect (`Rect::new(0, 0, 140, 3)`) contains `"Frontend depends on <target>"`.
     - Navigates via real key events to `backend` and presses `Enter` to confirm the connection.
     - Reselects `frontend`, presses `E` to open `Edit Connection`, renders at `140x40`, and asserts the rendered buffer contains `"Edit Connection"` and `"Edge: frontend depends on backend"`; presses `Esc` and asserts `app.modal.is_none()`.
  3. `tests/e2e.rs` (`e2e_readme_documents_release_build_and_tui_features`):
     - Reads `Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md")` and asserts:
       - `"### Build and install from a local clone"` appears, and `"cargo install --path . --locked"` and `"cargo build --release --locked"` appear in separate fenced code blocks (a closing triple-backtick fence occurs between them).
       - Per-key TUI table entries for `` `+` / `=` ``, `` `-` ``, `` `c` ``, `` `a` ``, and `` `E` `` are present alongside `"<A> depends on <target>"`.
       - Lightweight archetypes (`concept`, `interface`, `logic`, `data`, `integration`, `custom`) and sub-component `parent_id` documentation are present.

Must still work:
  - All existing E2E tests in `tests/e2e.rs` continue passing unchanged.

Drops: none

Tests:
  - `e2e_vertical_scroll_and_minimum_4x4_compact_canvas`: 4x4 grid rendered at `114x26` (`Compact`) -> all 16 cards visible; zoomed to `Expanded` + `c30` selected -> `scroll_row > 0`; zoomed out to `Compact` -> `scroll_row == 0` and `C00..C30` visible.
  - `e2e_help_modal_connect_direction_and_edit_edge_preview`: real `?`, `c`, `Enter`, `E`, `Esc` keys -> rendered Help modal shows `"Connect (A depends on B)"`, rendered header shows `"Frontend depends on <target>"`, rendered Edit Connection modal shows `"Edge: frontend depends on backend"`.
  - `e2e_readme_documents_release_build_and_tui_features`: reads workspace `README.md` -> separate `cargo build --release --locked` fenced block, per-key bindings, connect direction, archetypes, and `parent_id` documented.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn e2e_vertical_scroll_and_minimum_4x4_compact_canvas' tests/e2e.rs && grep -q 'fn e2e_help_modal_connect_direction_and_edit_edge_preview' tests/e2e.rs && grep -q 'fn e2e_readme_documents_release_build_and_tui_features' tests/e2e.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 15 Step Blocks

### STEP 15A: Rebrand Cargo Manifest, Binary, `main.rs`, and `tests/e2e.rs` (`FEAT-0006`, `TASK-0088`, `TASK-0089`, `TASK-0090`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 15A: Rebrand Cargo.toml (rocket-bench, rktb, MSRV 1.88, docs/** exclude, release profile, lints), update Cargo.lock, src/main.rs (RKTB_POLL_INTERVAL_SECS), and tests/e2e.rs crate imports.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - Cargo.lock
  - src/main.rs
  - tests/e2e.rs
READ_ONLY_REFS:
  - src/lib.rs:1-20 (module exports)
  - src/cli.rs:1-40 (Cli struct)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Keep `.rocket/` in `package.exclude` unchanged.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: The crate builds as `rocket-bench` (`rocket_bench` lib, `rktb` binary) with MSRV `1.88`, `docs/**` excluded from packaging, release/lint settings configured, and `RKTB_POLL_INTERVAL_SECS` wired in `src/main.rs`.

Contract & Behavior:
  1. `Cargo.toml`:
     - Set `[package]`: `name = "rocket-bench"`, `description = "Retro-futuristic TUI development planning workbench"`, `rust-version = "1.88"`.
     - Add `"docs/**"` to `package.exclude`.
     - Set `[lib] name = "rocket_bench"` and `[[bin]] name = "rktb"`.
     - Add `[profile.release]` (`lto = "thin"`, `strip = "symbols"`) and `[lints.rust]` (`unsafe_code = "forbid"`).
  2. `Cargo.lock`:
     - Updated by Cargo to reflect `name = "rocket-bench"`.
  3. `src/main.rs`:
     - Replace `rocket_factory::` imports/calls with `rocket_bench::`.
     - Replace `RF_POLL_INTERVAL_SECS` env var lookup with `RKTB_POLL_INTERVAL_SECS`.
  4. `tests/e2e.rs`:
     - Replace all `rocket_factory::` imports with `rocket_bench::`.

Must still work:
  - All existing unit and E2E tests compile and pass with `rocket_bench` and `rktb`.

Drops:
  - `rf` binary name (replaced by `rktb`).
  - `rocket-factory` / `rocket_factory` crate name (replaced by `rocket-bench` / `rocket_bench`).
  - `RF_POLL_INTERVAL_SECS` env var (replaced by `RKTB_POLL_INTERVAL_SECS`).

Tests:
  - Existing workspace unit and E2E tests: `cargo test --workspace` -> all pass under `rocket_bench` and `rktb`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo build --bin rktb && grep -q 'name = "rocket-bench"' Cargo.toml && grep -q 'rust-version = "1.88"' Cargo.toml && grep -q '"docs/\*\*"' Cargo.toml && grep -q 'RKTB_POLL_INTERVAL_SECS' src/main.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 15B: Rename Error Types `RfError` / `RfResult` to `RbError` / `RbResult` (`FEAT-0006`)

* **Recommended Command:** `/goal`
* **Restaged:** 1

```text
[STEP_ID]
STEP 15B: Rename `RfError` and `RfResult` to `RbError` and `RbResult` across `src/error.rs`, `src/lib.rs`, and all internal callers.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/error.rs
  - src/lib.rs
  - src/adapter.rs
  - src/cli.rs
  - src/export.rs
  - src/storage.rs
  - src/theme.rs
  - src/tui/app.rs
  - src/tui/terminal.rs
READ_ONLY_REFS:
  - src/main.rs:1-60 (binary entry point)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change error message formats or variant fields.

[PRE_GATE]
grep -q 'name = "rocket_bench"' Cargo.toml

[MUTATION_SPEC]
Goal: The public and internal error types are named `RbError` and `RbResult` throughout the crate.

Contract & Behavior:
  1. `src/error.rs`: rename `pub enum RfError` -> `pub enum RbError` and `pub type RfResult<T>` -> `pub type RbResult<T> = std::result::Result<T, RbError>;`, preserving all variants and display strings.
  2. `src/lib.rs`: update re-export to `pub use error::{RbError, RbResult};`.
  3. `src/adapter.rs`, `src/cli.rs`, `src/export.rs`, `src/storage.rs`, `src/theme.rs`, `src/tui/app.rs`, `src/tui/terminal.rs`: update all `RfError` / `RfResult` references and test assertions to `RbError` / `RbResult`.

Must still work:
  - All error variants, `Display` messages, and error-handling tests behave identically.

Drops:
  - `RfError` and `RfResult` public symbol names (replaced by `RbError` and `RbResult`).

Tests:
  - Existing error-path unit tests in `adapter.rs`, `storage.rs`, `theme.rs`, `tui/app.rs`: `cargo test --workspace` -> all pass using `RbError` / `RbResult`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'pub enum RbError' src/error.rs && grep -q 'pub use error::{RbError, RbResult};' src/lib.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 15C: Rebrand CLI, TUI Header, Config Paths, and Model Defaults (`FEAT-0006`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 15C: Rebrand CLI command metadata/adapters path/init message (`src/cli.rs`), theme config dir (`src/tui/terminal.rs`), TUI header (`src/tui/ui.rs`), and model test fixture (`src/model.rs`) to Rocket Bench / `rktb`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/cli.rs
  - src/tui/terminal.rs
  - src/tui/ui.rs
  - src/model.rs
READ_ONLY_REFS:
  - src/storage.rs:1-30 (`ROCKET_DIR = ".rocket"`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Keep `.rocket/` as the project workspace directory and `.rocket/adapters.toml` fallback unchanged.

[PRE_GATE]
grep -q 'pub enum RbError' src/error.rs

[MUTATION_SPEC]
Goal: CLI `--help`, `rktb init` output, `~/.config/rocket-bench/` config paths, and the TUI header bar display Rocket Bench / `rktb` while preserving `.rocket/`.

Contract & Behavior:
  1. `src/cli.rs`:
     - Set `#[command(name = "rktb", about = "Rocket Bench — retro-futuristic architecture planning TUI & CLI")]`.
     - `default_adapters_path()` resolves `$HOME/.config/rocket-bench/adapters.toml` when `$HOME` is non-empty (keeping `.rocket/adapters.toml` fallback).
     - `execute_command` `Command::Init` prints `"Initialized Rocket Bench workspace '{name}' in {}\n"`.
     - Update affected unit tests in `src/cli.rs`.
  2. `src/tui/terminal.rs`:
     - `default_theme_dirs(root)` pushes `$HOME/.config/rocket-bench/themes` after `root.join(".rocket/themes")`.
     - Update unit test expectations if they assert the user config path.
  3. `src/tui/ui.rs`:
     - `render_header` displays `format!(" ROCKET BENCH :: {}", app.project.config.name)`.
     - Update `render_three_column_layout_displays_header_list_and_details` to assert `"ROCKET BENCH"`.
  4. `src/model.rs`:
     - Update `model_toml_roundtrip` test fixture `ProjectConfig.name` to `"Rocket Bench"`.

Must still work:
  - `.rocket/` workspace initialization, loading, saving, `.rocket/themes`, and `.rocket/adapters.toml` fallback work unchanged.

Drops:
  - `"rf"` CLI name, `"Rocket Factory"` CLI/init/header strings, and `~/.config/rocket-factory/` default paths (replaced by `"rktb"`, `"Rocket Bench"`, and `~/.config/rocket-bench/`).

Tests:
  - `render_three_column_layout_displays_header_list_and_details` (`src/tui/ui.rs`): renders test app -> buffer contains `"ROCKET BENCH"`.
  - `default_theme_dirs` and `default_adapters_path` unit tests -> resolve `.rocket/` first and `~/.config/rocket-bench/` for user config.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'name = "rktb"' src/cli.rs && grep -q 'ROCKET BENCH ::' src/tui/ui.rs && grep -q '.config/rocket-bench/themes' src/tui/terminal.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 15D: Rebrand `README.md`, `LICENSE`, and `.github/workflows/ci.yml` (`FEAT-0006`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 15D: Update `README.md`, `LICENSE`, and `.github/workflows/ci.yml` for Rocket Bench (`rktb`), `RKTB_POLL_INTERVAL_SECS`, and `~/.config/rocket-bench/`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - README.md
  - LICENSE
  - .github/workflows/ci.yml
READ_ONLY_REFS:
  - tests/e2e.rs:1380-1450 (`e2e_readme_documents_release_build_and_tui_features`)
  - Cargo.toml:1-45 (package/bin names)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Keep `.rocket/` workspace directory references unchanged.

[PRE_GATE]
grep -q 'name = "rktb"' src/cli.rs && grep -q 'ROCKET BENCH ::' src/tui/ui.rs

[MUTATION_SPEC]
Goal: Documentation, license attribution, and CI smoke tests consistently reflect Rocket Bench (`rktb`).

Contract & Behavior:
  1. `README.md`:
     - Update heading to `# Rocket Bench (\`rktb\`)` and prose references from Rocket Factory / `rf` to Rocket Bench / `rktb`.
     - Update `RF_POLL_INTERVAL_SECS` to `RKTB_POLL_INTERVAL_SECS` and `~/.config/rocket-factory/` paths to `~/.config/rocket-bench/`.
     - Keep `.rocket/` references and all sections/code blocks checked by `e2e_readme_documents_release_build_and_tui_features` intact.
  2. `LICENSE`:
     - Update copyright line to `Copyright (c) 2026 Rocket Bench Contributors`.
  3. `.github/workflows/ci.yml`:
     - Update `linux-git-build` job to verify `target/release/rktb`, install into `${RUNNER_TEMP}/rktb-install`, and smoke-test `RKTB_BIN="${RUNNER_TEMP}/rktb-install/bin/rktb"`.

Must still work:
  - `e2e_readme_documents_release_build_and_tui_features` in `tests/e2e.rs` passes without modification.

Drops:
  - `Rocket Factory` / `rf` branding in `README.md`, `LICENSE`, and `.github/workflows/ci.yml` (replaced by `Rocket Bench` / `rktb`).

Tests:
  - `e2e_readme_documents_release_build_and_tui_features` (`tests/e2e.rs`): `cargo test --workspace` -> passes against updated `README.md`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'Rocket Bench (`rktb`)' README.md && grep -q 'Rocket Bench Contributors' LICENSE && grep -q 'target/release/rktb' .github/workflows/ci.yml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 16 Step Blocks

### STEP 16A: Harden `scripts/phased-step.sh` and `scripts/neon-dispatch` (`BUG-0047`–`BUG-0053`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 16A: Harden scripts/phased-step.sh and scripts/neon-dispatch against dirty-match, gate-bypass, TOML-swallow, rerun-grep, non-atomic write, portability, and flag-expansion bugs (BUG-0047 through BUG-0053).

[SCOPE_LOCK]
ALLOWED_FILES:
  - scripts/phased-step.sh
  - scripts/neon-dispatch
READ_ONLY_REFS:
  - docs/codebase-audit-report.md:170-179 (SCR-01 through SCR-07 findings)
  - STEPPED_IMPLEMENTATION_PLAN.md:1-40 (plan header format and Base gate)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not alter the CLI subcommand interface (`pregate`, `start`, `check`, `commit`, `defer`, `status`, `new-phase`) or exit-code semantics (0=pass, 1=fail, 2=usage/setup, 3=early-stop).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `scripts/phased-step.sh` and `scripts/neon-dispatch` enforce strict amendment/gate validation, exact dirty-path matching, loud `.tracker/` error reporting, subject-anchored rerun detection, atomic `.orrery/phase.toml` writes, POSIX-safe file discovery, and quote/empty-safe argument handling.

Contract & Behavior:
  1. `scripts/phased-step.sh`:
     - Exact dirty-path matching in `defer` (`SCR-01` / `BUG-0047`): replace the unanchored `grep -qF "  ${p}" "${SNAP}/tree"` check with an exact comparison against the full path column after `"  "` on each line of `${SNAP}/tree`, so a pre-existing dirty path such as `src/foo.rs_bak` or `src/foo.rs/sub` never falsely matches `src/foo.rs`.
     - Strict `read_amendment()` execution & gate validation (`SCR-02` / `BUG-0048`):
       - Capture `read_amendment` output directly (instead of `< <(read_amendment)`) so any non-zero Python exit fails `check` instead of being swallowed by process substitution.
       - Reject whitespace-varied and alternative shell bypasses in `post_gate` (such as `||  true`, `||:`, `;true`, `; :`, `; echo ok`, `&& true || :`, `set +e`, `2>/dev/null ||`) by rejecting shell control operators (`||`, `;`, background `&`, newlines) and `set +e` outside quoted grep-pattern literals, in addition to requiring `base_gate` verbatim and preserving all spec greps.
     - Surface `.tracker/` TOML/I/O errors (`SCR-03` / `BUG-0049`): in `new-phase` and `find_task()`, do not silently swallow `tomllib.TOMLDecodeError` or `OSError` when reading `.tracker/**/item.toml`; print a diagnostic to `stderr` naming the failing `item.toml` path and exit non-zero.
     - Subject-anchored rerun detection in `commit` (`SCR-04` / `BUG-0050`): replace `git log -n1 --format=%h -F --grep="STEP ${STEP_ID}: " HEAD` with a check that inspects commit subject lines only (e.g. `git log --format='%h%x09%s' HEAD`), so a commit body mentioning `STEP <ID>: ` never falsely marks an uncommitted step `committed-earlier`.
     - Atomic `.orrery/phase.toml` write in `new-phase` (`SCR-05` / `BUG-0051`): write to a sibling temporary file inside `.orrery/` and replace `.orrery/phase.toml` via `os.replace()`.
     - Portability & parser fixes (`SCR-06` / `BUG-0052`):
       - Strip optional surrounding backticks when parsing `ALLOWED_FILES` bullet entries.
       - Add `Cargo.lock` only when `Cargo.lock` appears as an `ALLOWED_FILES` bullet entry, not when mentioned in comments or prose.
       - Replace GNU-only `find -printf '%h\n'` in `tracker_items()` with POSIX-portable `find .tracker -path '*/items/*/item.toml'` piped through `sed` and `sort -u`.
       - In `defer`, treat `git diff --no-index --binary /dev/null "$p"` exit code `0` or `1` as normal diff output, and fail on exit codes `> 1`.
  2. `scripts/neon-dispatch` (`SCR-07` / `BUG-0053`):
     - Validate `--note` and `--plan` argument presence with `[[ $# -ge 2 ]]` (exiting `2` with usage message on missing value) while allowing an empty `--note ""` without bash `${2:?...}` exit `1`.
     - Default `NEON_FLAGS` with `${NEON_FLAGS-"--dangerously-skip-permissions"}` (unset-only default) so an intentionally empty `NEON_FLAGS=""` passes zero extra flags, and split `NEON_FLAGS` using quote-aware parsing (`shlex.split` via `python3 -I`) so quoted arguments containing spaces stay intact.
     - Include `$$` (PID) in the log filename (`neon-<UTC>-<pid>.log`) so sub-second retries do not overwrite an earlier log.

Must still work:
  - `scripts/phased-step.sh status`, `pregate`, `start`, `check`, `commit`, `defer`, and `new-phase` continue to work on valid `STEPPED_IMPLEMENTATION_PLAN.md` blocks and valid `.phased/amendments/<ID>.toml` files.
  - `scripts/phased-step.sh check 16A` itself must pass after these edits.

Drops: none

Tests:
  - Static syntax check: `bash -n scripts/phased-step.sh && bash -n scripts/neon-dispatch` -> exit `0`.
  - Verify in a temporary scratch directory (cleaned up before exit) that:
    - `defer` dirty-match does not match `src/foo.rs_bak` against `src/foo.rs`.
    - `read_amendment` rejects `||  true`, `||:`, `; :`, and `; echo ok` in `post_gate` while accepting a valid `Base gate && grep ...` amendment.
    - `neon-dispatch` accepts `--note ""` and empty `NEON_FLAGS=""` without exiting `1` on argument parsing, and exits `2` when `--note` has no value.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash -n scripts/phased-step.sh && bash -n scripts/neon-dispatch && grep -q 'os\.replace' scripts/phased-step.sh && grep -q 'shlex' scripts/neon-dispatch

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 16B: Remove CWD Adapters Fallback & Gate Startup Auto-Pull (`BUG-0018`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 16B: Remove the unsafe CWD .rocket/adapters.toml fallback from default_adapters_path() and gate TUI startup adapter auto-pull behind --auto-pull (BUG-0018).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/cli.rs
  - src/main.rs
  - src/tui/terminal.rs
READ_ONLY_REFS:
  - src/tui/mod.rs:1-20 (re-export of run_tui)
  - src/tui/app.rs:1630-1660 (manual r/S sync trigger)
  - docs/codebase-audit-report.md:191-196 (SEC-01 finding)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not change the signature of `rocket_bench::cli::execute_command(root: &Path, adapters_path: &Path, command: Command)` (called by `tests/e2e.rs`).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Running `rktb` in an untrusted repository without `HOME` set never loads `.rocket/adapters.toml` from CWD, and launching the TUI never executes adapter commands on startup unless the user explicitly passes `--auto-pull`.

Contract & Behavior:
  1. `src/cli.rs`:
     - Add `pub fn default_adapters_path_from_home(home: Option<&std::ffi::OsStr>) -> Option<PathBuf>`: returns `Some(PathBuf::from(home).join(".config/rocket-bench/adapters.toml"))` when `home` is `Some(h)` and `!h.is_empty()`, and `None` otherwise (no CWD `.rocket/adapters.toml` fallback).
     - Change `pub fn default_adapters_path() -> Option<PathBuf>` to delegate to `default_adapters_path_from_home(std::env::var_os("HOME").as_deref())`.
     - Add `#[arg(long, global = true, default_value_t = false)] pub auto_pull: bool` to `Cli`.
     - In `execute_command`: for `Command::Push` and `Command::Pull`, if `adapters_path.as_os_str().is_empty()`, return `Err(RbError::NotFound("no adapters file configured; set HOME or pass --adapters-file".into()))` before invoking `adapter::load_adapters_file`.
  2. `src/main.rs`:
     - Resolve `let adapters_path: Option<PathBuf> = cli.adapters_file.or_else(rocket_bench::cli::default_adapters_path);`.
     - For `Some(command)`: pass `adapters_path.as_deref().unwrap_or_else(|| std::path::Path::new(""))` to `execute_command`.
     - For `None` (TUI): pass `adapters_path.as_deref()` and `cli.auto_pull` to `rocket_bench::tui::run_tui`.
  3. `src/tui/terminal.rs`:
     - Update `pub fn run_tui(root: &Path, theme_dirs: &[PathBuf], adapters_path: Option<&Path>, poll_interval: Option<Duration>, auto_pull: bool) -> RbResult<()>`.
     - Add `pub(crate) fn should_startup_pull(auto_pull: bool, active_adapters: &[String], adapters_path: Option<&Path>) -> bool`: returns `true` iff `auto_pull` is `true`, `!active_adapters.is_empty()`, and `adapters_path.is_some()`.
     - In `run_tui`: only call `app.sync_pull(path)` on startup when `should_startup_pull(...)` is `true`.
     - Update `process_pending_sync(app: &mut App, adapters_path: Option<&Path>)`: when `adapters_path` is `None`, set `app.status_message` to `"No adapters file configured (set HOME or pass --adapters-file)"` without running any adapter command.
     - Update `run_event_loop`: periodic `poll_interval` sync runs only when `adapters_path` is `Some(path)` (and `poll_interval` is `Some(...)` via explicit `RKTB_POLL_INTERVAL_SECS`).

Must still work:
  - `rktb init`, `rktb audit`, `rktb export` succeed even when `HOME` is unset and `--adapters-file` is omitted.
  - `rktb push` / `rktb pull` with `--adapters-file <path>` or `HOME` set continue to work identically; all existing `tests/e2e.rs` tests pass unchanged.
  - Manual TUI sync (`r`/`S`/`p`) and explicit `RKTB_POLL_INTERVAL_SECS` polling continue to work when an adapters path is available.

Drops:
  - CWD fallback to `.rocket/adapters.toml` when `HOME` is unset or empty.
  - Unconditional adapter `sync_pull` on TUI launch when `--auto-pull` is not passed.

Tests:
  - `default_adapters_path_from_home_rejects_missing_or_empty_home` (`src/cli.rs`): call `default_adapters_path_from_home(None)`, `default_adapters_path_from_home(Some(OsStr::new("")))`, and `default_adapters_path_from_home(Some(OsStr::new("/home/testuser")))` -> `None`, `None`, and `Some("/home/testuser/.config/rocket-bench/adapters.toml")`.
  - `execute_command_pull_errors_when_adapters_path_empty` (`src/cli.rs`): init workspace in tempdir, call `execute_command(dir.path(), Path::new(""), Command::Pull { adapter: None })` -> `Err(RbError::NotFound(_))` mentioning `--adapters-file`.
  - `startup_pull_requires_auto_pull_flag_and_adapters_path` (`src/tui/terminal.rs`): verify `should_startup_pull` returns `false` when `auto_pull == false`, `false` when `adapters_path.is_none()`, `false` when `active_adapters` is empty, and `true` only when all three hold; also verify `process_pending_sync` with `None` sets the status message without panicking.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn default_adapters_path_from_home\b' src/cli.rs && grep -qE 'pub auto_pull: bool' src/cli.rs && grep -qE 'fn should_startup_pull\b' src/tui/terminal.rs && grep -qE 'fn default_adapters_path_from_home_rejects_missing_or_empty_home\b' src/cli.rs && grep -qE 'fn startup_pull_requires_auto_pull_flag_and_adapters_path\b' src/tui/terminal.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 16C: Harden Adapter Subprocess I/O, Timeout, and Output Bounds (`BUG-0019`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 16C: Harden run_command_with_stdin in src/adapter.rs with concurrent stdin/stdout/stderr streaming, execution timeout, and bounded output buffers (BUG-0019).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/adapter.rs
READ_ONLY_REFS:
  - src/error.rs:1-45 (RbError::Adapter)
  - docs/codebase-audit-report.md:197-202 (SEC-02 finding)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No `unsafe` code (`unsafe_code = "forbid"` in Cargo.toml) and no new external crate dependencies.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Adapter subprocesses cannot deadlock on large concurrent stdin/stdout payloads, hang indefinitely, or exhaust host memory via unbounded output.

Contract & Behavior:
  1. `src/adapter.rs`:
     - Export `pub const DEFAULT_COMMAND_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);`
     - Export `pub const MAX_COMMAND_OUTPUT_BYTES: usize = 4 * 1024 * 1024;`
     - Implement internal `run_command_with_limits(spec: &CommandSpec, workdir: &Path, stdin_payload: &str, timeout: std::time::Duration, max_output_bytes: usize) -> RbResult<String>` and have `run_command_with_stdin` delegate to it using `DEFAULT_COMMAND_TIMEOUT` and `MAX_COMMAND_OUTPUT_BYTES`.
     - Concurrent I/O: stream `stdin_payload` on a dedicated thread (ignoring `BrokenPipe` if child exits early, closing `stdin` on completion) while concurrently reading `stdout` and `stderr` on separate threads so pipe buffers never deadlock even when both stdin and stdout exceed 64 KiB.
     - Bounded output: each output reader caps collection at `max_output_bytes` bytes (reading at most `max_output_bytes + 1` bytes via `Read::take` to detect overflow without unbounded allocation). If either `stdout` or `stderr` exceeds `max_output_bytes`, kill and reap the child if still running and return `Err(RbError::Adapter(...))` containing `"output exceeded"`.
     - Timeout enforcement: poll `child.try_wait()` until the child exits or `timeout` elapses. On timeout, call `child.kill()`, reap via `child.wait()`, join reader/writer threads, and return `Err(RbError::Adapter(...))` containing `"timed out"`.
     - Non-zero exit: preserve existing `Err(RbError::Adapter(...))` formatting with exit status and trimmed `stderr`.

Must still work:
  - All existing `src/adapter.rs` and `tests/e2e.rs` push/pull adapter tests continue to pass unchanged.

Drops: none

Tests:
  - `command_large_stdin_and_stdout_does_not_deadlock` (`src/adapter.rs`): send a 200 KiB payload through `run_command_with_limits` to a command that echoes stdin to stdout (e.g. `cat` on Unix) with a 5s timeout and 1 MiB limit -> returns `Ok(output)` matching the full 200 KiB payload.
  - `command_timeout_kills_stalled_process` (`src/adapter.rs`): run a sleeping command (e.g. `sleep 5`) via `run_command_with_limits` with a 100ms timeout -> returns `Err(RbError::Adapter(msg))` where `msg` contains `"timed out"`.
  - `command_output_limit_rejects_oversized_stdout` (`src/adapter.rs`): run a command writing >512 bytes to stdout with `max_output_bytes = 256` -> returns `Err(RbError::Adapter(msg))` where `msg` contains `"output exceeded"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub const DEFAULT_COMMAND_TIMEOUT\b' src/adapter.rs && grep -qE 'pub const MAX_COMMAND_OUTPUT_BYTES\b' src/adapter.rs && grep -qE 'fn command_large_stdin_and_stdout_does_not_deadlock\b' src/adapter.rs && grep -qE 'fn command_timeout_kills_stalled_process\b' src/adapter.rs && grep -qE 'fn command_output_limit_rejects_oversized_stdout\b' src/adapter.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 16D: Harden Symlink Containment & Theme File Limits (`BUG-0020`, `BUG-0023`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 16D: Harden symlink containment and regular-file checks in src/storage.rs and add bounded reads plus symlinked search_dir rejection in src/theme.rs (BUG-0020, BUG-0023).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/storage.rs
  - src/theme.rs
READ_ONLY_REFS:
  - src/error.rs:1-45 (RbError::PathEscape, RbError::Io, RbError::NotFound)
  - docs/codebase-audit-report.md:203-208,218-221 (SEC-03 and SEC-06 findings)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not reject directories whose ancestor (e.g. macOS `/var` -> `/private/var`) is a symlink; only reject symlinked workspace entries or symlinked leaf `search_dirs`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Symlinks escaping `.rocket/` (including dangling symlinks) cannot be read or written by `storage.rs`, and `theme.rs` caps `.ron` reads and refuses symlinked theme search directories.

Contract & Behavior:
  1. `src/storage.rs` (`BUG-0020`):
     - In `ensure_contained(base: &Path, candidate: &Path) -> RbResult<PathBuf>`: check `resolved.symlink_metadata()` instead of `resolved.exists()`. When `symlink_metadata()` succeeds, canonicalize `resolved` and verify `canon_target.starts_with(&canon_base)`; if `resolved` is a dangling symlink (so `canonicalize` fails) or resolves outside `canon_base`, return `Err(RbError::PathEscape(candidate.to_path_buf()))`.
     - In `load_project(root: &Path) -> RbResult<Project>`:
       - Verify `.rocket` itself is contained within `root` (or return `RbError::NotFound` if `.rocket` / `project.toml` is absent).
       - Validate `project.toml` with `ensure_contained(&rocket_dir, &project_path)?` and verify it is a regular file (`is_file()`); reject escaping symlinks with `RbError::PathEscape` and non-files with `RbError::Io`.
       - Validate `.rocket/components` with `ensure_contained(&rocket_dir, &components_dir)?` when present.
       - For each `*.toml` entry in `.rocket/components`: validate with `ensure_contained(&components_dir, &path)?` (rejecting escaping/dangling symlinks with `RbError::PathEscape`), and skip non-regular-file entries (such as an in-bounds directory named `something.toml`) instead of aborting with `IsADirectory`.
       - For companion `{component.id}.md`: continue validating with `ensure_contained(&components_dir, ...)?` and ensure a non-regular file is rejected.
  2. `src/theme.rs` (`BUG-0023`):
     - Export `pub const MAX_THEME_FILE_BYTES: u64 = 256 * 1024;`
     - In `load_theme_file(path: &Path) -> RbResult<Theme>`: open the file and read at most `MAX_THEME_FILE_BYTES + 1` bytes via `std::io::Read::take`; if more than `MAX_THEME_FILE_BYTES` bytes are read, return `Err(RbError::Io { path: path.to_path_buf(), source })` with `io::ErrorKind::InvalidData` mentioning the size limit.
     - In `resolve_theme(theme_name: &str, search_dirs: &[PathBuf]) -> RbResult<Theme>`: before scanning a `dir` in `search_dirs`, check `std::fs::symlink_metadata(dir)`. If `dir` itself is a symlink (`file_type().is_symlink()`), return `Err(RbError::PathEscape(dir.to_path_buf()))`. Also check candidate `symlink_metadata()` so dangling symlinks are not silently ignored if they escape.
     - In `list_available_themes(search_dirs: &[PathBuf]) -> Vec<String>`: check `std::fs::symlink_metadata(dir)` and skip any `dir` where `file_type().is_symlink()` is `true`.

Must still work:
  - Normal `.rocket/` workspaces and non-symlinked theme directories (including under tempdirs whose system ancestor may be a symlink) load, save, and list themes identically.

Drops: none

Tests:
  - `storage_load_project_rejects_symlinked_project_and_component_toml` (`src/storage.rs`, `#[cfg(unix)]`): symlink `.rocket/project.toml` to an outside file -> `load_project` returns `Err(RbError::PathEscape(_))`; symlink `.rocket/components/evil.toml` to an outside file -> `load_project` returns `Err(RbError::PathEscape(_))`; dangling symlink `.rocket/components/ghost.toml` -> `Err(RbError::PathEscape(_))`; in-bounds directory `.rocket/components/dir.toml` -> skipped cleanly.
  - `theme_load_rejects_oversized_ron_and_symlinked_search_dir` (`src/theme.rs`): file larger than `MAX_THEME_FILE_BYTES` -> `load_theme_file` returns `Err(RbError::Io { .. })`; (`#[cfg(unix)]`) symlinked `search_dir` -> `resolve_theme` returns `Err(RbError::PathEscape(_))` and `list_available_themes` ignores themes inside it.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub const MAX_THEME_FILE_BYTES\b' src/theme.rs && grep -qE 'fn storage_load_project_rejects_symlinked_project_and_component_toml\b' src/storage.rs && grep -qE 'fn theme_load_rejects_oversized_ron_and_symlinked_search_dir\b' src/theme.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 16E: Quote-Aware `$EDITOR` Command Parsing (`BUG-0021`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 16E: Replace whitespace-only splitting in parse_editor_command (src/tui/terminal.rs) with quote-aware argument parsing supporting paths with spaces (BUG-0021).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/terminal.rs
READ_ONLY_REFS:
  - src/tui/terminal.rs:68-105 (parse_editor_command, suspend_for_editor)
  - docs/codebase-audit-report.md:209-212 (SEC-04 finding)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not invoke a shell (`sh -c`); `suspend_for_editor` must continue executing `Command::new(&program).args(&args)`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `$EDITOR` values containing quoted paths or arguments with spaces (e.g. `"/path/with spaces/code" --wait`) parse into the intended executable path and argument vector without invoking a shell.

Contract & Behavior:
  1. `src/tui/terminal.rs`:
     - Update `parse_editor_command(editor_value: Option<&str>) -> (String, Vec<String>)` to tokenize with quote awareness:
       - Single quotes (`'...'`): preserve spaces, backslashes, and double quotes literally until the closing `'`.
       - Double quotes (`"..."`): preserve spaces and single quotes; unescape `\"` and `\\` inside double quotes.
       - Outside quotes: split tokens on ASCII whitespace; backslash escapes the next character (e.g. `\ ` stays inside the token).
       - Adjacent quoted and unquoted segments join into one token (e.g. `--flag="a b"` -> `--flag=a b`).
       - Unclosed quotes do not panic; flush the accumulated token gracefully.
       - `None`, empty, or whitespace-only values still return `("vi".to_string(), Vec::new())`.

Must still work:
  - Simple `$EDITOR` values (`vim`, `code --wait`, `nano -w`) parse identically to before.
  - All existing `src/tui/terminal.rs` tests pass unchanged.

Drops: none

Tests:
  - `parse_editor_command_preserves_quoted_paths_with_spaces` (`src/tui/terminal.rs`): verify `Some("\"/path/with spaces/code\" --wait")` -> `("/path/with spaces/code", ["--wait"])`, `Some("'/opt/my editor/bin' -n")` -> `("/opt/my editor/bin", ["-n"])`, and `Some("/opt/my\\ editor/bin --flag=\"a b\"")` -> `("/opt/my editor/bin", ["--flag=a b"])`.
  - `parse_editor_command_handles_unclosed_quotes_and_defaults` (`src/tui/terminal.rs`): verify `None` and `Some("   ")` return `("vi", [])`, and an unclosed quote like `Some("\"/path/with spaces/code")` does not panic and returns `("/path/with spaces/code", [])`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn parse_editor_command_preserves_quoted_paths_with_spaces\b' src/tui/terminal.rs && grep -qE 'fn parse_editor_command_handles_unclosed_quotes_and_defaults\b' src/tui/terminal.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 16F: Sanitize Control Characters in Modal Input & TUI Rendering (`BUG-0022`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 16F: Reject control characters in modal text input and strip C0/C1 control characters from rendered TUI and canvas text (BUG-0022).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/modal.rs
  - src/tui/ui.rs
  - src/tui/canvas.rs
READ_ONLY_REFS:
  - src/tui/modal.rs:355-370 (is_printable_char)
  - src/tui/ui.rs:90-125 (render_header)
  - src/tui/canvas.rs:610-670 (edge label & card rendering)
  - docs/codebase-audit-report.md:213-217 (SEC-05 finding)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not alter normal Unicode/ASCII printable text or line splitting (`.lines()`) in markdown bodies.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Untrusted strings from `.rocket/` files, external adapters, or terminal key events cannot inject ANSI escape sequences, BEL, CR, DEL, or C1 control characters into modal inputs or rendered TUI frames.

Contract & Behavior:
  1. `src/tui/modal.rs`:
     - Update `is_printable_char(key: KeyEvent) -> Option<char>` to reject any character where `c.is_control()` (C0 `U+0000..=U+001F`, DEL `U+007F`, and C1 `U+0080..=U+009F`).
  2. `src/tui/ui.rs`:
     - Add `pub(crate) fn sanitize_display_text(input: &str) -> String`: replaces `\t` with `' '` and removes all other characters where `c.is_control()`.
     - Apply `sanitize_display_text` to all persisted/external/dynamic strings rendered in `ui.rs`: project name, status message, component names/IDs/descriptions/tags/tech_stack/files/flags, feature titles/external IDs, external task titles/IDs, connection labels, modal text input fields, and each line of `markdown_body` (applied per line after `.lines()` so multi-line markdown layout is preserved).
  3. `src/tui/canvas.rs`:
     - Apply `crate::tui::ui::sanitize_display_text` to rendered card titles, IDs, status/progress text, and edge labels before writing characters into the ratatui buffer.

Must still work:
  - Normal ASCII and Unicode text (including `—`, `·`, `→`, box-drawing glyphs) renders unchanged in header, list, canvas, detail panel, and modals.
  - Multi-line markdown bodies in the detail panel continue to render line by line.
  - Narrow-terminal (`80x24`) rendering and long text truncation remain intact with no panics.

Drops: none

Tests:
  - `modal_rejects_control_characters_in_text_input` (`src/tui/modal.rs`): feed `KeyCode::Char('\x1b')`, `KeyCode::Char('\x07')`, `KeyCode::Char('\x7f')`, `KeyCode::Char('\u{009b}')`, and `KeyCode::Char('a')` into `ModalState::NewComponent` -> only `'a'` is appended to the active field.
  - `render_strips_control_chars_from_untrusted_text` (`src/tui/ui.rs`): build an `App` whose project name, status message, component name, feature title, and long markdown body contain `\x1b[31m`, `\r`, `\x07`, `\t`, and `\u{009b}`; render into a `TestBackend::new(80, 24)` -> assert every cell in the rendered buffer has no character where `c.is_control()`, and printable text (e.g. `"Rocket"`, `"SafeTitle"`) still appears.
  - `canvas_strips_control_chars_from_card_and_edge_labels` (`src/tui/canvas.rs`): build an `App` with two connected components whose names and edge label contain `\x1b[31m`, `\x07`, and `\u{009b}`; render canvas into a `TestBackend::new(80, 24)` -> assert no buffer cell contains any `c.is_control()` character and sanitized card/edge text renders cleanly.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub\(crate\) fn sanitize_display_text\b' src/tui/ui.rs && grep -qE 'fn modal_rejects_control_characters_in_text_input\b' src/tui/modal.rs && grep -qE 'fn render_strips_control_chars_from_untrusted_text\b' src/tui/ui.rs && grep -qE 'fn canvas_strips_control_chars_from_card_and_edge_labels\b' src/tui/canvas.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 17A: Error Variant Cleanup & CLI Validation Fixes

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 17A: Clean up RbError variant overloading and fix CLI exit code, env parsing, and export --component validation (`TASK-0072`, `BUG-0046`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/error.rs
  - src/cli.rs
  - src/theme.rs
  - src/main.rs
READ_ONLY_REFS:
  - src/export.rs (export_component_manifest_toml, export_roadmap_markdown, export_project_json)
  - tests/e2e.rs (existing CLI assertions)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not rename RbError itself or change existing variant names other than JsonSerialize -> Json.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Eliminate overloaded RbError variants and fix CLI exit-code truncation, silent RKTB_POLL_INTERVAL_SECS parse failures, and export --component flag handling.

Contract & Behavior:
  1. `src/error.rs`:
     - Add `InvalidArgument(String)` (`#[error("invalid argument: {0}")]`) and `Validation(String)` (`#[error("validation error: {0}")]`) to `RbError`.
     - Rename `RbError::JsonSerialize(#[from] serde_json::Error)` to `RbError::Json(#[from] serde_json::Error)` with display `#[error("JSON error: {0}")]`.
  2. `src/theme.rs`:
     - In `validate_theme_name`, return `RbError::Validation(...)` instead of `RbError::PathEscape(...)` when rejecting empty names, `/`, `\`, `..`, or null bytes. Keep `RbError::PathEscape` for directory/symlink boundary escapes.
     - Update affected unit tests in `src/theme.rs` to assert `RbError::Validation`.
  3. `src/cli.rs`:
     - Return `RbError::InvalidArgument(...)` instead of `RbError::NotFound(...)` when `export --format manifest` is invoked without `--component` and when `push`/`pull` have an empty `adapters_path` (no adapters file configured).
     - When `export --format roadmap` or `export --format json` is invoked with `--component <id>`, return `Err(RbError::InvalidArgument("export --component is only supported with --format manifest".into()))` instead of silently ignoring `--component`.
     - Update affected unit tests in `src/cli.rs` to assert `RbError::InvalidArgument`.
  4. `src/main.rs`:
     - When `output.exit_code != 0`, convert without `as u8` truncation: `ExitCode::from(u8::try_from(output.exit_code).unwrap_or(1))`.
     - When `RKTB_POLL_INTERVAL_SECS` is set, if parsing as `u64` fails or yields `0`, print a warning to `stderr` (`eprintln!("warning: ignoring invalid RKTB_POLL_INTERVAL_SECS={raw:?}; expected positive integer seconds")`) and leave `poll_interval` as `None`.

Must still work:
  - `export --format manifest --component <id>` still exports the component manifest TOML.
  - `export --format roadmap` and `export --format json` without `--component` still exit `0` and emit roadmap/JSON output.
  - `resolve_theme` still rejects symlinked theme files or escaping paths with `RbError::PathEscape`.

Drops:
  - Removes `RbError::JsonSerialize` in favor of `RbError::Json`.

Tests:
  - `export_rejects_component_with_roadmap_or_json` (`src/cli.rs`): call `execute_command` with `ExportKind::Roadmap` and `component: Some("core".into())` and with `ExportKind::Json` and `component: Some("core".into())` -> both return `Err(RbError::InvalidArgument(_))`.
  - `export_manifest_requires_component_returns_invalid_argument` (`src/cli.rs`): call `execute_command` with `ExportKind::Manifest` and `component: None` -> returns `Err(RbError::InvalidArgument(_))`.
  - `resolve_theme_rejects_invalid_theme_name_with_validation` (`src/theme.rs`): call `resolve_theme` with `"../evil"` and `""` -> returns `Err(RbError::Validation(_))`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'InvalidArgument\(String\)' src/error.rs && grep -qE 'Validation\(String\)' src/error.rs && grep -qE 'Json\(#\[from\] serde_json::Error\)' src/error.rs && grep -qE 'fn export_rejects_component_with_roadmap_or_json' src/cli.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 17B: Model Serde Defaults, Storage Durability & Missing `.rocket/` Guard

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 17B: Add serde defaults and GridConfig validation in model.rs, harden storage.rs durability and load checks, and fail loudly when .rocket/ is missing on App mutations (`BUG-0033`, `BUG-0034`, `BUG-0035`, `BUG-0039`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/model.rs
  - src/storage.rs
  - src/tui/app.rs
READ_ONLY_REFS:
  - src/error.rs (RbError::Validation, RbError::AlreadyExists, RbError::Io)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not split src/tui/app.rs in this step.

[PRE_GATE]
grep -qE 'Validation\(String\)' src/error.rs

[MUTATION_SPEC]
Goal: Ensure minimal hand-authored TOMLs deserialize cleanly, 0x0 GridConfig is rejected, atomic writes and two-file component saves are durable/atomic, duplicate or mismatched component files fail load_project, and App mutations never silently drop disk persistence when .rocket/ is missing.

Contract & Behavior:
  1. `src/model.rs`:
     - Add `#[serde(default)]` to fields of `Component` (`name`, `kind`, `parent_id`, `description`, `relative_path`, `position`, `tags`, `tech_stack`, `files`, `flags`, `features`, `external_tasks`), `ProjectConfig` (`name`, `description`, `theme`, `active_adapters`, `grid`, `connections`), `FeatureItem` (`pushed`, `external_id`), and `Connection` (`kind`, `label`), deriving `Default` where needed. Keep `id` / `title` / `from` / `to` required or defaulted consistently so minimal TOMLs with `[id]` / `name` deserialize without failing on omitted optional lists/flags.
     - Add `pub fn validate(&self) -> RbResult<()>` on `GridConfig` returning `Err(RbError::Validation("grid dimensions must be at least 1x1".into()))` when `self.cols == 0 || self.rows == 0`.
  2. `src/storage.rs`:
     - Call `config.grid.validate()?` in `save_project_config` and `load_project`.
     - In `atomic_write`: create temp files using `OpenOptions::new().write(true).create_new(true)` (`O_EXCL`) with a unique per-write suffix (PID + atomic counter), `sync_all()` the file before `fs::rename`, and `sync_all()` the parent directory after `fs::rename` (ignoring unsupported-fs errors such as `EINVAL`/`EACCES`/`EBADF` if directory sync is not supported).
     - In `save_component`: snapshot existing `.toml` and `.md` file bytes/existence before writing; if writing `.md` fails after `.toml` was written, restore `.toml` to its prior contents (or remove it if it did not exist) before returning the error.
     - In `load_project`: verify that each `*.toml` entry's file stem matches `component.id` (returning `Err(RbError::Validation(...))` on mismatch) and reject duplicate `component.id` values across files with `Err(RbError::AlreadyExists(...))`.
  3. `src/tui/app.rs`:
     - Remove all `if self.root.join(ROCKET_DIR).exists()` bypasses around `save_component`, `save_project_config`, and `delete_component`. Persistent mutations must attempt disk persistence and roll back in-memory state + surface the error (`status_message` / modal error / `Err`) if `.rocket/` is missing or persistence fails.
     - Update any existing `App` unit tests that invoke persistent mutations without `.rocket/` to initialize a workspace via `init_workspace` first (except tests specifically verifying missing-`.rocket/` failure).

Must still work:
  - Existing valid `.rocket/project.toml` and `.rocket/components/*.toml` workspaces load and save identically.
  - All existing `App` unit tests and `tests/e2e.rs` integration tests pass.

Drops:
  - Removes silent in-memory-only fallback when `.rocket/` is absent during `App` mutations.

Tests:
  - `minimal_toml_deserializes_with_defaults_and_zero_grid_rejected` (`src/model.rs`): deserialize a `Component` TOML with only `id = "c1"` and a `ProjectConfig` TOML with `name = "p"` -> succeeds with default fields; call `GridConfig { cols: 0, rows: 4 }.validate()` -> returns `Err(RbError::Validation(_))`.
  - `load_project_rejects_duplicate_ids_and_stem_mismatch` (`src/storage.rs`): write `a.toml` with `id = "b"` in `.rocket/components/` -> `load_project` returns `Err(RbError::Validation(_))`; write `a.toml` and `b.toml` both with `id = "a"` -> `load_project` returns `Err(_)`.
  - `mutation_errors_when_rocket_dir_missing` (`src/tui/app.rs`): construct `App` pointing to a temp dir without `.rocket/`, attempt a component create/edit/move/delete -> persistence fails, in-memory `project` is unchanged, and error is surfaced.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn validate\(&self\) -> RbResult<\(\)>' src/model.rs && grep -qE 'create_new\(true\)' src/storage.rs && grep -qE 'fn load_project_rejects_duplicate_ids_and_stem_mismatch' src/storage.rs && grep -qE 'fn mutation_errors_when_rocket_dir_missing' src/tui/app.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 17C: Structural Audit Checks & Escaped Export Output

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 17C: Expand audit_project structural checks and fix export.rs manifest fields, Markdown escaping, and JSON trailing newline (`BUG-0038`, `BUG-0044`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/audit.rs
  - src/export.rs
READ_ONLY_REFS:
  - src/model.rs (Project, Component, Connection, EdgeKind, GridConfig, GridPos)
  - tests/e2e.rs (audit and export tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Detect all structural graph/grid/hierarchy defects in audit_project and produce complete, safely escaped manifest, Markdown roadmap, and JSON exports.

Contract & Behavior:
  1. `src/audit.rs`:
     - Add `FindingKind` variants: `DuplicateComponentId`, `InvalidParent`, `SelfConnection`, `InvalidGrid`, and `HierarchyDrift`.
     - Update `audit_project` to emit `FindingSeverity::Error` for:
       * Duplicate `component.id` values (`DuplicateComponentId`).
       * Dangling `parent_id` referencing a non-existent component (`InvalidParent`).
       * Cycles in `parent_id` chains, including self-parenting (`InvalidParent`).
       * Self-connections where `conn.from == conn.to` (`SelfConnection`).
       * `GridConfig` with `cols == 0 || rows == 0`, out-of-bounds top-level `GridPos` (`col >= grid.cols || row >= grid.rows`), or overlapping `GridPos` among top-level components or among siblings under the same `parent_id` (`InvalidGrid`).
     - Emit `FindingSeverity::Warning` when `EdgeKind::Contains` connections and `parent_id` disagree (e.g., `Contains` edge `parent -> child` without matching `child.parent_id == Some(parent)`, or vice versa) (`HierarchyDrift`).
  2. `src/export.rs`:
     - Add `pub parent_id: Option<String>` and `pub position: GridPos` to `ComponentManifestExport`.
     - Exclude `EdgeKind::Contains` edges from `ComponentManifestExport::dependencies` (`conn.from == component_id && conn.kind != EdgeKind::Contains`).
     - In `export_roadmap_markdown`, escape `|` -> `\|`, replace `\r`/`\n` with spaces, and escape backticks `` ` `` -> `` \` `` in interpolated `project.config.name`, `component.id`, `component.name`, `feature.id`, and `feature.title`.
     - Ensure `export_project_json` ends with a trailing `\n`.

Must still work:
  - Existing `UntrackedComponent`, `UnpushedFeatures`, and `DanglingConnection` findings and severities remain unchanged.
  - `export_project_json` output remains valid JSON parseable by `serde_json::from_str`.

Drops: none

Tests:
  - `audit_detects_parent_cycle_and_grid_overlap` (`src/audit.rs`): build a `Project` with a 2-node `parent_id` cycle, a dangling `parent_id`, a duplicate component ID, a self-connection, overlapping `GridPos`, and `Contains`/`parent_id` drift -> `audit_project` reports `DuplicateComponentId`, `InvalidParent`, `SelfConnection`, `InvalidGrid`, and `HierarchyDrift`.
  - `export_manifest_includes_hierarchy_and_excludes_contains` (`src/export.rs`): export a child component with `parent_id`, `GridPos`, a `Contains` edge, and a `DependsOn` edge -> TOML includes `parent_id` and `position` and `dependencies` contains only `DependsOn`.
  - `export_roadmap_escapes_markdown_cells` (`src/export.rs`): export a project whose component name and feature title contain `|`, `\n`, and `` ` `` -> Markdown table cells are single-line with escaped `\|` and `` \` ``; `export_project_json` ends with `\n`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'DuplicateComponentId' src/audit.rs && grep -qE 'SelfConnection' src/audit.rs && grep -qE 'pub parent_id: Option<String>' src/export.rs && grep -qE 'fn audit_detects_parent_cycle_and_grid_overlap' src/audit.rs && grep -qE 'fn export_roadmap_escapes_markdown_cells' src/export.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 17D: Consolidated Adapter Sync, Multi-Adapter Fixes & Zero-Clone Staging

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 17D: Consolidate CLI/TUI adapter sync orchestration in adapter.rs, fix multi-adapter reconcile/push/UTF-8/MarkdownRoadmap bugs, and avoid full Project deep clones (`TASK-0070`, `TASK-0076`, `BUG-0036`, `BUG-0037`, `BUG-0045`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/adapter.rs
  - src/cli.rs
  - src/tui/app.rs
READ_ONLY_REFS:
  - src/storage.rs (save_component, validate_component_id)
  - src/export.rs (export_component_manifest_toml, export_roadmap_markdown, export_project_json)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not split src/tui/app.rs in this step.

[PRE_GATE]
grep -qE 'fn load_project_rejects_duplicate_ids_and_stem_mismatch' src/storage.rs

[MUTATION_SPEC]
Goal: Unify CLI and TUI adapter sync in src/adapter.rs with staged persistence, zero full-Project deep clones, accurate multi-adapter reconciliation/push tracking, strict UTF-8 decoding, and surfaced PushResponse metadata.

Contract & Behavior:
  1. `src/adapter.rs`:
     - Add `pub fn sync_pull_project(project: &mut Project, root: &Path, adapters_path: &Path, adapter_filter: Option<&str>) -> RbResult<PullSyncReport>` and `pub fn sync_push_project(project: &mut Project, root: &Path, adapters_path: &Path, component_ids: &[String], adapter_filter: Option<&str>) -> RbResult<PushSyncReport>`.
     - In `sync_pull_project`: serialize `export_project_json(project)` once and pass that payload to each active pull adapter instead of re-serializing per adapter; deduplicate `updated_ids` via `HashSet` (no `Vec::contains` linear scan); avoid cloning `Project` (including all `markdown_body` strings) by staging only affected components (or mutating/persisting via `save_component` cleanly without full `Project::clone()`).
     - Fix `reconcile_status` (`BUG-0036`): merge `external_tasks` across adapters and duplicate `component_id` entries within a response by upserting on `external_id` instead of overwriting `component.external_tasks = entry.tasks.clone()`; count each updated component once per response via `HashSet`; only auto-link `feature.external_id.is_none()` by title when exactly one task matches `feature.title` (or when `external_id` matches).
     - Fix `push_unpushed_features` (`BUG-0037`): record `feature.pushed = true` and `external_id` immediately per feature/adapter completion (persisting partial progress on error so retries do not re-push already-pushed features), and retain `external_id` from secondary adapters if earlier adapters returned `None`.
     - Fix `run_push_component` & `run_command_with_limits` (`BUG-0045`): validate `project.component(component_id).ok_or_else(|| RbError::NotFound(...))?` for `ExportFormat::MarkdownRoadmap` as well as `TomlManifest` and `Json`; decode `stdout` with `String::from_utf8(stdout_bytes)` returning `Err(RbError::Adapter(...))` on invalid UTF-8 instead of lossy `U+FFFD`.
     - Surface `PushResponse` (`external_id`, `message`) in `PushSyncReport`.
  2. `src/cli.rs` & `src/tui/app.rs`:
     - Route `Command::Push`, `Command::Pull`, `App::sync_pull`, and `App::sync_push_selected` through `adapter::sync_pull_project` and `adapter::sync_push_project`.
     - Surface `PushResponse` (`external_id` / `message`) in CLI stdout and TUI `status_message`, and remove `Project::clone()` from `App::sync_pull` and `App::sync_push_selected`.

Must still work:
  - `App::sync_pull` and `App::sync_push_selected` return friendly status messages when `active_adapters` is empty or no component is selected.
  - Existing adapter E2E tests in `tests/e2e.rs` and unit tests in `src/adapter.rs` and `src/cli.rs` pass.

Drops: none

Tests:
  - `reconcile_status_merges_multi_adapter_tasks_without_clobbering` (`src/adapter.rs`): reconcile two responses for the same component -> both adapters' `external_tasks` are retained and `components_updated` counts unique components.
  - `push_unpushed_features_records_partial_progress_on_failure` (`src/adapter.rs`): push 2 features where feature #2 fails -> feature #1 is marked `pushed = true` with its `external_id` so retry skips feature #1.
  - `run_command_rejects_invalid_utf8_stdout` (`src/adapter.rs`): run a command emitting invalid UTF-8 bytes on stdout -> returns `Err(RbError::Adapter(_))`.
  - `run_push_component_markdown_roadmap_requires_existing_component` (`src/adapter.rs`): call `run_push_component` with `ExportFormat::MarkdownRoadmap` and a missing component ID -> returns `Err(RbError::NotFound(_))`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn sync_pull_project' src/adapter.rs && grep -qE 'pub fn sync_push_project' src/adapter.rs && grep -qE 'from_utf8\(' src/adapter.rs && grep -qE 'fn run_command_rejects_invalid_utf8_stdout' src/adapter.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 17E: Legacy ComponentKind Preservation & Narrow Crate Surface

* **Recommended Command:** `/goal`
* **Restaged:** 1

```text
[STEP_ID]
STEP 17E: Preserve legacy ComponentKind on TUI edit unless explicitly changed and narrow over-exposed pub crate surface (`TASK-0071`, `TASK-0073`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/modal.rs
  - src/tui/app.rs
  - src/tui/mod.rs
  - src/tui/canvas.rs
  - src/tui/terminal.rs
READ_ONLY_REFS:
  - src/archetype.rs (ARCHETYPES, archetype_for)
  - tests/e2e.rs (all rocket_bench::tui::* imports)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not break any `rocket_bench::*` imports used by `src/main.rs` or `tests/e2e.rs`.

[PRE_GATE]
grep -qE 'pub fn sync_pull_project' src/adapter.rs

[MUTATION_SPEC]
Goal: Stop coercing legacy ComponentKind variants during TUI component edits when the archetype field is unchanged, and narrow internal TUI modules/types to pub(crate) while removing dead canvas exports.

Contract & Behavior:
  1. `src/tui/modal.rs` & `src/tui/app.rs`:
     - In `EditComponentForm` / `ModalState::edit_component`, store `original_kind: ComponentKind` and `initial_archetype_index: usize` (derived from `archetype_for(comp.kind).kind`).
     - When `EditComponentForm` is submitted, if `form.archetype_index == form.initial_archetype_index`, emit `form.original_kind` in `ModalAction::UpdateComponent { kind, .. }`; otherwise emit `form.selected_archetype().kind`.
  2. `src/tui/mod.rs`:
     - Narrow `modal`, `style`, and `terminal` to `pub(crate) mod` (keeping `app`, `canvas`, `ui` `pub` for `tests/e2e.rs`, and keeping `pub use terminal::{default_theme_dirs, run_tui, suspend_for_editor}`).
  3. `src/tui/terminal.rs`:
     - Narrow internal items (`TuiTerminal`, `install_panic_hook`, `restore_terminal`, `handle_event`, etc.) to `pub(crate)` while keeping `default_theme_dirs`, `run_tui`, and `suspend_for_editor` `pub`.
  4. `src/tui/app.rs`:
     - Narrow internal types not used by `main.rs` or `tests/e2e.rs` (such as `SyncRequest`) to `pub(crate)`.
  5. `src/tui/canvas.rs`:
     - Remove unused dead public exports `CELL_STRIDE_X`, `CELL_STRIDE_Y`, and `visible_grid_capacity` (keep `visible_grid_capacity_for`).

Must still work:
  - `src/main.rs` and `tests/e2e.rs` compile and pass without changing their public imports.
  - Changing the archetype in `EditComponent` modal still updates `ComponentKind` to the newly selected archetype.

Drops:
  - Removes dead public exports `CELL_STRIDE_X`, `CELL_STRIDE_Y`, and `visible_grid_capacity` from `src/tui/canvas.rs`.

Tests:
  - `edit_component_preserves_legacy_kind_when_archetype_unchanged` (`src/tui/modal.rs`): open `ModalState::edit_component` for a `ComponentKind::UiView` component, edit the name without changing archetype, press Enter -> `ModalAction::UpdateComponent` emits `kind: ComponentKind::UiView`.
  - `edit_component_updates_kind_when_archetype_changed` (`src/tui/modal.rs`): open `ModalState::edit_component` for `ComponentKind::UiView`, cycle archetype to `Logic`, press Enter -> `ModalAction::UpdateComponent` emits `kind: ComponentKind::Logic`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub\(crate\) mod modal' src/tui/mod.rs && grep -qE 'pub\(crate\) type TuiTerminal' src/tui/terminal.rs && grep -qE 'fn edit_component_preserves_legacy_kind_when_archetype_unchanged' src/tui/modal.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 17F: Split `src/tui/app.rs` & Deduplicate Grid/Path Helpers

* **Recommended Command:** `/boost`
* **Restaged:** 1

```text
[STEP_ID]
STEP 17F: Split monolithic src/tui/app.rs into focused submodules, reuse ensure_grid_contains, and deduplicate ensure_contained via storage.rs (`TASK-0069`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app.rs
  - src/tui/app/mod.rs (NEW)
  - src/tui/app/state.rs (NEW)
  - src/tui/app/grid.rs (NEW)
  - src/tui/app/actions.rs (NEW)
  - src/tui/app/sync.rs (NEW)
  - src/storage.rs
  - src/theme.rs
  - src/tui/terminal.rs
READ_ONLY_REFS:
  - src/tui/mod.rs (pub mod app; pub use app::{...})
  - tests/e2e.rs (App usage)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not alter any user-visible TUI behavior or keybindings.

[PRE_GATE]
grep -qE 'pub\(crate\) mod modal' src/tui/mod.rs

[MUTATION_SPEC]
Goal: Decompose the 3,500+ line src/tui/app.rs into focused submodules (state, grid, actions, sync) and eliminate duplicated grid-expansion and path-containment logic.

Contract & Behavior:
  1. Replace `src/tui/app.rs` with `src/tui/app/mod.rs`, `src/tui/app/state.rs`, `src/tui/app/grid.rs`, `src/tui/app/actions.rs`, and `src/tui/app/sync.rs`, preserving all `pub` and `pub(crate)` exports (`App`, `FocusColumn`, `InputMode`, `ListFilter`, `SyncRequest`, etc.) and all unit tests.
  2. In `src/tui/app/grid.rs`, consolidate all 4 duplicated grid-expansion checks so every card placement and move path reuses `ensure_grid_contains`.
  3. In `src/storage.rs`, expose `pub(crate) fn ensure_contained(base: &Path, candidate: &Path) -> RbResult<PathBuf>`.
  4. Reuse `crate::storage::ensure_contained` in `src/theme.rs`, `src/tui/terminal.rs`, and `src/tui/app/actions.rs` (markdown body loading) instead of duplicating `canonicalize` + `starts_with` + symlink checks.

Must still work:
  - All `App` public methods, `tests/e2e.rs`, and `src/tui/ui.rs` / `src/tui/canvas.rs` callers compile and pass without behavioral regressions.
  - Theme symlink rejection, `$EDITOR` path containment, and markdown body containment continue to reject escaping or dangling symlinks.

Drops: none

Tests:
  - All existing `App`, `storage`, `theme`, `terminal`, and `tests/e2e.rs` tests pass after the module split and helper deduplication.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && test -f src/tui/app/mod.rs && test ! -f src/tui/app.rs && grep -qE 'pub\(crate\) fn ensure_contained' src/storage.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 18 Step Blocks

### STEP 18A: Prune Stale Pulled Tasks & Enforce Global Grid Audit Checks

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0054`, `BUG-0056`

```text
[STEP_ID]
STEP 18A: Prune stale deleted external tasks during adapter status reconciliation and enforce global grid bounds/overlap checks in `audit_project`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/adapter.rs
  - src/audit.rs
READ_ONLY_REFS:
  - src/model.rs:1-165 (Project, Component, GridConfig, GridPos, ExternalTaskRef, FeatureItem)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not alter adapter CLI framing or `sync_push_project`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Pulling status from one or more adapters removes stale external tasks that were deleted or moved off a component, and `audit_project` detects out-of-bounds sub-components and cross-parent grid overlaps on the shared canvas grid.

Contract & Behavior:
  1. `src/adapter.rs`:
     - Add `pub fn reconcile_status_batch(project: &mut Project, responses: &[PullStatusResponse]) -> ReconcileSummary`.
     - For every component mentioned in at least one `PulledComponentStatus` entry across `responses`, merge all pulled tasks across all matching entries/responses (deduplicating/upserting by `external_id`, with later entries overriding earlier ones on duplicate `external_id`), and **replace** `component.external_tasks` with that merged list so any previously stored task absent from all responses in the batch (including when an adapter returns `tasks: []`) is pruned.
     - Link `component.features` against the component's merged tasks using the existing rule (`external_id` exact match first; otherwise unique `title` match across the merged tasks), updating `feature.pushed = true` and `feature.external_id = Some(...)` and counting `summary.features_linked`.
     - Leave components not mentioned in any response in `responses` completely untouched.
     - Have `pub fn reconcile_status(project: &mut Project, response: &PullStatusResponse) -> ReconcileSummary` delegate to `reconcile_status_batch(project, std::slice::from_ref(response))`.
     - Have `sync_pull_project` call `reconcile_status_batch(project, &responses)` once instead of calling `reconcile_status` in a loop.
  2. `src/audit.rs`:
     - In `audit_project`, run the `grid_valid` bounds check (`component.position.col >= grid.cols || component.position.row >= grid.rows` -> `FindingSeverity::Error`, `FindingKind::InvalidGrid`) for **all** components regardless of whether `component.parent_id` is `Some` or `None` (remove the `else if` coupling to `parent_id`).
     - Key `occupied_positions` globally by `component.position` (`HashMap<GridPos, &str>`) so any two components sharing the same `GridPos` on the global canvas grid (top-level vs. top-level, parent vs. child, or sub-components of different parents) emit `FindingSeverity::Error` with `FindingKind::InvalidGrid`.

Must still work:
  - Multi-adapter `sync_pull_project` merges tasks from all active pull adapters without one adapter clobbering another's tasks.
  - Rollback of `external_tasks` and `features` on `save_component` failure in `sync_pull_project` remains intact.
  - All existing `audit_project` checks (`UntrackedComponent`, `UnpushedFeatures`, `DanglingConnection`, `SelfConnection`, `InvalidParent`, `HierarchyDrift`, `InvalidGrid` for `0x0` grid) continue to pass.

Drops:
  - Calling `reconcile_status` sequentially across two separate calls no longer accumulates tasks across calls; multi-adapter merging uses `reconcile_status_batch`.
  - Scoped per-parent grid overlap partitioning in `audit_project` is replaced by global canvas grid overlap detection.

Tests:
  - `reconcile_status_prunes_deleted_and_empty_tasks`: component starts with external tasks `T-1` and `T-2`; `reconcile_status` with only `T-2` removes `T-1`, then `reconcile_status` with `tasks: []` clears `external_tasks` to empty; an unmentioned sibling component retains its existing tasks.
  - `reconcile_status_merges_multi_adapter_tasks_without_clobbering`: updated to call `reconcile_status_batch(&mut project, &[response_a, response_b])` and verify tasks from both adapters are merged while a pre-existing stale task absent from both responses is pruned.
  - `audit_flags_sub_component_out_of_bounds_and_cross_parent_overlap`: project with `4x4` grid has a sub-component at `(5, 0)` (flagged `InvalidGrid` out-of-bounds) and a second sub-component under another parent sharing `(0, 0)` with a top-level component (flagged `InvalidGrid` overlap).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn reconcile_status_batch\b' src/adapter.rs && grep -qE 'fn reconcile_status_prunes_deleted_and_empty_tasks\b' src/adapter.rs && grep -qE 'fn audit_flags_sub_component_out_of_bounds_and_cross_parent_overlap\b' src/audit.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 18B: Stateful List Scrolling, Detail Scroll Clamping, GapsOnly Clamp & Cycle Visibility

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0024`, `BUG-0027`, `BUG-0028`, `BUG-0040`

```text
[STEP_ID]
STEP 18B: Enable stateful component list scrolling, clamp `detail_scroll` and reset it on selection change, clamp selection after `UpdateComponent` under `GapsOnly`, and keep disconnected `parent_id` cycle members visible.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app/state.rs
  - src/tui/app/actions.rs
  - src/tui/ui.rs
  - src/tui/app/mod.rs
READ_ONLY_REFS:
  - src/tui/canvas.rs:547-580 (render_canvas usage of visible_component_indices)
  - src/model.rs:1-165 (Project, Component, CardStatus)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change modal schemas or canvas edge routing in this step.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Long component lists scroll with selection, `detail_scroll` stays clamped to wrapped content height and resets whenever selection changes, editing a gap component under `GapsOnly` never leaves `selected_index` out of bounds, and components in a `parent_id` cycle remain visible.

Contract & Behavior:
  1. `src/tui/app/state.rs`:
     - Add `pub list_state: ratatui::widgets::ListState` (initialized to `ListState::default()`) and `pub last_detail_max_scroll: Option<u16>` (initialized to `None`) to `App`.
     - In `visible_component_indices()`, after traversing all top-level roots (`parent_id.is_none()` or missing parent), iterate any remaining unvisited indices in `self.project.components` and call `push_visible_component` so disconnected `parent_id` cycles (e.g., `A -> B -> A`) remain visible in both list and canvas without infinite recursion.
     - In `clamp_selection()`, record the selected component ID before clamping (using `selected_index` against the current visible list if in bounds, or `None` if out of bounds) and compare with the selected component ID after clamping; if the selected component changed or the visible list is empty, reset `self.detail_scroll = 0`.
  2. `src/tui/app/actions.rs`:
     - In `ModalAction::UpdateComponent`, call `self.clamp_selection()` after updating `self.project.components[comp_idx]` so removing the last visible `Gap` under `ListFilter::GapsOnly` clamps `selected_index` safely.
     - In `handle_direction_key` (`FocusColumn::Detail`, `Direction::Down`), increment `self.detail_scroll` clamped to `max` when `self.last_detail_max_scroll` is `Some(max)` (and `saturating_add(1)` when `None`).
  3. `src/tui/ui.rs`:
     - Update `render_component_list` to take `app: &mut App`. When `visible.is_empty()`, call `app.list_state.select(None)` and render the empty paragraph. Otherwise, call `app.list_state.select(Some(app.selected_index.min(visible.len() - 1)))` and render the `List` via `frame.render_stateful_widget(list, area, &mut app.list_state)` so moving selection past the visible height scrolls the viewport to keep the selected row on screen.
     - Update `render_detail_panel` to take `app: &mut App`. When no component is selected, set `app.last_detail_max_scroll = Some(0)` and `app.detail_scroll = 0`. Otherwise, compute wrapped line count for `inner_width = area.width.saturating_sub(2)` using `Paragraph::line_count(inner_width)` and `inner_height = usize::from(area.height.saturating_sub(2))`, compute `max_scroll = u16::try_from(total_lines.saturating_sub(inner_height)).unwrap_or(u16::MAX)`, store `app.last_detail_max_scroll = Some(max_scroll)`, clamp `app.detail_scroll = app.detail_scroll.min(max_scroll)`, and apply `.scroll((app.detail_scroll, 0))`.

Must still work:
  - Existing `App` headless unit tests that press `j` in `FocusColumn::Detail` before any render still observe `app.detail_scroll == 1`.
  - Existing list selection styling, narrow-width (`80x24`) truncation with long names, expand/collapse glyphs (`▸`/`▾`), and `GapsOnly` toggle continue to render cleanly.

Drops: none

Tests:
  - `component_list_scrolls_selection_into_view_on_overflow` (in `src/tui/ui.rs`): render an `80x12` frame with 20 components and `selected_index = 18` -> `app.list_state.offset() > 0` and the selected component's name appears inside the left column's rendered cells.
  - `detail_scroll_clamps_to_wrapped_height_and_resets_on_clamp_selection` (in `src/tui/ui.rs`): render detail panel at `80x24` with long markdown text, press `j` 500 times -> `app.detail_scroll == app.last_detail_max_scroll.unwrap()` (`< 500`); then collapse/filter so `clamp_selection` changes the active component -> `app.detail_scroll == 0`.
  - `update_component_clamps_selection_under_gaps_only` (in `src/tui/app/mod.rs`): under `ListFilter::GapsOnly` with 2 gap components and `selected_index = 1`, submit `ModalAction::UpdateComponent` adding a feature to the second component -> `app.selected_index == 0` and `app.selected_component().is_some()`.
  - `visible_component_indices_includes_disconnected_parent_cycle` (in `src/tui/app/mod.rs`): project with `alpha.parent_id = Some("beta")` and `beta.parent_id = Some("alpha")` -> `visible_component_indices()` includes both indices without looping.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub list_state:' src/tui/app/state.rs && grep -qE 'render_stateful_widget' src/tui/ui.rs && grep -qE 'fn component_list_scrolls_selection_into_view_on_overflow\b' src/tui/ui.rs && grep -qE 'fn update_component_clamps_selection_under_gaps_only\b' src/tui/app/mod.rs && grep -qE 'fn visible_component_indices_includes_disconnected_parent_cycle\b' src/tui/app/mod.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 18C: Hierarchy Contains Sync, Atomic Multi-File Rollbacks & Grid Proximity Safety

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0025`, `BUG-0026`, `BUG-0029`, `BUG-0042`, `BUG-0055`

```text
[STEP_ID]
STEP 18C: Keep `parent_id` and `EdgeKind::Contains` synchronized on sub-component creation and connection deletion, restrict `confirm_connect` to `DependsOn`, add atomic multi-file rollbacks, and eliminate the `u16::MAX` infinite loop in `find_proximity_grid_pos`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app/actions.rs
  - src/tui/app/grid.rs
  - src/tui/app/mod.rs
READ_ONLY_REFS:
  - src/audit.rs:193-206 (HierarchyDrift check requiring Contains edge for parent_id)
  - src/storage.rs:1-140 (save_component, delete_component, save_project_config)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify modal structs or `src/audit.rs` in this step.

[PRE_GATE]
grep -qE 'pub list_state:' src/tui/app/state.rs

[MUTATION_SPEC]
Goal: Sub-component creation and `Contains` deletion never cause `HierarchyDrift`, `c` connect only toggles `DependsOn` edges, multi-file TUI mutations roll back cleanly on disk failure, and `find_proximity_grid_pos` never hangs at `u16::MAX`.

Contract & Behavior:
  1. `src/tui/app/grid.rs`:
     - Change `find_proximity_grid_pos(&self, anchor: GridPos) -> Option<GridPos>`: replace the unbounded `extra_col = extra_col.saturating_add(1)` loop with `checked_add(1)` scanning `cols..=u16::MAX` on `anchor.row`, and if exhausted scan remaining rows `0..=u16::MAX` (bounded to available cells without wrapping/stalling), returning `None` if no free `u16` cell exists. Callers handle `None` with a user-visible error message without panicking or mutating state.
     - In `resolve_visible_collisions_for`: compute all planned `(comp_idx, previous_comp, candidate_comp)` moves and the updated `candidate_config` up front. Persist moved components and `candidate_config` (when grid expanded); if any save fails, roll back all already-written moved components to their `previous_comp` and restore `self.project.config` on disk if it was written, returning the error message(s) and leaving `self.project` unchanged in memory for rolled-back items.
  2. `src/tui/app/actions.rs`:
     - In `ModalAction::CreateComponent` when `parent_id` is `Some(pid)`: append `Connection { from: pid.clone(), to: id.clone(), kind: EdgeKind::Contains, label: None }` to `candidate_config.connections` (if not already present) and always persist `candidate_config` alongside `save_component(&self.root, &comp)` (rolling back via `delete_component(&self.root, &comp.id)` if `save_project_config` fails), so newly created sub-components never trigger `FindingKind::HierarchyDrift`.
     - In `ModalAction::UpdateComponent`:
       - When `add_sub_component` is `Some(_)`, append the matching `EdgeKind::Contains` connection (`from: component_id, to: sub_id`) to `candidate_config.connections` and persist `candidate_config`.
       - Keep `previous = self.project.components[comp_idx].clone()`. Persist `candidate`, then optional `sub_comp`, then optional `candidate_config`. If saving `sub_comp` fails, roll back `candidate` via `save_component(&self.root, &previous)`. If saving `candidate_config` fails, delete `sub_comp` (if written) and roll back `candidate` via `save_component(&self.root, &previous)`. Include rollback error details if rollback fails, keep the modal open with `form.error`, and leave `self.project` unmutated.
     - In `confirm_connect`: match `conn.from == source_id && conn.to == target_id && conn.kind == EdgeKind::DependsOn` when toggling an edge so existing non-`DependsOn` edges (`DataFlow`, `Contains`, etc.) between the same pair are never accidentally deleted.
     - In `ModalAction::DeleteConnection`: when the removed edge has `kind == EdgeKind::Contains`, if component `to` has `parent_id.as_deref() == Some(from.as_str())`, clear `to.parent_id = None` and persist `save_component(&self.root, &updated_to)`; if saving `updated_to` fails, roll back `save_project_config(&self.root, &self.project.config)`, keep the modal open with `form.error`, and leave `self.project` unchanged.
     - In `ModalAction::DeleteComponent`: persist detached children (`parent_id = None`) **before** deleting the parent component; if detaching any child or saving `candidate_config` or deleting the parent fails, roll back previously detached children (and `project.config` if written) and keep the modal open with `form.error` so disk and memory stay consistent.

Must still work:
  - Creating top-level components, moving cards, expanding/collapsing sub-components, and editing connections (`UpdateConnection`) continue to work and pass all existing tests.
  - `audit_project` reports zero `HierarchyDrift` findings immediately after creating a sub-component via `a` or `UpdateComponent`.

Drops: none

Tests:
  - `find_proximity_grid_pos_terminates_at_u16_max` (in `src/tui/app/mod.rs`): grid with `cols = u16::MAX`, `rows = 1`, and a component at `(u16::MAX, 0)` -> `find_proximity_grid_pos` returns promptly (no infinite loop) with a valid free cell or `None` when full.
  - `sub_component_creation_adds_contains_edge_without_hierarchy_drift` (in `src/tui/app/mod.rs`): create sub-components via both `ModalAction::CreateComponent { parent_id: Some(...) }` and `ModalAction::UpdateComponent { add_sub_component: Some(...) }` -> matching `EdgeKind::Contains` connections are persisted and `app.audit_findings` contains no `FindingKind::HierarchyDrift`.
  - `update_component_rolls_back_on_partial_disk_failure` (in `src/tui/app/mod.rs`): force `project.toml` save failure (e.g., replace `project.toml` with a directory) while submitting `ModalAction::UpdateComponent` with `add_sub_component: Some(...)` -> parent component on disk reverts to its pre-edit state, sub-component file is removed, `app.project` is unchanged, and modal stays open.
  - `confirm_connect_only_toggles_depends_on` (in `src/tui/app/mod.rs`): project has `alpha -> beta` with `EdgeKind::DataFlow`; running `c` connect from `alpha` to `beta` adds a `DependsOn` edge while preserving the `DataFlow` edge; running `c` again removes only `DependsOn`.
  - `delete_contains_connection_clears_child_parent_id` (in `src/tui/app/mod.rs`): delete an `EdgeKind::Contains` edge via `D` -> `y` -> child's `parent_id` is cleared both in memory and on disk.
  - `delete_component_rolls_back_detached_children_on_failure` (in `src/tui/app/mod.rs`): force parent deletion or config save failure while deleting a parent with a child -> child's `parent_id` remains restored on disk and in memory.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn find_proximity_grid_pos_terminates_at_u16_max\b' src/tui/app/mod.rs && grep -qE 'fn sub_component_creation_adds_contains_edge_without_hierarchy_drift\b' src/tui/app/mod.rs && grep -qE 'fn update_component_rolls_back_on_partial_disk_failure\b' src/tui/app/mod.rs && grep -qE 'fn confirm_connect_only_toggles_depends_on\b' src/tui/app/mod.rs && grep -qE 'fn delete_contains_connection_clears_child_parent_id\b' src/tui/app/mod.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 18D: Multi-Edge E/D Selection & Consistent InputMode Guards

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0041`
* **Restaged:** 1

```text
[STEP_ID]
STEP 18D: Allow `E` and `D` modals to cycle across all candidate connections on the selected component and enforce consistent `InputMode::Navigate` guards on action keys.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/modal.rs
  - src/tui/app/actions.rs
  - src/tui/ui.rs
  - src/tui/app/mod.rs
  - tests/e2e.rs
READ_ONLY_REFS:
  - src/model.rs:40-100 (Connection, EdgeKind)
  - src/tui/app/state.rs:25-35 (InputMode)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not alter canvas routing or terminal event loop in this step.

[PRE_GATE]
grep -qE 'fn confirm_connect_only_toggles_depends_on\b' src/tui/app/mod.rs

[MUTATION_SPEC]
Goal: Users can edit or delete any outgoing/incident connection on a component with multiple edges (not only the first), and pressing action/modal hotkeys while in `MoveCard` or `Connect` mode cannot corrupt mode state.

Contract & Behavior:
  1. `src/tui/modal.rs`:
     - Extend `EditConnectionForm` with `pub candidates: Vec<Connection>`, `pub selected_candidate: usize`, and `pub original_kind: EdgeKind`. Keep `ModalState::edit_connection(from, to, kind, label)` backward-compatible (populating a 1-element `candidates` vec). Add `pub fn edit_connections(connections: Vec<Connection>) -> Self` initialized to index `0`.
     - In `handle_edit_connection_key`, when `candidates.len() > 1`, `[` / `PageUp` cycles to the previous candidate and `]` / `PageDown` cycles to the next candidate, refreshing `from`, `to`, `original_kind`, `kind_index`, and `label` from the newly selected candidate and clearing `error`. Keep `active_field == 0` as `Kind` (`Left`/`Right` cycles `EdgeKind`) and `active_field == 1` as `Label`.
     - Include `original_kind: EdgeKind` in `ModalAction::UpdateConnection`.
     - Extend `ConfirmDeleteTarget::Connection` (or add candidate tracking fields `kind: Option<EdgeKind>`, `candidates: Vec<Connection>`, `selected_candidate: usize`) while keeping `ModalState::confirm_delete_connection(from, to)` working for single-edge callers and adding `pub fn confirm_delete_connections(connections: Vec<Connection>) -> Self`. When `candidates.len() > 1`, `Up`/`Down`/`j`/`k`/`Left`/`Right`/`[`/`]` cycles `selected_candidate`, updating `from`, `to`, and `kind`; `y`/`Enter` emits `ModalAction::DeleteConnection { from, to, kind }`.
  2. `src/tui/app/actions.rs`:
     - `E` collects all outgoing connections (`conn.from == comp_id`): opens `ModalState::edit_connections(outgoing)` when `outgoing.len() > 1`, `ModalState::edit_connection(...)` when `outgoing.len() == 1`, or reports `"No outgoing connection from <name> to edit"` when empty.
     - `D` collects all incident connections (outgoing `conn.from == comp_id` first, then incoming `conn.to == comp_id`): opens `ModalState::confirm_delete_connections(incident)` when `incident.len() > 1`, `ModalState::confirm_delete_connection(...)` (carrying the edge's kind) when `incident.len() == 1`, or reports `"No connection on selected component to delete"` when empty.
     - `ModalAction::UpdateConnection` locates the edge by `(from, to, original_kind)` (falling back to `(from, to)` if not found by exact kind). `ModalAction::DeleteConnection` locates the edge by `(from, to, kind)` when `kind` is `Some(k)`, else `(from, to)`.
     - Enforce `self.mode == InputMode::Navigate` guards on action/modal keys in `handle_key`: `n`, `a`, `e`, `E`, `d`, `D`, `c`, `v`, `r`, `S`, `p`, `t`, `f`, `?` are ignored while in `InputMode::MoveCard` or `InputMode::Connect`. Keep `Ctrl+C`, `q`, `Esc`, `m` (toggle `MoveCard`), `Enter` (confirm `Connect` / expand `Navigate`), `Tab`/`BackTab`, `+/-`, and directional keys (`h/j/k/l`/arrows) working in their respective modes.
  3. `src/tui/ui.rs`:
     - In `render_modal`, when rendering `EditConnection` or `ConfirmDelete` (`Connection`) with `candidates.len() > 1`, show the `(selected+1/total)` index indicator, edge kind, and cycling hint (`[/]` for edit, `↑/↓` for delete), cleanly fitting within `80x24` terminals and truncating long IDs/labels safely.

Must still work:
  - Single-edge `E` (4 `Right` presses -> `Contains` -> `Enter`) and `D` (`y`/`Enter` to confirm, `Esc` to cancel) flows continue to work identically.
  - Existing `EditConnection` / `ConfirmDelete` UI snapshot and rollback tests continue to pass (updating assertions in `src/tui/app/mod.rs` only where `D` now presents all incident edges, and in `tests/e2e.rs` where `e2e_edge_contains_ingestion_mutable_archetype_and_connect_semantics` selects `frontend -> widget_lib` via `]` when `frontend` has multiple outgoing edges).

Drops: none

Tests:
  - `multi_edge_edit_and_delete_select_non_first_edge` (in `src/tui/app/mod.rs`): component `alpha` has two outgoing connections `alpha -> beta` (`DependsOn`) and `alpha -> gamma` (`DataFlow`); press `E`, press `]`, change label and press `Enter` -> `alpha -> gamma` is updated while `alpha -> beta` is untouched; press `D`, press `Down`, press `y` -> `alpha -> gamma` is deleted while `alpha -> beta` remains.
  - `action_keys_are_ignored_in_move_card_and_connect_modes` (in `src/tui/app/mod.rs`): enter `MoveCard` (`m`) and `Connect` (`c`), press `n`, `e`, `E`, `d`, `D`, `v`, `r`, `p`, `t`, `f`, `?` -> `app.mode` stays in `MoveCard`/`Connect` and `app.modal` stays `None`, while `Esc` returns to `InputMode::Navigate`.
  - `render_multi_edge_modals_fit_at_80x24_with_long_names` (in `src/tui/ui.rs`): render both `EditConnection` and `ConfirmDelete` (`Connection`) with 3 candidates and 60-char component IDs at `80x24` -> renders `(1/3)` counter inside modal bounds without panic.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn edit_connections\b' src/tui/modal.rs && grep -qE 'pub fn confirm_delete_connections\b' src/tui/modal.rs && grep -qE 'fn multi_edge_edit_and_delete_select_non_first_edge\b' src/tui/app/mod.rs && grep -qE 'fn action_keys_are_ignored_in_move_card_and_connect_modes\b' src/tui/app/mod.rs && grep -qE 'fn render_multi_edge_modals_fit_at_80x24_with_long_names\b' src/tui/ui.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 18E: Canvas Unicode Width, Edge/Label Routing & Per-Frame TUI Performance

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0030`, `BUG-0031`, `BUG-0043`, `TASK-0075`

```text
[STEP_ID]
STEP 18E: Fix Unicode display width, touching-card routing, corridor junctions/label occupancy in `canvas.rs`, and eliminate redundant per-frame allocations and O(N^2) traversals in TUI rendering.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/canvas.rs
  - src/tui/ui.rs
  - src/tui/app/state.rs
READ_ONLY_REFS:
  - src/model.rs:155-205 (Project, Component, Connection)
  - src/tui/style.rs:1-118 (status_glyph, card_border_color, muted_style)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not add new external crates to `Cargo.toml`; use `ratatui::text::Span`/`Line` display width.

[PRE_GATE]
grep -qE 'fn multi_edge_edit_and_delete_select_non_first_edge\b' src/tui/app/mod.rs

[MUTATION_SPEC]
Goal: Wide Unicode text in cards and edge labels never overflows or corrupts adjacent cells, touching/overlapping cards route safely without arithmetic overflow, shared edge corridors merge with junction glyphs and preserve highlights/labels, and each rendered frame computes visible indices, child counts, and depths once with O(1) occupancy lookups.

Contract & Behavior:
  1. `src/tui/canvas.rs`:
     - **Unicode display width (`BUG-0030`):** Replace `chars().count()` and 1-column cursor increments in `truncate_text`, `compute_label_pos`, `badge_len`, and label cell placement with terminal display width measured via `ratatui::text::Span::raw(...).width()` (or `Line::from(...).width()`). In `truncate_text(s, max_cols)`, ensure the returned string's display width is `<= max_cols` (never splitting a wide character past `max_cols`). When writing label characters into `frame.buffer_mut()`, advance `x` by each character's display width (`w`), skip/stop if `x + w > max_x` or any covered column `(x..x+w)` is blocked, and clear/avoid corrupting trailing cells of wide glyphs.
     - **Touching/overlapping cards & saturating arithmetic (`BUG-0043`):** In `route_orthogonal_edge`, replace all unchecked `+ 1` (`sy + 1`, `ey + 1`, `mid_x + 1`, `sx + 1`, `ex + 1`, `mid_y + 1`) with `saturating_add(1)`. When `from_rect` and `to_rect` touch or overlap (so the derived `start` or `end` would fall inside either card rect or reverse across a zero-width/zero-height gap), clamp or emit empty segments rather than reversing the route through card interiors.
     - **Corridor junctions & label occupancy (`BUG-0031`):**
       - Track drawn corridor cells in a `HashMap<(u16, u16), (char, bool)>` (glyph + `is_highlighted`) alongside `segment_cells: HashSet<(u16, u16)>`. When two edges share a cell, merge box-drawing glyphs (`─` + `│` -> `┼`, T-junctions `┬`/`┴`/`├`/`┤` when combining corners with straight segments, preserving arrowheads `▶`/`◀`/`▼`/`▲`), and preserve the highlighted style if *either* edge on that cell is highlighted.
       - Track placed label cells in `occupied_label_cells: HashSet<(u16, u16)>`. When placing each edge's label, if the primary `(lx, ly)` is blocked by another edge, card, or already-placed label, probe alternate candidate positions along the edge's segments (above/below horizontal runs, right/left of vertical runs) before dropping the label, and mark all cells covered by a placed label in `occupied_label_cells` so two edge labels never overwrite each other.
  2. `src/tui/ui.rs`, `src/tui/canvas.rs`, `src/tui/app/state.rs` (**Per-frame TUI render performance `TASK-0075`**):
     - In `src/tui/app/state.rs`, optimize `visible_component_indices()` to build a `HashMap<&str, Vec<usize>>` children map once per call instead of scanning `self.project.components` linearly for every expanded component.
     - In `src/tui/ui.rs`, compute `visible = app.visible_component_indices()` **once** per `render()` call, plus precomputed `child_counts: HashMap<&str, usize>` and `depths: HashMap<&str, usize>` maps once per frame. Pass these cached views to `render_component_list`, `render_canvas_with_cache` (add `pub(crate) fn render_canvas_with_cache(...)` in `src/tui/canvas.rs` and have existing `pub fn render_canvas(...)` delegate to it), and `render_detail_panel` so `visible_component_indices()` and `Project::sub_components()` are not recomputed repeatedly per row/card.
     - Replace the `segment_cells: Vec<(u16, u16)>` linear `.contains()` lookup in `src/tui/canvas.rs` with `HashSet<(u16, u16)>`.

Must still work:
  - `pub fn render_canvas(frame: &mut Frame, area: Rect, app: &App, viewport: CanvasViewport)` keeps its exact public signature and behavior.
  - All existing `canvas.rs` and `ui.rs` tests pass at `80x24`, compact/normal/expanded zoom levels, and with long component names.

Drops: none

Tests:
  - `canvas_unicode_width_truncation_and_label_placement` (in `src/tui/canvas.rs`): truncate wide CJK/emoji strings (`"日本語テスト🚀"`) to `max_cols = 6` -> display width `<= 6`; render a canvas with a wide-character component name and edge label at `80x24` -> card border cells remain intact and no panic occurs.
  - `route_orthogonal_edge_handles_touching_and_overlapping_cards_without_overflow` (in `src/tui/canvas.rs`): route between touching rects (`x: 0..10` and `x: 10..20`), overlapping rects, and rects near `u16::MAX` -> no panic, and no emitted segment lies inside `from_rect` or `to_rect`.
  - `render_canvas_merges_corridor_junctions_and_avoids_label_overlap` (in `src/tui/canvas.rs`): render crossing horizontal and vertical edges (one highlighted, one unhighlighted) and two parallel labeled edges -> crossing cell contains `'┼'` with highlighted foreground style, and both labels appear without overwriting each other.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn canvas_unicode_width_truncation_and_label_placement\b' src/tui/canvas.rs && grep -qE 'fn route_orthogonal_edge_handles_touching_and_overlapping_cards_without_overflow\b' src/tui/canvas.rs && grep -qE 'fn render_canvas_merges_corridor_junctions_and_avoids_label_overlap\b' src/tui/canvas.rs && grep -qE 'pub\(crate\) fn render_canvas_with_cache\b' src/tui/canvas.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 18F: Terminal Restore Safety, Async Adapter Sync & Dirty-Flag Event Loop

* **Recommended Command:** `/boost`
* **Advances:** `BUG-0032`, `TASK-0074`, `TASK-0077`

```text
[STEP_ID]
STEP 18F: Harden terminal restore/error propagation and `$EDITOR` suspend rollback, move adapter sync off the UI thread via `mpsc`, and switch the event loop to dirty-flag redraws with event draining.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/terminal.rs
  - src/tui/app/state.rs
  - src/tui/app/sync.rs
  - src/tui/app/mod.rs
READ_ONLY_REFS:
  - src/adapter.rs:596-760 (sync_pull_project, sync_push_project, PullSyncReport, PushSyncReport)
  - src/tui/ui.rs:49-105 (ui::render)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `src/adapter.rs` or `src/cli.rs`.

[PRE_GATE]
grep -qE 'fn canvas_unicode_width_truncation_and_label_placement\b' src/tui/canvas.rs

[MUTATION_SPEC]
Goal: Terminal cleanup always runs all steps and never masks errors, `$EDITOR` failure never leaves raw mode stuck on, adapter sync runs on a background thread without freezing TUI input, and the event loop only redraws when state or terminal size changes while draining queued events.

Contract & Behavior:
  1. `src/tui/terminal.rs` (**Error propagation & restore safety `BUG-0032`**):
     - In `restore_terminal`, run all three steps (`disable_raw_mode()`, `execute!(terminal.backend_mut(), LeaveAlternateScreen)`, `terminal.show_cursor()`) unconditionally even if an earlier step returns `Err`, returning the first error encountered (or `Ok(())` if all succeed).
     - Add helper `fn combine_tui_results(loop_result: RbResult<()>, restore_result: RbResult<()>) -> RbResult<()>` used by `run_tui`: if both fail, return an `RbError::Io` whose message includes both the loop error and the restore error; if only one fails, return that error; if both succeed, return `Ok(())`.
     - In `suspend_for_editor`, if `EnterAlternateScreen` fails after `enable_raw_mode()`, call `let _ = disable_raw_mode()` before returning; if `terminal.clear()` fails after `EnterAlternateScreen`, call `let _ = execute!(terminal.backend_mut(), LeaveAlternateScreen)` and `let _ = disable_raw_mode()` before returning.
  2. `src/tui/terminal.rs`, `src/tui/app/state.rs`, `src/tui/app/sync.rs` (**Async adapter sync `TASK-0074`**):
     - Add `pub sync_in_flight: bool` (initialized to `false`) to `App` in `src/tui/app/state.rs`.
     - Move `SyncRequest::Pull`, `SyncRequest::PushSelected`, and `poll_interval` auto-sync execution in `run_event_loop` onto a background thread (`std::thread::spawn`) communicating results back to the UI loop via `std::sync::mpsc::channel`.
     - If a sync request arrives while `app.sync_in_flight` is `true`, do not spawn a second concurrent worker; set `app.status_message = "Adapter sync already in progress".to_string()`.
     - Extract a testable `pub(crate) fn apply_sync_outcome(app: &mut App, outcome: SyncOutcome)` (updating only the synced `external_tasks`/`features` of matching components in `app.project` rather than clobbering concurrent UI edits to other fields, calling `app.refresh_audit()`, `app.clamp_selection()`, clearing `app.sync_in_flight = false`, and updating `app.status_message`).
     - Keep `App::sync_pull(&mut self, adapters_path: &Path) -> RbResult<String>` and `App::sync_push_selected(&mut self, adapters_path: &Path) -> RbResult<String>` intact for synchronous callers and tests.
  3. `src/tui/terminal.rs` (**Dirty-flag event loop & event draining `TASK-0077`**):
     - In `run_event_loop`, maintain `let mut dirty = true;` and call `terminal.draw(|f| ui::render(f, app))` only when `dirty` is `true`, resetting `dirty = false` after drawing.
     - Set `dirty = true` on any handled `Event::Key` (with `KeyEventKind::Press`), `Event::Resize(_, _)`, completed `$EDITOR` return, or received async sync completion from the `mpsc` receiver.
     - When `event::poll(Duration::from_millis(100))` returns `true`, drain all immediately queued events (`while event::poll(Duration::ZERO)?`) before redrawing once, breaking out of the drain loop early if `app.should_quit` becomes `true` or `app.pending_editor_component.is_some()`.

Must still work:
  - `Ctrl+C` and `q` exit immediately even while a slow adapter sync is running in the background.
  - Existing `process_pending_editor_with`, `should_startup_pull`, `parse_editor_command`, and synchronous `App::sync_pull` / `App::sync_push_selected` tests continue to pass.

Drops: none

Tests:
  - `combine_tui_results_preserves_both_loop_and_restore_errors` (in `src/tui/terminal.rs`): pass `Err(loop_err)` and `Err(restore_err)` -> returned error message contains both error texts; single-error and `Ok`/`Ok` cases behave as expected.
  - `async_sync_channel_applies_pull_outcome_without_blocking` (in `src/tui/terminal.rs`): spawn a background pull worker via the `mpsc` helper on a temp workspace with a mock adapter -> `app.sync_in_flight` becomes `true`, a second sync request is rejected with `"Adapter sync already in progress"`, and once the channel delivers `SyncOutcome`, `apply_sync_outcome` updates component tasks, clears `sync_in_flight`, and preserves an unrelated in-memory edit made while sync was in flight.
  - `event_loop_dirty_flag_skips_idle_redraws_and_drains_burst_events` (in `src/tui/terminal.rs`): drive the event-loop step helper with an empty poll (idle timeout) -> `dirty` stays `false` (no redraw); drive with a burst of 3 queued key events -> all 3 are processed in one batch with a single `dirty = true` redraw trigger; drive with `Event::Resize` -> `dirty` becomes `true`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub sync_in_flight: bool' src/tui/app/state.rs && grep -qE 'mpsc::channel' src/tui/terminal.rs && grep -qE 'fn combine_tui_results_preserves_both_loop_and_restore_errors\b' src/tui/terminal.rs && grep -qE 'fn async_sync_channel_applies_pull_outcome_without_blocking\b' src/tui/terminal.rs && grep -qE 'fn event_loop_dirty_flag_skips_idle_redraws_and_drains_burst_events\b' src/tui/terminal.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 19 Step Blocks

### STEP 19A: Safe Background Sync Persistence & Immediate Outcome Redraw (`BUG-0057`, `BUG-0059`)

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0057`, `BUG-0059`

```text
[STEP_ID]
STEP 19A: Run background adapter sync in-memory so concurrent foreground disk edits are never overwritten, persist merged updates on the UI thread, and wake the event loop immediately when a SyncOutcome arrives.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/adapter.rs
  - src/tui/app/sync.rs
  - src/tui/terminal.rs
READ_ONLY_REFS:
  - src/adapter.rs:621-778 (sync_pull_project, sync_push_project)
  - src/tui/app/sync.rs:49-143 (run_sync_job, apply_sync_outcome)
  - src/tui/terminal.rs:284-351,409-473 (spawn_sync_request, step_event_loop)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change synchronous CLI or App::sync_pull / App::sync_push_selected persistence semantics.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Concurrent foreground component edits, moves, or deletions on disk are never overwritten or recreated by an in-flight background sync, and received SyncOutcome values trigger an immediate UI redraw without waiting up to 100 ms.

Contract & Behavior:
  1. src/adapter.rs (`BUG-0057`):
     - Extract `pub(crate) fn sync_pull_project_in_memory(project: &mut Project, root: &Path, adapters_path: &Path, adapter_filter: Option<&str>) -> RbResult<PullSyncReport>` and `pub(crate) fn sync_push_project_in_memory(project: &mut Project, root: &Path, adapters_path: &Path, component_ids: &[String], adapter_filter: Option<&str>) -> RbResult<PushSyncReport>` that execute adapter subprocesses and mutate `project.components` (`external_tasks` and `features`) in memory without calling `save_component`.
     - Keep `pub fn sync_pull_project` and `pub fn sync_push_project` delegating to the in-memory helpers and persisting modified components via `save_component` with their existing rollback guarantees.
  2. src/tui/app/sync.rs (`BUG-0057`):
     - In `run_sync_job`, call `sync_pull_project_in_memory` / `sync_push_project_in_memory` instead of `sync_pull_project` / `sync_push_project`, so the background worker never writes stale `project_snapshot` components to disk.
     - In `apply_sync_outcome`, for each `ComponentSyncUpdate`, only update components that still exist in `app.project` (never recreating deleted components), merge `external_tasks` and `features`, and persist each updated live component via `crate::storage::save_component(&app.root, comp)`. If `save_component` fails, restore previous in-memory `external_tasks`/`features` for unsaved components and set `app.status_message` to an error message; always clear `app.sync_in_flight = false`.
  3. src/tui/terminal.rs (`BUG-0059`):
     - In `step_event_loop`, after draining `ctx.sync_rx`, if `dirty` is already `true`, pass `Duration::ZERO` to `next_event(...)` instead of `Duration::from_millis(100)` so pending sync outcomes redraw immediately without blocking.

Must still work:
  - Synchronous `App::sync_pull`, `App::sync_push_selected`, and CLI `rktb pull` / `rktb push` still persist component updates to disk and roll back on failure.
  - Existing `async_sync_channel_applies_pull_outcome_without_blocking` and `event_loop_dirty_flag_skips_idle_redraws_and_drains_burst_events` continue to pass.

Drops: none

Tests:
  - `async_sync_does_not_overwrite_concurrent_foreground_disk_edits` (in `src/tui/terminal.rs`): create a workspace with two components (`comp_a`, `comp_b`), take a `project_snapshot`, then edit and save `comp_a` summary/position in `app.project` + disk and delete `comp_b` from `app.project` + disk; run `run_sync_job` on the stale `project_snapshot` with a mock pull adapter returning tasks for both `comp_a` and `comp_b`, then call `apply_sync_outcome` -> `comp_a` on disk and in memory retains the foreground summary/position plus the pulled tasks, and `comp_b.toml` is not recreated on disk.
  - `step_event_loop_returns_immediately_when_sync_outcome_ready` (in `src/tui/terminal.rs`): send a `SyncOutcome` on `sync_tx`, call `step_event_loop` with a `next_event` closure capturing the requested `Duration` -> `next_event` is called with `Duration::ZERO` (not 100 ms) and `step_event_loop` returns `Ok(true)`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn sync_pull_project_in_memory\b' src/adapter.rs && grep -qE 'fn sync_push_project_in_memory\b' src/adapter.rs && grep -qE 'fn async_sync_does_not_overwrite_concurrent_foreground_disk_edits\b' src/tui/terminal.rs && grep -qE 'fn step_event_loop_returns_immediately_when_sync_outcome_ready\b' src/tui/terminal.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 19B: Guard `[` / `]` Edge Cycling in `EditConnectionForm` Label Field (`BUG-0058`)

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0058`

```text
[STEP_ID]
STEP 19B: Restrict `[` and `]` edge-candidate cycling in `handle_edit_connection_key` to `active_field == 0` so `[` and `]` can be typed into the Label field.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/modal.rs
READ_ONLY_REFS:
  - src/tui/modal.rs:595-645 (handle_edit_connection_key)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Users can type `[` and `]` into the `EditConnection` modal's Label field (`active_field == 1`) even when the selected component has multiple outgoing edges, while `[` / `]` on `active_field == 0` and `PageUp` / `PageDown` on any field continue to cycle edge candidates.

Contract & Behavior:
  1. src/tui/modal.rs (`BUG-0058`):
     - In `handle_edit_connection_key`, guard `KeyCode::Char('[')` and `KeyCode::Char(']')` with `form.candidates.len() > 1 && form.active_field == 0`.
     - Keep `KeyCode::PageUp` and `KeyCode::PageDown` guarded by `form.candidates.len() > 1` so candidate cycling remains available regardless of `active_field`.
     - When `form.active_field == 1` (`Label`), `KeyCode::Char('[')` and `KeyCode::Char(']')` fall through to printable-char insertion into `form.label` and clear `form.error`.

Must still work:
  - `EditConnection` edge cycling with `[` / `]` on `active_field == 0` and `PageUp` / `PageDown` on any field.
  - `DeleteConnection` modal key handling and all existing `modal.rs` tests.

Drops: none

Tests:
  - `edit_connection_allows_brackets_in_label_field` (in `src/tui/modal.rs`): construct `EditConnectionForm` with 2 candidate edges, verify `[` / `]` cycles `selected_candidate` when `active_field == 0`, then send `Tab` to move to `active_field == 1` (`Label`) and type `[tag]` -> `selected_candidate` stays unchanged and `form.label` contains `"[tag]"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn edit_connection_allows_brackets_in_label_field\b' src/tui/modal.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 19C: `CARGO_BIN_EXE_rktb` Subprocess CLI Tests & Cross-Platform E2E Cleanup (`TASK-0078`, `TASK-0082`)

* **Recommended Command:** `/goal`
* **Advances:** `TASK-0078`, `TASK-0082`
* **Restaged:** 1

```text
[STEP_ID]
STEP 19C: Add `CARGO_BIN_EXE_rktb` binary subprocess integration tests and replace brittle README-prose assertions and single-quoted `sh -c` mocks in `tests/e2e.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/e2e.rs
READ_ONLY_REFS:
  - src/main.rs:1-65 (Cli::parse, RKTB_POLL_INTERVAL_SECS, ExitCode)
  - tests/e2e.rs:43-75,490-525,1395-1448
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `src/` or `README.md`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: The compiled `rktb` binary is verified end-to-end as a subprocess (`clap` parsing, `ExitCode`, stderr errors, `RKTB_POLL_INTERVAL_SECS` warning, `init`/`audit`/`export`), and `tests/e2e.rs` no longer breaks on `README.md` prose edits or single-quotes in `TMPDIR`.

Contract & Behavior:
  1. tests/e2e.rs (`TASK-0078`):
     - Add binary subprocess integration tests using `env!("CARGO_BIN_EXE_rktb")` (`std::process::Command`) verifying:
       a) `--help` exits 0 with expected CLI name/usage on stdout.
       b) `init`, `audit --strict` (non-zero exit code on incomplete workspace), and `export --format json` succeed against a temp workspace.
       c) Running a subcommand (e.g. `audit`) on an uninitialized temp directory exits non-zero and prints `error:` on stderr.
       d) Launching `rktb --path <missing_dir>` with `RKTB_POLL_INTERVAL_SECS=invalid` prints `warning: ignoring invalid RKTB_POLL_INTERVAL_SECS` on stderr and exits non-zero with `error:`.
  2. tests/e2e.rs (`TASK-0082`):
     - Replace `sh -c` single-quoted path interpolation in `write_mock_adapters_toml` and `e2e_multi_adapter_feature_push_cli_and_tui` with a cross-platform helper (`#[cfg(unix)]` positional `"$1"`/`"$2"` args without single-quoted `TMPDIR` interpolation, and `#[cfg(windows)]` `cmd /C` equivalent).
     - Remove `e2e_readme_documents_release_build_and_tui_features` (which coupled `cargo test` to exact `README.md` headings and table formatting).

Must still work:
  - All remaining E2E tests in `tests/e2e.rs` pass without regression.

Drops: none

Tests:
  - `e2e_binary_cli_subprocess_lifecycle_and_errors` (in `tests/e2e.rs`): spawns `CARGO_BIN_EXE_rktb` for `--help`, `init`, `audit --strict`, `export --format json`, uninitialized `audit` stderr/exit-code check, and `RKTB_POLL_INTERVAL_SECS=abc` stderr warning check -> all assertions pass.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'CARGO_BIN_EXE_rktb' tests/e2e.rs && grep -qE 'fn e2e_binary_cli_subprocess_lifecycle_and_errors\b' tests/e2e.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 19D: `terminal.rs` Event-Loop/Editor & `storage.rs` Error/Symlink Tests (`TASK-0079`, `TASK-0080`)

* **Recommended Command:** `/goal`
* **Advances:** `TASK-0079`, `TASK-0080`

```text
[STEP_ID]
STEP 19D: Add headless unit tests for `terminal.rs` event-loop/key-filtering/auto-poll paths and `storage.rs` error paths and `ensure_contained` symlink containment.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/terminal.rs
  - src/storage.rs
READ_ONLY_REFS:
  - src/tui/terminal.rs:353-530 (build_tui_app, handle_event, step_event_loop)
  - src/storage.rs:118-320 (ensure_contained, init_workspace, save_component, load_project)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not invoke real raw-mode terminal syscalls in headless unit tests.

[PRE_GATE]
grep -qE 'fn step_event_loop_returns_immediately_when_sync_outcome_ready\b' src/tui/terminal.rs

[MUTATION_SPEC]
Goal: Close unit-test coverage gaps in `src/tui/terminal.rs` (event filtering, auto-poll interval, editor dispatch, `build_tui_app` errors, `combine_tui_results`) and `src/storage.rs` (`ensure_contained`, `AlreadyExists`, `NotFound`, `TomlParse`, missing `components/` or `.md`).

Contract & Behavior:
  1. src/tui/terminal.rs (`TASK-0079`):
     - Add unit tests covering:
       a) `handle_event`: `KeyEventKind::Press` returns `true`, `KeyEventKind::Release` and `KeyEventKind::Repeat` return `false`, `Event::Resize` returns `true`, other events return `false`.
       b) `step_event_loop` with `poll_interval: Some(Duration::from_millis(10))` and elapsed `last_poll` triggers background sync (`app.sync_in_flight == true`), and `pending_editor_component` invokes `run_editor` closure and reloads edited markdown.
       c) `build_tui_app` returns `RbError::NotFound` on an uninitialized directory; `combine_tui_results` handles `(Ok(()), Ok(()))`, `(Err(_), Ok(()))`, and `(Ok(()), Err(_))`.
  2. src/storage.rs (`TASK-0080`):
     - Add unit tests covering:
       a) `ensure_contained`: valid file inside `base`, non-existent file inside existing `base`, `RbError::PathEscape` on `..` traversal, and (under `#[cfg(unix)]`) `RbError::PathEscape` on a symlink pointing outside `base`.
       b) `init_workspace` returning `RbError::AlreadyExists` when `.rocket/` already exists.
       c) `load_project` returning `RbError::NotFound` on missing workspace/`project.toml`, `RbError::TomlParse` on malformed `project.toml` or component `.toml`, and succeeding when `components/` directory or a component `.md` file is absent (defaulting `markdown_body` to empty).

Must still work:
  - All existing `terminal.rs` and `storage.rs` tests pass.

Drops: none

Tests:
  - `handle_event_filters_key_kind_and_accepts_resize` (in `src/tui/terminal.rs`): pass `Press`, `Release`, `Repeat`, `Resize`, and `FocusGained` -> `Press`/`Resize` return `true`, others `false`.
  - `step_event_loop_triggers_auto_poll_and_editor_dispatch` (in `src/tui/terminal.rs`): drive `step_event_loop` with expired `last_poll` and `pending_editor_component` -> `sync_in_flight` becomes `true` and `run_editor` closure is invoked.
  - `storage_ensure_contained_and_error_paths` (in `src/storage.rs`): test `ensure_contained`, `AlreadyExists`, `NotFound`, `TomlParse`, and missing `components/` / `.md` -> expected `Ok` and `RbError` variants returned.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn handle_event_filters_key_kind_and_accepts_resize\b' src/tui/terminal.rs && grep -qE 'fn step_event_loop_triggers_auto_poll_and_editor_dispatch\b' src/tui/terminal.rs && grep -qE 'fn storage_ensure_contained_and_error_paths\b' src/storage.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 19E: Close Unit-Test Branch Gaps in `cli.rs`, `audit.rs`, and `export.rs` (`TASK-0081` Part 1)

* **Recommended Command:** `/goal`
* **Advances:** `TASK-0081`

```text
[STEP_ID]
STEP 19E: Add unit tests for remaining uncovered branches in `src/cli.rs`, `src/audit.rs`, and `src/export.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/cli.rs
  - src/audit.rs
  - src/export.rs
READ_ONLY_REFS:
  - src/cli.rs:78-200 (execute_command)
  - src/audit.rs:1-290 (audit_project)
  - src/export.rs:1-155 (export_component_manifest, export_roadmap_markdown)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Cover remaining CLI command/flag branches, audit warning/dangling-source branches, and export error/clean-roadmap branches.

Contract & Behavior:
  1. src/cli.rs (`TASK-0081`):
     - Add unit tests covering `Command::Pull` happy path with `--adapter` override, `Command::Push` with `--component` and `--adapter` override, and `Command::Audit { strict: false }` returning `exit_code == 0` even when gaps exist.
  2. src/audit.rs (`TASK-0081`):
     - Add unit tests covering `AuditIssueKind::UnpushedFeatures` (component with `pushed: false` feature) and dangling `conn.from` (connection whose `from` ID does not exist in `project.components`).
  3. src/export.rs (`TASK-0081`):
     - Add unit tests covering `export_component_manifest` returning `RbError::NotFound` for an unknown component ID and `export_roadmap_markdown` on a zero-gap project with `pushed: true` features.

Must still work:
  - All existing `cli.rs`, `audit.rs`, and `export.rs` unit tests pass.

Drops: none

Tests:
  - `cli_pull_push_adapter_override_and_nonstrict_audit` (in `src/cli.rs`): run `Pull` with `adapter`, `Push` with `component` + `adapter`, and non-strict `Audit` on a project with gaps -> expected `CliOutput` stdout and `exit_code == 0`.
  - `audit_flags_unpushed_features_and_dangling_from_connection` (in `src/audit.rs`): audit project with unpushed feature and dangling `conn.from` -> issues contain `UnpushedFeatures` and `DanglingConnection`.
  - `export_manifest_not_found_and_clean_roadmap` (in `src/export.rs`): call `export_component_manifest` with missing ID -> `Err(RbError::NotFound(_))`; call `export_roadmap_markdown` with zero gaps and `pushed: true` -> contains `[pushed]` and no gaps.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn cli_pull_push_adapter_override_and_nonstrict_audit\b' src/cli.rs && grep -qE 'fn audit_flags_unpushed_features_and_dangling_from_connection\b' src/audit.rs && grep -qE 'fn export_manifest_not_found_and_clean_roadmap\b' src/export.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 19F: Close Unit-Test Branch Gaps in `model.rs`, `theme.rs`, and `tui/style.rs` (`TASK-0081` Part 2)

* **Recommended Command:** `/goal`
* **Advances:** `TASK-0081`

```text
[STEP_ID]
STEP 19F: Add unit tests for remaining uncovered branches in `src/model.rs`, `src/theme.rs`, and `src/tui/style.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/model.rs
  - src/theme.rs
  - src/tui/style.rs
READ_ONLY_REFS:
  - src/model.rs:1-180 (Project::component_mut, ComponentKind)
  - src/theme.rs:1-190 (resolve_theme)
  - src/tui/style.rs:1-88 (card_border_color, status_glyph)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Cover `Project::component_mut` and `ComponentKind` variants in `model.rs`, `RonParse`/`NotFound` errors in `theme.rs`, and all `CardStatus` variants in `tui/style.rs`.

Contract & Behavior:
  1. src/model.rs (`TASK-0081`):
     - Add unit tests covering `Project::component_mut` (found and missing ID) and all `ComponentKind::ALL` variants (`as_str`, `Display`, and TOML roundtrip).
  2. src/theme.rs (`TASK-0081`):
     - Add unit tests covering `resolve_theme` returning `RbError::RonParse` on a malformed `.ron` file and `RbError::NotFound` on a missing theme name.
  3. src/tui/style.rs (`TASK-0081`):
     - Add unit tests covering `status_glyph` and `card_border_color` across all 5 `CardStatus` variants (`Untracked`, `InProgress`, `Complete`, `Gap`, `Blocked`).

Must still work:
  - All existing `model.rs`, `theme.rs`, and `tui/style.rs` unit tests pass.

Drops: none

Tests:
  - `model_component_mut_and_all_component_kinds` (in `src/model.rs`): test `component_mut` hit/miss and roundtrip every `ComponentKind::ALL` variant -> expected mutations and roundtrips succeed.
  - `theme_resolve_errors_on_malformed_ron_and_missing_name` (in `src/theme.rs`): pass malformed `.ron` and unknown theme name to `resolve_theme` -> `RbError::RonParse` and `RbError::NotFound`.
  - `style_covers_all_card_status_glyphs_and_border_colors` (in `src/tui/style.rs`): call `status_glyph` and `card_border_color` on all 5 `CardStatus` variants -> distinct expected glyphs and theme colors returned.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn model_component_mut_and_all_component_kinds\b' src/model.rs && grep -qE 'fn theme_resolve_errors_on_malformed_ron_and_missing_name\b' src/theme.rs && grep -qE 'fn style_covers_all_card_status_glyphs_and_border_colors\b' src/tui/style.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 20 Step Blocks

### STEP 20A: Preserve Partial Push Progress on Error & Merge Async Feature Updates (`BUG-0060`, `BUG-0063`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 20A: Preserve partial push progress on async sync error and merge feature link updates without clobbering concurrent foreground feature edits.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app/sync.rs
  - src/tui/terminal.rs
READ_ONLY_REFS:
  - src/adapter.rs:760-860 (sync_push_project_in_memory, sync_push_project)
  - src/tui/app/sync.rs:1-180 (ComponentSyncUpdate, SyncOutcome, run_sync_job, apply_sync_outcome)
  - src/tui/terminal.rs:1024-1155 (async_sync_does_not_overwrite_concurrent_foreground_disk_edits, step_event_loop_returns_immediately_when_sync_outcome_ready)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - No `.unwrap()` or `.expect()` in non-test code.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Ensure TUI async push never loses partial push progress when a later feature fails (`BUG-0060`) and async sync never overwrites concurrent foreground feature additions, deletions, or title edits (`BUG-0063`).

Contract & Behavior:
  1. `src/tui/app/sync.rs` (`BUG-0060`, `BUG-0063`):
     - Update `ComponentSyncUpdate` so feature sync deltas are applied per feature ID (e.g., `external_tasks: Option<Vec<ExternalTaskRef>>` when `external_tasks` changed, plus `feature_updates` carrying `(id, pushed, external_id)` for features whose `pushed` or `external_id` changed during sync).
     - Update `SyncOutcome::Error` to carry `updates: Vec<ComponentSyncUpdate>` alongside `status_message: String`.
     - In `run_sync_job`, compute `updates` by diffing `before` against `project.components` for BOTH `Ok` and `Err` results so any features marked `pushed = true` / `external_id = Some(...)` by `sync_push_project_in_memory` prior to an adapter error are returned in `SyncOutcome::Error { updates, status_message }`. (When `SyncRequest::PushSelected` has `target_comp_id == None`, return `SyncOutcome::Error { updates: Vec::new(), status_message: ... }`.)
     - In `apply_sync_outcome`, apply and persist `updates` for BOTH `SyncOutcome::Success` and `SyncOutcome::Error`:
       - For each `update`, locate the live component by `update.component_id` (skipping components deleted in the foreground).
       - If `update.external_tasks` is `Some(tasks)`, replace `comp.external_tasks`.
       - For each feature delta in `update.feature_updates`, find the matching live feature by `id` in `comp.features` and update ONLY its `pushed` and `external_id` fields — preserving foreground edits to `title`, newly added foreground features, and foreground feature deletions.
       - Persist every modified live component via `crate::storage::save_component` with rollback of remaining unsaved in-memory component backups if a disk save fails.
       - On `SyncOutcome::Error`, if saving partial updates also fails, surface both the original `status_message` and the save error in `app.status_message`; otherwise keep `app.status_message = status_message`. Always call `app.refresh_audit()`, `app.clamp_selection()`, and set `app.sync_in_flight = false`.
  2. `src/tui/terminal.rs`:
     - Update any existing `SyncOutcome` construction in tests if needed, and add unit tests proving both partial-push preservation on error and concurrent foreground feature preservation.

Must still work:
  - `async_sync_does_not_overwrite_concurrent_foreground_disk_edits` and `step_event_loop_returns_immediately_when_sync_outcome_ready` continue to pass.
  - Synchronous `App::sync_pull` and `App::sync_push_selected` behavior is unchanged.

Drops: none

Tests:
  - `async_push_error_preserves_partial_push_progress` (in `src/tui/terminal.rs`, `#[cfg(unix)]` if invoking `sh`): component has 2 unpushed features; mock `push_feature_cmd` succeeds on feature 1 (returning `{"external_id":"EXT-1"}`) and exits non-zero on feature 2 -> `run_sync_job` returns `SyncOutcome::Error` with non-empty `updates`, and `apply_sync_outcome` persists feature 1 (`pushed == true`, `external_id == Some("EXT-1")`) in memory and on disk while leaving feature 2 unpushed and setting an error `app.status_message`.
  - `async_sync_preserves_concurrent_foreground_feature_edits` (in `src/tui/terminal.rs`): take a `project` snapshot, then edit feature `f1`'s title and add a new foreground feature `f_new` in `app.project` and on disk; apply a `SyncOutcome::Success` updating `external_tasks` and linking `f1` (`pushed = true`, `external_id = Some("EXT-9")`) -> live `f1` retains the edited foreground title with `pushed == true` and `external_id == Some("EXT-9")`, `f_new` remains present in memory and on disk, and `external_tasks` is updated.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn async_push_error_preserves_partial_push_progress\b' src/tui/terminal.rs && grep -qE 'fn async_sync_preserves_concurrent_foreground_feature_edits\b' src/tui/terminal.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 20B: Adapt `EditConnection` Footer Hint for Label Field & Enable `rktb --version` (`BUG-0061`, `TASK-0127`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 20B: Update EditConnection modal footer hint by active field and enable `--version` on the `rktb` CLI with subprocess test coverage.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/ui.rs
  - src/cli.rs
  - tests/e2e.rs
READ_ONLY_REFS:
  - src/tui/modal.rs:585-625 (EditConnectionForm active_field, [/] and PageUp/PageDown handling)
  - src/tui/ui.rs:1040-1080 (render_modal footer_hint and popup sizing)
  - src/cli.rs:10-25 (Cli derive attributes)
  - tests/e2e.rs:1416-1445 (e2e_binary_cli_subprocess_lifecycle_and_errors)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not alter `EditConnectionForm` key handling in `src/tui/modal.rs`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Make the `EditConnection` modal footer hint match actual Label-field key behavior (`BUG-0061`) and enable `rktb --version` (`TASK-0127`).

Contract & Behavior:
  1. `src/tui/ui.rs` (`BUG-0061`):
     - In `render_modal`, when `ModalState::EditConnection(form)` has `form.candidates.len() > 1`:
       - When `form.active_field == 1` (Label field), display footer hint `"  [PgUp/PgDn] Edge  [Tab] Field  [Enter] Save  [Esc] Cancel"` (must NOT advertise `[/]` for edge cycling).
       - When `form.active_field == 0` (Kind field), display footer hint `"  [[/]/PgUp/PgDn] Edge  [Tab] Field  [←/→] Kind  [Enter] Save  [Esc] Cancel"`.
     - Single-candidate `EditConnection` keeps `"  [Tab] Field  [←/→] Cycle  [Enter] Save  [Esc] Cancel"`.
  2. `src/cli.rs` (`TASK-0127`):
     - Add `version` to `#[command(name = "rktb", version, about = ...)]` on `Cli` so `rktb --version` and `rktb -V` exit 0 and print `rktb <CARGO_PKG_VERSION>`.
  3. `tests/e2e.rs` (`TASK-0127`):
     - In `e2e_binary_cli_subprocess_lifecycle_and_errors`, spawn `rktb --version` via `env!("CARGO_BIN_EXE_rktb")` and assert exit status 0 and stdout containing `"rktb"` and `env!("CARGO_PKG_VERSION")`.

Must still work:
  - All existing `render_modal` layout tests and `e2e_binary_cli_subprocess_lifecycle_and_errors` assertions continue to pass.
  - Narrowest supported terminal (`80x24`) renders the `EditConnection` modal without clipping or panic even with a long label.

Drops: none

Tests:
  - `edit_connection_modal_footer_hint_adapts_to_active_field_at_80x24` (in `src/tui/ui.rs`): construct `App` with an `EditConnection` modal having 2 candidate edges and a 60-character label; render at `80x24` with `active_field == 0` -> rendered buffer contains `[[/]/PgUp/PgDn] Edge`; switch to `active_field == 1` via real key (`Tab`) and render at `80x24` -> rendered buffer contains `[PgUp/PgDn] Edge` and does not contain `[[/]/PgUp/PgDn] Edge` or `[[/]] Edge`.
  - `e2e_binary_cli_subprocess_lifecycle_and_errors` (in `tests/e2e.rs`): `rktb --version` exits 0 and stdout includes `"rktb"` and `env!("CARGO_PKG_VERSION")`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'version,' src/cli.rs && grep -qE 'fn edit_connection_modal_footer_hint_adapts_to_active_field_at_80x24\b' src/tui/ui.rs && grep -qE 'CARGO_PKG_VERSION' tests/e2e.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 20C: Fix Windows Mock Adapter Helpers in `tests/e2e.rs` & Gate `sh` Unit Tests in `cli.rs`/`terminal.rs` (`BUG-0062` Part 1)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 20C: Replace broken Windows `cmd /C` mock adapter helpers in `tests/e2e.rs` with PowerShell `-EncodedCommand` and gate `sh` unit tests in `src/cli.rs` and `src/tui/terminal.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/e2e.rs
  - src/cli.rs
  - src/tui/terminal.rs
READ_ONLY_REFS:
  - tests/e2e.rs:43-95 (mock_echo_command, mock_log_and_echo_command)
  - src/cli.rs:285-380,505-610 (sh-based adapter unit tests)
  - src/tui/terminal.rs:785-1235 (sh-based adapter unit tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not add external crates to `Cargo.toml` (implement UTF-16LE base64 encoding directly in `tests/e2e.rs`).

[PRE_GATE]
grep -qE 'fn async_push_error_preserves_partial_push_progress\b' src/tui/terminal.rs && grep -qE 'CARGO_PKG_VERSION' tests/e2e.rs

[MUTATION_SPEC]
Goal: Eliminate Windows `cmd /C` JSON-escaping and interactive `more` defects in `tests/e2e.rs` and prevent Unix-only `sh` unit tests in `src/cli.rs` and `src/tui/terminal.rs` from failing on Windows CI (`BUG-0062`).

Contract & Behavior:
  1. `tests/e2e.rs` (`BUG-0062`):
     - Add a pure-Rust helper `encode_powershell_utf16le_base64(script: &str) -> String` (compiled on all targets so it is unit-tested on Linux/macOS as well as used on Windows) that encodes `script` as UTF-16LE bytes and RFC 4648 standard base64 (`A-Z`, `a-z`, `0-9`, `+`, `/`, `=` padding).
     - Replace the `#[cfg(windows)]` `mock_echo_command(response_json: &str) -> CommandSpec` with `powershell` `-NoProfile` `-NonInteractive` `-EncodedCommand` `<encoded>` where the script drains stdin (`[Console]::In.ReadToEnd() | Out-Null`) and writes exact `response_json` via `[Console]::Out.Write(...)` (using PowerShell single-quoted literal escaping `''` for any `'`), avoiding `cmd /C` quote escaping completely.
     - Replace the `#[cfg(windows)]` `mock_log_and_echo_command(log_path: &Path, response_json: &str) -> CommandSpec` with `powershell` `-NoProfile` `-NonInteractive` `-EncodedCommand` `<encoded>` where the script reads stdin (`$data = [Console]::In.ReadToEnd()`), appends `$data` as UTF-8 to `log_path` via `[System.IO.File]::AppendAllText(...)` (never invoking interactive `more`), and writes exact `response_json` via `[Console]::Out.Write(...)`.
  2. `src/cli.rs` (`BUG-0062`):
     - Gate all `sh`-invoking unit tests (`cli_push_sends_unpushed_features_to_all_active_adapters`, `cli_pull_push_adapter_override_and_nonstrict_audit`) with `#[cfg(unix)]`, ensuring no unused imports or dead-code warnings when compiled under `#[cfg(not(unix))]`.
  3. `src/tui/terminal.rs` (`BUG-0062`):
     - Gate all `sh`-invoking unit tests (`process_pending_sync_executes_pull_and_surfaces_errors`, `async_sync_channel_applies_pull_outcome_without_blocking`, `async_sync_does_not_overwrite_concurrent_foreground_disk_edits`, `step_event_loop_triggers_auto_poll_and_editor_dispatch`, `async_push_error_preserves_partial_push_progress`) with `#[cfg(unix)]`, ensuring no unused imports or dead-code warnings under `#[cfg(not(unix))]`.

Must still work:
  - All Unix E2E tests and unit tests continue to run and pass unchanged on Linux/macOS.
  - Non-`sh` unit tests in `src/cli.rs` and `src/tui/terminal.rs` remain active on all platforms.

Drops: none

Tests:
  - `encode_powershell_utf16le_base64_handles_json_quotes` (in `tests/e2e.rs`): encode a PowerShell snippet containing JSON double quotes (`{"external_id":"EXT-101"}`) and verify exact expected UTF-16LE base64 output (and empty string -> empty string, plus padding cases).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn encode_powershell_utf16le_base64_handles_json_quotes\b' tests/e2e.rs && grep -qE 'EncodedCommand' tests/e2e.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 20D: Gate `sh` Unit Tests in `adapter.rs` & `tui/app/mod.rs` for Windows CI (`BUG-0062` Part 2)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 20D: Gate Unix-shell (`sh`) unit tests in `src/adapter.rs` and `src/tui/app/mod.rs` with `#[cfg(unix)]` and add cross-platform adapter coverage.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/adapter.rs
  - src/tui/app/mod.rs
READ_ONLY_REFS:
  - src/adapter.rs:990-1509 (sh-based adapter unit tests)
  - src/tui/app/mod.rs:680-875 (sh-based app sync unit tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Ensure `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` pass cleanly on Windows CI by gating `sh`-invoking unit tests in `src/adapter.rs` and `src/tui/app/mod.rs` (`BUG-0062`).

Contract & Behavior:
  1. `src/adapter.rs` (`BUG-0062`):
     - Gate every unit test that spawns `"sh"` with `#[cfg(unix)]` (and any test-only helpers/imports used exclusively by those tests) so Windows builds have zero `sh` failures and zero dead-code/unused-import clippy warnings.
     - Add a cross-platform (non-`cfg(unix)`) unit test `sync_push_project_rejects_missing_component_cross_platform` verifying `sync_push_project` returns `RbError::NotFound` for an unknown component ID when an active adapter is configured (validating pre-spawn checks on all OSes).
  2. `src/tui/app/mod.rs` (`BUG-0062`):
     - Gate every unit test that spawns `"sh"` (`sync_pull_updates_external_tasks_flips_status_and_persists`, `sync_push_selected_marks_features_pushed_and_persists`, `sync_push_selected_pushes_unpushed_features_to_all_active_adapters`) with `#[cfg(unix)]`, ensuring no unused imports or dead-code warnings under `#[cfg(not(unix))]`.

Must still work:
  - All existing unit tests in `src/adapter.rs` and `src/tui/app/mod.rs` still run and pass on Unix.
  - Pure reconciliation, config loading, and non-shell unit tests remain active on all platforms.

Drops: none

Tests:
  - `sync_push_project_rejects_missing_component_cross_platform` (in `src/adapter.rs`): write a valid `adapters.toml` with an active adapter name matching `project.config.active_adapters`, call `sync_push_project` with `&["nonexistent_comp".to_string()]` -> returns `Err(RbError::NotFound(_))`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn sync_push_project_rejects_missing_component_cross_platform\b' src/adapter.rs && grep -qE '#\[cfg\(unix\)\]' src/tui/app/mod.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 20E: Harden CI Workflow (Pinned SHAs, `--locked`, Docs/Audit/Scripts, Cross-Platform Matrix) & Add Release Workflow (`TASK-0083`–`TASK-0086`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 20E: Harden `.github/workflows/ci.yml` with pinned 40-char action SHAs, `--locked`, `cargo doc`, `rustsec/audit-check`, script checks, and cross-platform matrix, and add `.github/workflows/release.yml`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/ci.yml
  - .github/workflows/release.yml (NEW)
READ_ONLY_REFS:
  - .github/workflows/ci.yml:1-77 (existing CI jobs)
  - Cargo.toml:1-36 (package metadata, binary name rktb, exclude list)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not modify `scripts/*` or `Cargo.toml`.

[PRE_GATE]
grep -qE 'EncodedCommand' tests/e2e.rs && grep -qE '#\[cfg\(unix\)\]' src/tui/app/mod.rs

[MUTATION_SPEC]
Goal: Eliminate supply-chain mutable action tags, enforce `--locked`, `cargo doc`, dependency audit, and script syntax checks, verify Linux/macOS/Windows in CI, and automate `v*` tag release builds with SHA-256 checksums (`TASK-0083`, `TASK-0084`, `TASK-0085`, `TASK-0086`).

Contract & Behavior:
  1. `.github/workflows/ci.yml` (`TASK-0083`, `TASK-0084`, `TASK-0085`, `TASK-0086`):
     - Triggers: keep `push` (`master`, `main`), `pull_request`, `workflow_dispatch`, and add `schedule:` with weekly cron `"0 6 * * 1"`.
     - Pin EVERY `uses:` step across all jobs to its exact 40-char commit SHA with a trailing version comment (no mutable `@v4`/`@v2`/`@stable` refs):
       - `actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2`
       - `dtolnay/rust-toolchain@4cda84d5c5c54efe2404f9d843567869ab1699d4 # stable` (always with `with: toolchain: stable`)
       - `Swatinem/rust-cache@98c8021b550208e191a6a3145459bfc9fb29c4c0 # v2.8.0`
       - `rustsec/audit-check@69366f33c96575abad1ee0dba8212993eecbe998 # v2.0.0`
     - `check` job:
       - Cross-platform `strategy.matrix.os: [ubuntu-latest, macos-latest, windows-latest]` (`fail-fast: false`).
       - Run `cargo fmt --all -- --check` (on `ubuntu-latest`), `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace --locked` (on `ubuntu-latest`), and `cargo package --locked` (on `ubuntu-latest`).
     - `security-and-scripts` job (on `ubuntu-latest`):
       - Checkout, run `rustsec/audit-check@69366f33c96575abad1ee0dba8212993eecbe998 # v2.0.0` with `token: ${{ secrets.GITHUB_TOKEN }}`.
       - Run `bash -n scripts/phased-step.sh scripts/neon-dispatch && shellcheck -S error scripts/phased-step.sh scripts/neon-dispatch`.
     - `linux-git-build` job (on `ubuntu-latest`):
       - Use the pinned SHAs above, keep `cargo build --release --locked`, `cargo install --git ... --locked`, and add `"$RKTB_BIN" --version` to the smoke test.
  2. `.github/workflows/release.yml` (NEW) (`TASK-0083`, `TASK-0085`):
     - Triggers: `push: tags: ["v*"]` and `workflow_dispatch:`.
     - Top-level `permissions: contents: read`; release build job `permissions: contents: write`.
     - Matrix across `ubuntu-latest` (`x86_64-unknown-linux-gnu`, `tar.gz`), `macos-latest` (`aarch64-apple-darwin`, `tar.gz`), and `windows-latest` (`x86_64-pc-windows-msvc`, `zip`).
     - Use the exact pinned 40-char SHAs above (`actions/checkout`, `dtolnay/rust-toolchain` with `toolchain: stable`, `Swatinem/rust-cache`, and `softprops/action-gh-release@da05d552573ad5aba039eaac05058a918a7bf631 # v2.2.2`).
     - Build with `cargo build --release --locked`, package `rktb` (or `rktb.exe`) + `README.md` + `LICENSE` into `rktb-${{ github.ref_name }}-<target>.(tar.gz|zip)`, generate `<archive>.sha256`, and upload archive + `.sha256` to the GitHub Release when `startsWith(github.ref, 'refs/tags/v')`.

Must still work:
  - Both workflow files parse as valid YAML with zero mutable `uses:` refs.
  - `cargo doc --no-deps --workspace` (with `RUSTDOCFLAGS="-D warnings"`) and `bash -n scripts/phased-step.sh scripts/neon-dispatch` pass locally.

Drops: none

Tests:
  - YAML validation via `python3 -c "import yaml; ..."` and local `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace` + `bash -n scripts/phased-step.sh scripts/neon-dispatch` in `[POST_GATE]`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace && bash -n scripts/phased-step.sh scripts/neon-dispatch && python3 -c "import yaml; yaml.safe_load(open('.github/workflows/ci.yml')); yaml.safe_load(open('.github/workflows/release.yml'))" && grep -qE '11bd71901bbe5b1630ceea73d27597364c9af683' .github/workflows/ci.yml && grep -qE 'windows-latest' .github/workflows/ci.yml && grep -qE 'da05d552573ad5aba039eaac05058a918a7bf631' .github/workflows/release.yml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 20F: Complete `.gitignore` Patterns & `README.md` Documentation (`TASK-0087`, `TASK-0091`, `TASK-0094`)

* **Recommended Command:** `/goal`
* **Restaged:** 1

```text
[STEP_ID]
STEP 20F: Add missing ignore patterns to `.gitignore` and complete `README.md` CLI, TUI, schema, testing, release, repository-layout, and license documentation.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .gitignore
  - README.md
READ_ONLY_REFS:
  - .gitignore:1-10 (existing ignore rules)
  - README.md:75-312 (CLI, TUI, workspace layout, themes, adapters)
  - Cargo.toml:1-25 (package exclude list and MIT license)
  - src/cli.rs:10-25 (global flags including --auto-pull and --version)
  - src/tui/ui.rs:1044-1060 (modal footer hints)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not modify `Cargo.toml`, `src/`, `tests/`, or harness directories.

[PRE_GATE]
test -f .github/workflows/release.yml && grep -qE 'version,' src/cli.rs

[MUTATION_SPEC]
Goal: Ignore local agent/editor/OS artifacts in `.gitignore` (`TASK-0087`), fix `README.md` omissions and add Testing/Releases/License sections (`TASK-0091`), and document the tracked workflow metadata directories excluded from published crates (`TASK-0094`).

Contract & Behavior:
  1. `.gitignore` (`TASK-0087`):
     - Preserve existing lines (`/target/`, `.orrery/logs/`, `.orrery/agent_io/`, `.orrery/checkpoints/`).
     - Add `.agents/`, `.DS_Store`, `*.swp`, and `*~`.
  2. `README.md` (`TASK-0091`, `TASK-0094`):
     - **CLI Reference / Global Flags:**
       - Add `--auto-pull` (boolean flag, default `false`; enables one-shot pull on TUI startup when active adapters are configured).
       - Add `--version` / `-V` (prints `rktb <version>`).
       - Correct `--adapters-file` description: defaults to `~/.config/rocket-bench/adapters.toml` when `$HOME` is set and non-empty; when `$HOME` is unset or empty, no implicit workspace `.rocket/adapters.toml` fallback is used (pass `--adapters-file` explicitly).
     - **TUI Keyboard Reference & Modal Controls:**
       - Note that `a` (Add sub-component) works in Navigate mode.
       - Clarify `E` / `D` behavior when multiple connections exist: opens with the first matching connection selected; `E` cycles candidates with `[` / `]` or `PgUp` / `PgDn` on the Kind field and `PgUp` / `PgDn` on the Label field (where `[` / `]` type literal characters); `D` selects with `↑` / `↓`.
       - Note that form modals support `Tab`, `Shift+Tab`, `↑`, and `↓` for field navigation, and `ThemeSwitcher` supports both `↑`/`↓` and `j`/`k`.
     - **Workspace Layout & RON Themes:**
       - Add a clear note under `## Workspace Layout` warning that hand-edited `.rocket/components/<id>.toml` files must include all required non-defaulted fields (`id`, `name`, `description`, `position`, `tags`, `tech_stack`, `files`, `flags`, `features`, `external_tasks`).
       - Note under `## RON Themes` that when `$HOME` is unset or empty, the `~/.config/rocket-bench/themes/` search path is skipped.
     - **External Adapters:**
       - Clarify `PushResponse` handling: `push_component_cmd` response `external_id` / `message` values are surfaced in the push status summary (not persisted onto the component), while `push_feature_cmd` records the first non-null `external_id` on the feature.
     - **New Sections:**
       - `## Testing`: document running `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, and `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace --locked`.
       - `## Releases`: document `v*` tag-triggered release builds (Linux, macOS, Windows archives + `.sha256` checksums).
       - `## Repository Layout` (resolving `TASK-0094`): note that `.tracker/`, `.orrery/`, `.phased/`, `scripts/`, and `STEPPED_IMPLEMENTATION_PLAN.md` are tracked on `master` for project planning/workflow automation and are excluded from published crate packages via `Cargo.toml`'s `exclude` list.
       - `## License`: state MIT license and link to `LICENSE`.

Must still work:
  - Existing installation commands, Quick Start, and adapter JSON examples remain accurate for `rktb`.

Drops: none

Tests:
  - Verified by `[POST_GATE]` grep checks on `.gitignore` and `README.md` alongside the workspace base gate.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE '^\.agents/$' .gitignore && grep -qE '^\.DS_Store$' .gitignore && grep -qE '^## Testing$' README.md && grep -qE '^## License$' README.md && grep -qE -- '--auto-pull' README.md && grep -qE -- '--version' README.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 21 Step Blocks

### STEP 21A: Split Release Workflow into `build` → `publish` and Sanitize Archive Filenames (`BUG-0065`, `BUG-0066`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 21A: Split `.github/workflows/release.yml` into a matrix `build` job and a single `publish` job (`BUG-0065`) and sanitize `/` in `GITHUB_REF_NAME` for archive filenames (`BUG-0066`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/release.yml
READ_ONLY_REFS:
  - .github/workflows/ci.yml:1-110 (pinned action SHA conventions)
  - .phased/reviews/phase-20.md:9-16 (BUG-0065 and BUG-0066 findings)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not use unpinned action tags (every `uses:` must pin a 40-char commit SHA).
  - Do not grant `contents: write` to the matrix `build` job.

[PRE_GATE]
test -f .github/workflows/release.yml

[MUTATION_SPEC]
Goal: Eliminate the parallel GitHub Release creation race on `v*` tag pushes (`BUG-0065`) and prevent archive packaging failures on `workflow_dispatch` from branch names containing `/` (`BUG-0066`).

Contract & Behavior:
  1. Two-stage `build` → `publish` workflow (`.github/workflows/release.yml`, `BUG-0065`):
     - Keep top-level triggers (`push.tags: ["v*"]`, `workflow_dispatch:`) and top-level `permissions: contents: read`.
     - Replace the single `release` job with:
       - `build`: matrix job over the existing 3 targets (`ubuntu-latest` / `x86_64-unknown-linux-gnu` / `tar.gz` / `rktb`, `macos-latest` / `aarch64-apple-darwin` / `tar.gz` / `rktb`, `windows-latest` / `x86_64-pc-windows-msvc` / `zip` / `rktb.exe`), `fail-fast: false`, inheriting read-only `contents: read` (no `contents: write` permission). Builds with `cargo build --release --locked`, packages the archive + `.sha256` into a clean directory (e.g. `dist/`), and uploads them via `actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02 # v4.6.2` with a unique per-target artifact `name` (e.g. `release-${{ matrix.target }}`), `path` containing the archive and `.sha256`, and `if-no-files-found: error`.
       - `publish`: single job with `needs: build`, `if: startsWith(github.ref, 'refs/tags/v')`, `runs-on: ubuntu-latest`, `permissions: contents: write`. Downloads all build artifacts via `actions/download-artifact@fa0a91b85d4f404e4b4e05b3ab75d946bc9376a8 # v4.1.8` (`pattern: release-*`, `merge-multiple: true`, `path: dist`) and attaches all downloaded archives and `.sha256` files in one `softprops/action-gh-release@da05d552573ad5aba039eaac05058a918a7bf631 # v2.2.2` step (`files: dist/*`).
     - All `uses:` references in `.github/workflows/release.yml` remain pinned to immutable 40-char commit SHAs with trailing version comments.
  2. Archive filename sanitization (`.github/workflows/release.yml`, `BUG-0066`):
     - In both the Unix `bash` packaging step (`matrix.archive == 'tar.gz'`) and the Windows `pwsh` packaging step (`matrix.archive == 'zip'`), sanitize `GITHUB_REF_NAME` by replacing every `/` with `-` before constructing the archive filename (`rktb-<safe_ref>-<target>.tar.gz` / `rktb-<safe_ref>-<target>.zip`) and its `.sha256` checksum filename and inner filename entry.
     - Ensure the `.sha256` file records the basename of the archive (not a `dist/` path prefix) so `sha256sum -c` works directly on downloaded release assets.

Must still work:
  - `v*` tag pushes still build all 3 targets with `--locked`, bundle `rktb`/`rktb.exe`, `README.md`, and `LICENSE`, generate `.sha256` checksums, and publish all 6 assets to the GitHub Release.
  - `workflow_dispatch` still runs the full `build` matrix (including packaging and artifact upload) without triggering `publish` / `softprops/action-gh-release`.

Drops: none

Tests:
  - Static YAML & structural assertions in `[POST_GATE]` verify valid YAML, `build` + `publish` jobs, `publish.needs == build`, `publish.if` checks `refs/tags/v`, least-privilege `permissions`, 40-char SHA pinning on all `uses:`, `upload-artifact` in `build` (no `action-gh-release`), `download-artifact` + `action-gh-release` in `publish`, and no unsanitized `GITHUB_REF_NAME` in `rktb-...` archive names.
  - During execution, verify the bash sanitization logic locally with `GITHUB_REF_NAME="release/v0.1"` -> `release-v0.1` and `GITHUB_REF_NAME="v0.1.0"` -> `v0.1.0`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 -c "import re, yaml; d = yaml.safe_load(open('.github/workflows/release.yml')); b, p = d['jobs']['build'], d['jobs']['publish']; assert p.get('needs') in ('build', ['build']); assert 'refs/tags/v' in str(p.get('if', '')); assert 'write' not in str(b.get('permissions', '')); assert p.get('permissions', {}).get('contents') == 'write'; b_uses = [s['uses'] for s in b['steps'] if 'uses' in s]; p_uses = [s['uses'] for s in p['steps'] if 'uses' in s]; assert b_uses and p_uses and all(re.search(r'@[0-9a-f]{40}$', u) for u in b_uses + p_uses); assert any('actions/upload-artifact@' in u for u in b_uses); assert not any('action-gh-release' in u for u in b_uses); assert any('actions/download-artifact@' in u for u in p_uses); assert any('softprops/action-gh-release@' in u for u in p_uses); runs = '\n'.join(s.get('run', '') for s in b['steps']); assert 'rktb-' + chr(36) + '{GITHUB_REF_NAME}-' not in runs and 'rktb-' + chr(36) + 'env:GITHUB_REF_NAME-' not in runs" && grep -qE 'actions/upload-artifact@[0-9a-f]{40}' .github/workflows/release.yml && grep -qE 'actions/download-artifact@[0-9a-f]{40}' .github/workflows/release.yml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 21B: Ignore Newly Gitignored Unchanged Snapshot Paths in `scripts/phased-step.sh` (`BUG-0064`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 21B: Update `changed_since_snapshot()` in `scripts/phased-step.sh` so pre-existing untracked files newly matched by `.gitignore` that remain unchanged on disk are not reported as out-of-scope (`BUG-0064`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - scripts/phased-step.sh
READ_ONLY_REFS:
  - scripts/phased-step.sh:235-275 (fingerprint, code_stamp, changed_since_snapshot, snap_has_path)
  - scripts/phased-step.sh:555-615 (scope check consuming changed_since_snapshot)
  - .github/workflows/ci.yml:71-73 (CI bash -n and shellcheck -S error gate)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not pass `--ignored` to `git status` inside `fingerprint()` (must not walk/hash `target/` or existing ignored directories).
  - Do not weaken scope checking for modified, deleted, or newly created non-ignored files.

[PRE_GATE]
bash -n scripts/phased-step.sh

[MUTATION_SPEC]
Goal: Prevent `scripts/phased-step.sh check` (and `defer`) from flagging pre-existing untracked files as out-of-scope changes when a step adds a `.gitignore` rule matching those files without modifying or deleting them on disk (`BUG-0064`).

Contract & Behavior:
  1. `changed_since_snapshot()` (`scripts/phased-step.sh`):
     - Compare `${SNAP}/tree` against current `fingerprint()` as before.
     - For any entry that appears **only** in `${SNAP}/tree` (absent from current `fingerprint()`), extract its snapshot hash (`<snap_hash>`) and path (`<p>`):
       - If `<snap_hash>` is not `DELETED`, `<p>` still exists as a regular file on disk (`[[ -f "$p" ]]`), `git check-ignore -q -- "$p"` succeeds, AND `sha256sum -- "$p"` still matches `<snap_hash>`, treat `<p>` as unchanged and omit it from `changed_since_snapshot()` output.
       - Otherwise (the file was modified on disk, deleted, reverted to match `HEAD` without being ignored, or was `DELETED` in the snapshot), emit `<p>` as changed.
     - Entries present only in current `fingerprint()` (or whose hash changed between `${SNAP}/tree` and current `fingerprint()`) continue to be emitted as changed.
     - Preserve path handling for filenames containing spaces and keep output uniquely sorted (`sort -u`).
     - Keep `scripts/phased-step.sh` clean under `bash -n` and `shellcheck -S error` (quote variables properly, avoid bashisms/errors flagged by shellcheck).

Must still work:
  - Modifying a pre-existing untracked file that becomes newly gitignored is still detected and reported as out-of-scope.
  - Deleting a pre-existing untracked file (whether newly gitignored or not) is still detected and reported as out-of-scope.
  - Normal `start`, `check`, `commit`, `defer`, `status`, and `new-phase` flows remain unchanged and fast (no walking of `target/`).

Drops: none

Tests:
  - During execution, verify in a temporary git repository under `/tmp` (cleaned up afterward, never touching the workspace) running `scripts/phased-step.sh`:
    1. `newly_ignored_unchanged_untracked_file_passes_check`: create a pre-existing untracked file `.agents/note.txt`, run `phased-step.sh start`, add `.agents/` to `.gitignore` without touching `.agents/note.txt` -> `phased-step.sh check --no-gate` exits 0 and does not list `.agents/note.txt`.
    2. `newly_ignored_modified_untracked_file_fails_check`: same setup, also append a byte to `.agents/note.txt` -> `phased-step.sh check --no-gate` exits 1 and flags `.agents/note.txt` as out-of-scope.
    3. `deleted_untracked_file_fails_check`: same setup, delete `.agents/note.txt` -> `phased-step.sh check --no-gate` exits 1 and flags `.agents/note.txt` as out-of-scope.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash -n scripts/phased-step.sh && grep -qE 'check-ignore' scripts/phased-step.sh

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 22 Step Blocks

### STEP 22A: Update Repository URLs in `Cargo.toml` and `README.md` to `Rocket-Bench`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 22A: Update package and documentation repository URLs from Rocket-Factory to Rocket-Bench in Cargo.toml and README.md (`TASK-0136`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - README.md
READ_ONLY_REFS:
  - Cargo.toml:1-25 (package metadata and exclude list)
  - README.md:1-40 (installation instructions)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Keep `"Rocket Factory.md"` in `Cargo.toml` `package.exclude` (that file still exists in the repository root).
  - Do not modify git remotes (updating `git remote origin` is a `[USER]` action).

[PRE_GATE]
grep -q 'Rocket-Factory' Cargo.toml README.md

[MUTATION_SPEC]
Goal: Point package metadata and installation documentation exclusively to `https://github.com/TheInfoMoose/Rocket-Bench` (`TASK-0136`).

Contract & Behavior:
  1. `Cargo.toml`:
     - Update `package.repository` from `"https://github.com/TheInfoMoose/Rocket-Factory"` to `"https://github.com/TheInfoMoose/Rocket-Bench"`.
     - Preserve `"Rocket Factory.md"` in `package.exclude` and leave all other fields, dependencies, and lints unchanged.
  2. `README.md`:
     - In `## Installation`, update the `cargo install --git`, `git clone`, and `cd` commands from `Rocket-Factory` to `Rocket-Bench`:
       - `cargo install --git https://github.com/TheInfoMoose/Rocket-Bench.git --locked`
       - `git clone https://github.com/TheInfoMoose/Rocket-Bench.git`
       - `cd Rocket-Bench`
     - Leave all other documentation sections unchanged.

Must still work:
  - `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo fmt --all -- --check` remain green.
  - `Cargo.toml` still excludes `"Rocket Factory.md"` and all non-crate directories.

Drops: none

Tests:
  - Verified by `POST_GATE`: full workspace build/lint/test suite plus anchored greps confirming `TheInfoMoose/Rocket-Bench` in `Cargo.toml` and `README.md` and zero `Rocket-Factory` occurrences in either file.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'repository = "https://github.com/TheInfoMoose/Rocket-Bench"' Cargo.toml && grep -q 'github.com/TheInfoMoose/Rocket-Bench.git' README.md && grep -q '^cd Rocket-Bench$' README.md && ! grep -q 'Rocket-Factory' Cargo.toml README.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 22B: Rename Remaining Cosmetic `rf` Test Identifiers to `rktb`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 22B: Rename remaining cosmetic `rf_demo` and `rf-e2e` test fixture identifiers to `rktb_demo` and `rktb-e2e` in src/tui/terminal.rs and tests/e2e.rs (`TASK-0138`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/terminal.rs
  - tests/e2e.rs
READ_ONLY_REFS:
  - src/tui/terminal.rs:566-578 (default_theme_dirs_includes_project_local_dir)
  - tests/e2e.rs:1374-1385 (e2e_help_modal_connect_direction_and_edit_edge_preview)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not modify any production code or weaken any test assertions.

[PRE_GATE]
grep -q 'rf_demo' src/tui/terminal.rs && grep -q 'rf-e2e' tests/e2e.rs

[MUTATION_SPEC]
Goal: Replace the remaining cosmetic `rf` test fixture identifiers (`rf_demo`, `rf-e2e`) with `rktb` equivalents (`TASK-0138`).

Contract & Behavior:
  1. `src/tui/terminal.rs`:
     - In `default_theme_dirs_includes_project_local_dir`, replace `/tmp/rf_demo` with `/tmp/rktb_demo` and `/tmp/rf_demo/.rocket/themes` with `/tmp/rktb_demo/.rocket/themes`.
  2. `tests/e2e.rs`:
     - In `e2e_help_modal_connect_direction_and_edit_edge_preview`, replace the workspace name `"rf-e2e"` with `"rktb-e2e"`.

Must still work:
  - Both `default_theme_dirs_includes_project_local_dir` and `e2e_help_modal_connect_direction_and_edit_edge_preview` pass with identical assertions and coverage.

Drops: none

Tests:
  - `default_theme_dirs_includes_project_local_dir`: calls `default_theme_dirs(Path::new("/tmp/rktb_demo"))` -> asserts `dirs[0] == PathBuf::from("/tmp/rktb_demo/.rocket/themes")`.
  - `e2e_help_modal_connect_direction_and_edit_edge_preview`: initializes workspace `"rktb-e2e"` -> completes all existing help, connect-direction, and edit-edge assertions unchanged.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'rktb_demo' src/tui/terminal.rs && grep -q '"rktb-e2e"' tests/e2e.rs && ! grep -q 'rf_demo' src/tui/terminal.rs && ! grep -q 'rf-e2e' tests/e2e.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 22C: Core, Storage, Security, and Sync Regression Aversion Suite

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 22C: Create tests/regression.rs locking in core, storage, security, audit, CLI, and sync regression invariants from prior bug fixes.

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/regression.rs (NEW)
READ_ONLY_REFS:
  - src/storage.rs:10-30,172-310 (validate_component_id, init_workspace, save_component, delete_component, load_project)
  - src/theme.rs:105-146 (validate_theme_name, resolve_theme)
  - src/audit.rs:12-80 (FindingKind, compute_card_status, audit_project)
  - src/cli.rs:10-63 (Cli, auto_pull, Command)
  - src/adapter.rs:160-235,702-730 (reconcile_status_batch, sync_pull_project)
  - tests/e2e.rs:43-150 (cross-platform mock adapter helpers)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not modify any file in `src/` or `Cargo.toml`.
  - Do not use real IPs, hostnames, emails, or Unix-only shell commands without Windows parity (use `example.com`, `testuser`, and cross-platform `cfg(unix)`/`cfg(windows)` helpers).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Provide a dedicated integration regression suite (`tests/regression.rs`) that exercises public `rocket_bench` APIs and the `rktb` binary to prevent regressions in storage safety, path/ID validation, audit checks, `--auto-pull` opt-in, and adapter sync reconciliation.

Contract & Behavior:
  1. `tests/regression.rs` (NEW) — add focused, deterministic, cross-platform integration tests covering high-risk historical bug classes (each test uses isolated `tempfile::tempdir()` workspaces and reserved placeholder data):
     - Path traversal & ID/theme validation (`storage` + `theme`).
     - Atomic save cleanliness (no leftover `.tmp` files) & delete idempotency (`storage`).
     - Audit invariants: global grid overlap/out-of-bounds, self-connection, dangling edge, and `parent_id`/`Contains` hierarchy drift (`audit`).
     - `--auto-pull` opt-in guard (`SEC-01` / `BUG-0018`) and `--version` binary flag (`cli` + `CARGO_BIN_EXE_rktb`).
     - Multi-adapter sync reconciliation: stale task pruning, cross-adapter deduplication, unmentioned-component preservation, unique-title feature auto-linking, and ambiguous-title non-linking (`adapter::reconcile_status_batch`).
     - End-to-end `sync_pull_project` disk persistence with a cross-platform mock adapter confirming pulled tasks save cleanly while preserving existing `<id>.md` markdown body unchanged.

Must still work:
  - All existing unit and `tests/e2e.rs` tests remain green; `tests/regression.rs` compiles cleanly under `cargo clippy --workspace --all-targets -- -D warnings` on both Unix and Windows.

Drops: none

Tests:
  - `regression_storage_and_theme_reject_path_traversal_and_invalid_ids`: validate invalid IDs (`""`, `"../escape"`, `"a/b"`, `"a\\b"`, `"-lead"`, `"Upper"`, 65-char ID) and traversal theme names (`"../evil"`, `"nested/theme"`, `""`) through `storage::validate_component_id`, `storage::save_component`, `storage::delete_component`, `theme::validate_theme_name`, and `theme::resolve_theme` -> all invalid inputs return `Err(_)`, valid ID `"valid_id-1"` succeeds, and no files are written outside `.rocket/components/`.
  - `regression_storage_atomic_save_leaves_no_temp_files_and_preserves_markdown`: initialize workspace, save a component twice with updated `description` and `markdown_body`, reload via `storage::load_project` -> updated fields and markdown match, zero `.tmp` files remain under `.rocket/`, and `delete_component` removes both `.toml` and `.md` while a second delete returns `Err(RbError::NotFound(_))`.
  - `regression_audit_detects_grid_overlap_out_of_bounds_self_edge_and_hierarchy_drift`: construct a `4x4` `Project` containing colliding grid coordinates `(1,1)`, an out-of-bounds coordinate `(9,0)`, a self-connection, a dangling connection, and a child with `parent_id: Some(...)` missing its `EdgeKind::Contains` edge; call `audit::audit_project` -> findings include `FindingKind::InvalidGrid`, `FindingKind::SelfConnection`, `FindingKind::DanglingConnection`, and `FindingKind::HierarchyDrift`.
  - `regression_cli_auto_pull_defaults_false_and_version_flag_succeeds`: parse `Cli::try_parse_from(["rktb", "--path", "/tmp/example"])` -> `auto_pull == false`; parse with `"--auto-pull"` -> `auto_pull == true`; invoke `CARGO_BIN_EXE_rktb` with `["--version"]` -> exits 0 and stdout contains `"rktb"` and `env!("CARGO_PKG_VERSION")`.
  - `regression_sync_reconcile_prunes_stale_tasks_dedups_and_links_unique_features`: build a `Project` with `"alpha"` (2 pre-existing tasks `T-1`, `T-2`; 1 uniquely titled unpushed feature; 1 ambiguously titled unpushed feature) and `"beta"` (1 pre-existing task `T-9`); call `adapter::reconcile_status_batch` with two `PullStatusResponse`s where `T-2` is omitted, `T-1` is updated by the second response, two tasks share the ambiguous feature title, and `"beta"` is omitted -> `T-2` is pruned, `T-1` reflects the second response, `"beta"` retains `T-9`, the unique feature links (`pushed == true`, `external_id.is_some()`), and the ambiguous feature remains unlinked (`pushed == false`, `external_id.is_none()`).
  - `regression_sync_pull_persists_updates_and_preserves_markdown_on_disk`: initialize workspace with component `"api_core"` containing custom `markdown_body` (`"# API Core\nOwned by testuser@example.com\n"`), configure a cross-platform mock adapter returning a `Complete` task for `"api_core"`, run `adapter::sync_pull_project`, and reload via `storage::load_project` -> `"api_core"` has the synced `Complete` task, `compute_card_status` is `CardStatus::Complete`, and `markdown_body` is preserved verbatim on disk.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn regression_storage_and_theme_reject_path_traversal_and_invalid_ids\b' tests/regression.rs && grep -qE 'fn regression_storage_atomic_save_leaves_no_temp_files_and_preserves_markdown\b' tests/regression.rs && grep -qE 'fn regression_audit_detects_grid_overlap_out_of_bounds_self_edge_and_hierarchy_drift\b' tests/regression.rs && grep -qE 'fn regression_cli_auto_pull_defaults_false_and_version_flag_succeeds\b' tests/regression.rs && grep -qE 'fn regression_sync_reconcile_prunes_stale_tasks_dedups_and_links_unique_features\b' tests/regression.rs && grep -qE 'fn regression_sync_pull_persists_updates_and_preserves_markdown_on_disk\b' tests/regression.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 22D: TUI, Canvas, Modal, and Editor Regression Aversion Suite

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 22D: Append TUI, canvas, modal, narrow-terminal, Unicode/control-char, and editor reload regression tests to tests/regression.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/regression.rs
READ_ONLY_REFS:
  - src/tui/app/state.rs:49-125 (App fields and helpers)
  - src/tui/app/actions.rs:18-45,830-1058 (reload_component_markdown, handle_key)
  - src/tui/modal.rs:595-668,700-750 (EditConnectionForm and ConfirmDeleteForm keys)
  - src/tui/ui.rs:34-60 (column_layout, render)
  - src/tui/canvas.rs:39-120,748-770 (ZoomLevel, CanvasViewport, render_canvas)
  - tests/e2e.rs:23-42,778-830 (TestBackend render and key helpers)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not modify any file in `src/` or remove/weaken any STEP 22C test in `tests/regression.rs`.
  - Do not use real IPs, hostnames, or emails in test fixtures (use `example.com` and `testuser`).

[PRE_GATE]
grep -qE 'fn regression_storage_and_theme_reject_path_traversal_and_invalid_ids\b' tests/regression.rs

[MUTATION_SPEC]
Goal: Lock in TUI, canvas, modal, narrow-terminal layout, Unicode/control-char sanitization, and external-editor reload invariants in `tests/regression.rs` using real `App::handle_key` and `ui::render` (`TestBackend`) paths.

Contract & Behavior:
  1. `tests/regression.rs` — append five deterministic TUI/canvas/modal/editor regression tests driven through `App::handle_key`, `ui::render` (`ratatui::backend::TestBackend`), and `App::reload_component_markdown`:
     - `Contains` edge consistency on sub-component creation and parent deletion (`a` modal flow + `d` confirm-delete flow + `audit_project` + disk reload).
     - `EditConnection` modal bracket input (`[` and `]`) when multiple outgoing connections exist (`BUG-0059`, `BUG-0062`), verifying literal bracket insertion in the `Label` field and persistence on disk.
     - Unicode wide-character (CJK/emoji), long text (120+ chars), and terminal escape/control-character sanitization (`\x1b[31m...\t...`) across `ui::render` at both standard (`120x36`) and narrow (`80x24`) sizes and all `ZoomLevel`s (`Full`, `Compact`, `Minimal`).
     - Narrow-terminal (`80x24`) and ultra-narrow (`40x16`) layout/render safety, footer visibility (`? help`, `q quit`), and `?` help modal open/close (`Esc`).
     - External editor handoff (`v` sets `pending_editor_component`) and `App::reload_component_markdown` updating in-memory state and rendering updated Unicode markdown in the detail pane.

Must still work:
  - All STEP 22C tests in `tests/regression.rs` and all existing workspace tests continue to pass without warnings.

Drops: none

Tests:
  - `regression_tui_contains_edge_stays_synced_on_subcomponent_create_and_parent_delete`: initialize workspace with `"parent_svc"`, drive `App::handle_key` (`a` -> type sub-component name/id -> `Enter`) -> assert `EdgeKind::Contains` edge exists from `"parent_svc"` to the child, `audit_project` has zero `HierarchyDrift` findings, and `load_project` persists both; then select `"parent_svc"` and delete via `d` -> `Enter` -> assert child's `parent_id` is `None`, the `Contains` edge is removed, `audit_project` has zero `HierarchyDrift`/`InvalidParent`/`DanglingConnection` findings, and `load_project` matches.
  - `regression_tui_edit_connection_label_accepts_brackets_and_persists`: initialize workspace with `"alpha"` connected to both `"beta"` and `"gamma"` (`candidates.len() > 1`), open `EditConnection` via `E`, move to `Label` (`Tab`), type `"[v2]"`, render with `TestBackend` at `80x24` -> assert rendered modal buffer contains `"[v2]"`, submit (`Enter`) -> assert reloaded connection label on disk is `Some("[v2]".to_string())`.
  - `regression_tui_unicode_wide_chars_and_control_chars_render_without_panic`: initialize workspace with a component whose name/description/markdown contain CJK wide characters (`"日本語テスト"`), a 120-char long description, and ANSI escape/control sequences (`"\x1b[31mred\x1b[0m\tinfo"`), render `ui::render` at `120x36` and `80x24` across `ZoomLevel::Full`, `Compact`, and `Minimal` -> zero panics, rendered buffer contains zero raw `'\x1b'` bytes, and `column_layout` rects stay within bounds without overlap.
  - `regression_tui_narrow_terminal_renders_cleanly_with_help_and_footer`: initialize workspace with 3 components, render `ui::render` at `80x24` -> footer row contains `? help` and `q quit`; press `?` -> help modal renders inside `80x24` with close hint; press `Esc` -> `app.modal.is_none()` and `app.mode == InputMode::Navigate`; also render normal mode and `?` help modal at ultra-narrow `40x16` without panic.
  - `regression_tui_editor_handoff_sets_pending_and_reloads_updated_markdown`: initialize workspace with `"doc_comp"`, press `v` via `App::handle_key` -> `app.pending_editor_component == Some("doc_comp".to_string())`; write updated UTF-8 markdown (`"# Updated Spec\n日本語 notes for testuser@example.com\n"`) to `.rocket/components/doc_comp.md` and call `app.reload_component_markdown("doc_comp")` -> returns `Ok(())`, `app.project.component("doc_comp").unwrap().markdown_body` matches the updated file, and `ui::render` at `80x24` renders `"Updated Spec"` in the right detail column without panic.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn regression_tui_contains_edge_stays_synced_on_subcomponent_create_and_parent_delete\b' tests/regression.rs && grep -qE 'fn regression_tui_edit_connection_label_accepts_brackets_and_persists\b' tests/regression.rs && grep -qE 'fn regression_tui_unicode_wide_chars_and_control_chars_render_without_panic\b' tests/regression.rs && grep -qE 'fn regression_tui_narrow_terminal_renders_cleanly_with_help_and_footer\b' tests/regression.rs && grep -qE 'fn regression_tui_editor_handoff_sets_pending_and_reloads_updated_markdown\b' tests/regression.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 23 Step Blocks

### STEP 23A: CLI Subprocess Functional Validation Across All Subcommands and Error Paths

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 23A: Expand `tests/e2e.rs` with compiled-binary (`CARGO_BIN_EXE_rktb`) subprocess functional tests covering every CLI subcommand (`init`, `audit`, `export`, `push`, `pull`) and invalid-argument/error exit-code path.

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/e2e.rs
READ_ONLY_REFS:
  - src/cli.rs:10-198 (Cli, Command, ExportKind, execute_command)
  - src/main.rs:6-65 (binary exit codes and error formatting)
  - tests/e2e.rs:43-150 (cross-platform mock adapter helpers)
  - tests/e2e.rs:1457-1617 (existing subprocess test)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not modify any file in `src/` or remove/weaken any existing test in `tests/e2e.rs`.
  - Do not use real IPs, hostnames, or emails in test fixtures (use `192.0.2.0/24`, `example.com`, `testuser`).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Prove through the compiled `rktb` binary (`CARGO_BIN_EXE_rktb`) that every CLI subcommand, flag combination, adapter sync roundtrip, and error/exit-code path works end-to-end across Unix and Windows.

Contract & Behavior:
  1. `tests/e2e.rs` — append two cross-platform subprocess functional tests exercising `env!("CARGO_BIN_EXE_rktb")` against isolated `tempfile::tempdir()` workspaces (reusing `write_mock_adapters_toml` / `mock_echo_command` so both `#[cfg(unix)]` and `#[cfg(windows)]` work cleanly):
     - Full subcommand lifecycle: `init`, non-strict `audit` (exits `0` even when `[ERROR]` findings exist, contrasting with `audit --strict` exiting `1`), `export --format manifest --component <id>` (exits `0`, emits component manifest TOML), `export --format roadmap` (exits `0`, emits `# <name> — Blueprint Roadmap`), `export --format json` (exits `0`, valid JSON), `--adapters-file <path> push --component <id> --adapter mock_tracker` (exits `0`, persists pushed `external_id` to disk), `--adapters-file <path> pull --adapter mock_tracker` (exits `0`, persists synced tasks to disk), followed by `audit --strict` exiting `0` with `"No audit findings."`.
     - Subprocess error and invalid-argument matrix: every error path exits non-zero and writes `"error:"` on stderr:
       a. `init` on an already-initialized workspace.
       b. `export --format manifest` without `--component`.
       c. `export --format roadmap --component <id>` (disallowed `--component`).
       d. `export --format json --component <id>` (disallowed `--component`).
       e. `export --format manifest --component nonexistent_comp` (unknown component).
       f. `--adapters-file <path> push --adapter unknown_adapter` (unknown adapter name).
       g. `--adapters-file <missing_path> pull` (missing adapters file).

Must still work:
  - All 14 existing tests in `tests/e2e.rs` and all workspace unit/regression tests continue to pass without warnings.

Drops: none

Tests:
  - `e2e_cli_binary_all_subcommands_and_adapter_roundtrip`: run `CARGO_BIN_EXE_rktb` in a tempdir through `init` (`"cli-full-e2e"`), save two scaffolded components (one with an unpushed feature, one gap) and configure `active_adapters = ["mock_tracker"]` -> `audit` (non-strict) exits `0` with `"[ERROR]"` on stdout; `audit --strict` exits `1`; `export --format manifest --component <id>` exits `0` containing `id = "<id>"`; `export --format roadmap` exits `0` containing `"# cli-full-e2e — Blueprint Roadmap"`; `export --format json` exits `0` parsing as valid JSON; `--adapters-file <path> push --component <id> --adapter mock_tracker` exits `0` and persists `pushed = true` + `external_id = Some("EXT-101")`; `--adapters-file <path> pull --adapter mock_tracker` exits `0` and persists `TaskStatus::Complete` tasks; final `audit --strict` exits `0` with `"No audit findings."`.
  - `e2e_cli_binary_error_and_invalid_flag_exit_codes`: initialize a tempdir workspace with one component `"core_svc"` and a valid mock `adapters.toml` -> run `CARGO_BIN_EXE_rktb` for all 7 error cases (duplicate `init`, `export manifest` missing `--component`, `export roadmap --component core_svc`, `export json --component core_svc`, `export manifest --component missing_id`, `push --adapter no_such_adapter`, `pull` with nonexistent `--adapters-file`) -> every invocation exits non-zero and contains `"error:"` on stderr.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn e2e_cli_binary_all_subcommands_and_adapter_roundtrip\b' tests/e2e.rs && grep -qE 'fn e2e_cli_binary_error_and_invalid_flag_exit_codes\b' tests/e2e.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 23B: Interactive TUI Workflow Functional Validation (`TestBackend`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 23B: Expand `tests/e2e.rs` with end-to-end interactive TUI functional tests covering focus cycling, canvas directional navigation, detail scrolling, card move mode, gaps-only filter, sync key triggers, and graceful quit.

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/e2e.rs
READ_ONLY_REFS:
  - src/tui/app/state.rs:21-140 (FocusColumn, InputMode, ListFilter, App)
  - src/tui/app/actions.rs:91-116,830-1055 (handle_direction_key, handle_key)
  - tests/e2e.rs:23-42,778-831 (render_app, key, rect_to_string helpers)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not modify any file in `src/` or remove/weaken any existing test in `tests/e2e.rs`.
  - Do not use real IPs, hostnames, or emails in test fixtures (use `192.0.2.0/24`, `example.com`, `testuser`).

[PRE_GATE]
grep -qE 'fn e2e_cli_binary_all_subcommands_and_adapter_roundtrip\b' tests/e2e.rs

[MUTATION_SPEC]
Goal: Verify the remaining interactive TUI user workflows end-to-end through real `App::handle_key` events, `ui::render` (`TestBackend`), and disk reload checks, including narrow-terminal (`80x24`) and long-text rendering.

Contract & Behavior:
  1. `tests/e2e.rs` — append three deterministic `TestBackend` TUI workflow tests using `App::handle_key` and `render_app`:
     - Focus cycling, canvas navigation, and detail scrolling: `Tab` cycles `FocusColumn::List` -> `Canvas` -> `Detail` -> `List` and `BackTab` reverses it; in `FocusColumn::Canvas`, directional keys (`l`/`Right`, `j`/`Down`) move selection spatially across cards; in `FocusColumn::Detail`, `j`/`Down` and `k`/`Up` scroll a long (30+ line, 120+ char lines) markdown body and update `app.detail_scroll` cleanly at both `120x36` and narrow `80x24` terminal sizes without panicking or overflowing column bounds.
     - Card move mode (`m`) and gaps-only filter (`f`): pressing `m` enters `InputMode::MoveCard`; directional keys (`Right`/`l`, `Down`/`j`) move the selected card's `GridPos`, expand `project.config.grid` if needed, and persist the updated position to disk (`storage::load_project`); pressing `Esc` exits back to `InputMode::Navigate`. Pressing `f` toggles `app.filter` to `ListFilter::GapsOnly`, hiding completed components from `visible_component_indices()` and the rendered left list column while keeping gap components visible; pressing `f` again restores `ListFilter::All` and all components.
     - Interactive sync key triggers and graceful quit: pressing `r` and `S` set status `"Syncing status from active adapters..."` (rendered in the top bar); pressing `p` on a selected component sets `"Pushing <name> to active adapters..."` (and on an empty project sets `"No component selected to push"`); pressing `q` in `InputMode::Navigate` sets `app.should_quit = true`; pressing `Ctrl+C` sets `app.should_quit = true` even when a modal is open (`?` help modal).

Must still work:
  - All existing `tests/e2e.rs` tests (including STEP 23A) and all workspace tests continue to pass without warnings.

Drops: none

Tests:
  - `e2e_tui_focus_cycling_canvas_navigation_and_detail_scrolling`: initialize workspace with 3 components positioned at `(0,0)`, `(1,0)`, and `(0,1)` where the `(0,0)` component has a 35-line markdown body with 120+ char lines and `testuser@example.com` -> verify `Tab` cycles `List` -> `Canvas` -> `Detail` -> `List` and `BackTab` reverses; focus `Canvas`, press `l` -> selects `(1,0)` component, press `h` then `j` -> selects `(0,1)` component; select `(0,0)`, focus `Detail`, render at `80x24` and `120x36` -> press `j` several times -> `app.detail_scroll > 0`, press `k` -> `app.detail_scroll` decreases, and rendered detail column stays within `column_layout` bounds.
  - `e2e_tui_move_card_mode_persists_and_gaps_filter_toggles_visibility`: initialize workspace with `"done_svc"` (one `TaskStatus::Complete` external task) at `(0,0)` and `"gap_svc"` (zero features/tasks -> `Gap`) at `(1,0)` -> select `"gap_svc"`, press `m` -> `app.mode == InputMode::MoveCard`; press `Right` then `Down` -> `"gap_svc"` moves to `(2,1)` in memory and in `storage::load_project`; press `Esc` -> `app.mode == InputMode::Navigate`; press `f` -> `app.filter == ListFilter::GapsOnly`, `"done_svc"` is excluded from `visible_component_indices()` and rendered left list at `120x36` while `"gap_svc"` remains visible; press `f` again -> `app.filter == ListFilter::All` and both components are visible again.
  - `e2e_tui_sync_key_triggers_and_graceful_quit`: initialize workspace with one component `"nav_core"` -> press `r` -> `app.status_message` contains `"Syncing status from active adapters..."` and renders in header at `80x24`; press `S` -> same sync status; press `p` -> `app.status_message` contains `"Pushing Nav Core to active adapters..."`; press `q` -> `app.should_quit` is `true`; construct a second `App` on an empty workspace -> press `p` -> `app.status_message == "No component selected to push"`; press `?` to open help modal -> press `Ctrl+C` (`KeyCode::Char('c')` with `KeyModifiers::CONTROL`) -> `app.should_quit` is `true`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn e2e_tui_focus_cycling_canvas_navigation_and_detail_scrolling\b' tests/e2e.rs && grep -qE 'fn e2e_tui_move_card_mode_persists_and_gaps_filter_toggles_visibility\b' tests/e2e.rs && grep -qE 'fn e2e_tui_sync_key_triggers_and_graceful_quit\b' tests/e2e.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 23C: Local CI & Release Pipeline Parity Validation Suite

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 23C: Create `tests/ci_parity.rs` validating `.github/workflows/ci.yml` and `.github/workflows/release.yml` invariants (pinned 40-char SHAs, OS matrix, locked commands, release archive/SHA-256 packaging) and run full local CI parity gates.

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/ci_parity.rs (NEW)
READ_ONLY_REFS:
  - .github/workflows/ci.yml:1-110 (CI jobs, SHAs, locked commands)
  - .github/workflows/release.yml:1-115 (Release matrix, archive packaging, publish gate)
  - Cargo.toml:1-51 (package metadata and excludes)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.
  - Do not modify `.github/workflows/*`, `Cargo.toml`, `scripts/*`, or any file in `src/`.
  - Do not add external dependencies to `Cargo.toml` (use `std` + `toml` + `tempfile`).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Lock in CI and Release workflow hygiene and local release-packaging parity in a dedicated `tests/ci_parity.rs` suite so regressions in workflow SHA pinning, matrix coverage, locked builds, package metadata, or release archive checksums are caught before pushing to GitHub Actions.

Contract & Behavior:
  1. `tests/ci_parity.rs` (NEW) — add three deterministic integration tests reading repo files relative to `env!("CARGO_MANIFEST_DIR")`:
     - Workflow SHA pinning & structure audit: parse `.github/workflows/ci.yml` and `.github/workflows/release.yml` line-by-line; assert every `uses:` directive pins an immutable 40-character lowercase hex SHA (`@<40 hex chars>`), top-level `permissions:` restricts `contents: read`, `ci.yml` includes `[ubuntu-latest, macos-latest, windows-latest]`, `--locked` on clippy/test/doc/package, `rustsec/audit-check`, `bash -n scripts/phased-step.sh scripts/neon-dispatch`, and `linux-git-build`; `release.yml` separates `build` and `publish` jobs with `needs: build`, `if: startsWith(github.ref, 'refs/tags/v')`, all 3 targets (`x86_64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc`), and slash sanitization of `GITHUB_REF_NAME`.
     - Package metadata & release asset parity: parse `Cargo.toml` with `toml::Value`; assert `package.name == "rocket-bench"`, `package.repository == "https://github.com/TheInfoMoose/Rocket-Bench"`, `package.license == "MIT"`, `package.readme == "README.md"`, `README.md` and `LICENSE` exist and are non-empty, and `package.exclude` contains `.github/**`, `.orrery/**`, `.phased/**`, `.tracker/**`, `scripts/**`, `STEPPED_IMPLEMENTATION_PLAN.md`, and `Rocket Factory.md`.
     - Release archive packaging & SHA-256 parity: under `#[cfg(unix)]`, stage `env!("CARGO_BIN_EXE_rktb")`, `README.md`, and `LICENSE` into a tempdir, sanitize a slash-containing ref (`"feature/release-check"` -> `"feature-release-check"`), package `rktb-feature-release-check-x86_64-unknown-linux-gnu.tar.gz` via `tar -czf`, generate `.sha256` via `sha256sum` (falling back to `shasum -a 256`), verify the checksum passes (`sha256sum -c` / `shasum -a 256 -c`), and verify `tar -tzf` lists the binary, `README.md`, and `LICENSE`. Under `#[cfg(not(unix))]`, verify the `CARGO_BIN_EXE_rktb` binary, `README.md`, and `LICENSE` exist as non-empty files and slash sanitization produces `"feature-release-check"`.

Must still work:
  - All existing unit, `tests/e2e.rs`, and `tests/regression.rs` tests pass; `cargo doc --no-deps --workspace --locked` with `RUSTDOCFLAGS="-D warnings"` and `cargo package --locked --allow-dirty --offline` succeed cleanly.

Drops: none

Tests:
  - `ci_parity_workflows_pin_shas_and_define_required_jobs`: inspect `.github/workflows/ci.yml` and `.github/workflows/release.yml` -> every `uses:` line has an exact 40-char lowercase hex SHA after `@`, and all required matrix runners, `--locked` commands, security/script checks, and `build`/`publish` release job invariants are present.
  - `ci_parity_cargo_metadata_and_release_docs_present`: parse `Cargo.toml` -> `rocket-bench`, `TheInfoMoose/Rocket-Bench`, `MIT`, `README.md`, `LICENSE`, and all required `package.exclude` entries are present and `README.md`/`LICENSE` are non-empty.
  - `ci_parity_release_archive_packaging_and_sha256_verification`: stage `CARGO_BIN_EXE_rktb`, `README.md`, and `LICENSE` in a tempdir with slash-sanitized ref `"feature/release-check"` -> archive creation, `.sha256` verification, and archive member listing (`rktb`, `README.md`, `LICENSE`) all succeed with exit 0.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo clippy --workspace --all-targets --locked -- -D warnings && cargo test --workspace --locked && RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace --locked && cargo package --locked --allow-dirty --offline && bash -n scripts/phased-step.sh scripts/neon-dispatch && grep -qE 'fn ci_parity_workflows_pin_shas_and_define_required_jobs\b' tests/ci_parity.rs && grep -qE 'fn ci_parity_cargo_metadata_and_release_docs_present\b' tests/ci_parity.rs && grep -qE 'fn ci_parity_release_archive_packaging_and_sha256_verification\b' tests/ci_parity.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 24 Step Blocks

### STEP 24A: Fix CRLF Line-Ending Handling in CI Parity Release Workflow Check

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0068`

```text
[STEP_ID]
STEP 24A: Replace LF-hardcoded job-header lookups in tests/ci_parity.rs with line-oriented parsing so release.yml workflow invariants pass on both LF and Windows CRLF checkouts.

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/ci_parity.rs
READ_ONLY_REFS:
  - .github/workflows/release.yml:1-115 (jobs.build and jobs.publish structure)
  - .github/workflows/ci.yml:1-120 (windows-latest matrix runner context)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify .github/workflows/ci.yml, .github/workflows/release.yml, .gitattributes, src/, or tests/e2e.rs.

[PRE_GATE]
grep -qE 'fn ci_parity_workflows_pin_shas_and_define_required_jobs\b' tests/ci_parity.rs

[MUTATION_SPEC]
Goal: `ci_parity_workflows_pin_shas_and_define_required_jobs` in `tests/ci_parity.rs` validates `.github/workflows/release.yml` identically on Unix LF and Windows CRLF checkouts without panicking on `\r\n` line endings (`BUG-0068`).

Contract & Behavior:
  1. `tests/ci_parity.rs`: Introduce helper `fn assert_release_workflow_invariants(workflow_path: &Path, content: &str)` (called from `ci_parity_workflows_pin_shas_and_define_required_jobs`) that parses `content` line-by-line via `.lines()` instead of `\n`-hardcoded `.find("\n  build:\n")` / `.find("\n  publish:\n")` substring matches.
  2. Line-oriented validation in `assert_release_workflow_invariants`:
     - Locate the 2-space-indented `  build:` and `  publish:` job header lines under `jobs:` (stripping trailing inline comments/whitespace on the line) and assert both exist and `build:` precedes `publish:`.
     - Inspect only the lines belonging to the `publish:` job section (lines after `  publish:` until the next 2-space-indented job header or EOF) and assert `needs: build` and `if: startsWith(github.ref, 'refs/tags/v')` are present.
     - Preserve all required release snippet checks (`x86_64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc`, `${GITHUB_REF_NAME//\//-}`, `$env:GITHUB_REF_NAME -replace '/', '-'`) so they work identically on LF and CRLF inputs.
  3. Preserve all existing `assert_all_uses_pinned_to_40_char_sha`, `assert_top_level_permissions_contents_read`, `ci.yml`, `Cargo.toml`, and release archive packaging checks unchanged.

Must still work:
  - `ci_parity_workflows_pin_shas_and_define_required_jobs`, `ci_parity_cargo_metadata_and_release_docs_present`, and `ci_parity_release_archive_packaging_and_sha256_verification` continue passing on Linux/macOS/Windows; all existing unit, `tests/e2e.rs`, and `tests/regression.rs` tests pass.

Drops: none

Tests:
  - `ci_parity_release_workflow_check_handles_crlf_line_endings`: read `.github/workflows/release.yml`, normalize to LF and replace every `\n` with `\r\n`, and pass the CRLF string through `assert_all_uses_pinned_to_40_char_sha`, `assert_top_level_permissions_contents_read`, and `assert_release_workflow_invariants` -> all three checks succeed without panicking.
  - `ci_parity_release_workflow_check_rejects_missing_or_reordered_publish_job`: pass synthetic CRLF workflow inputs where `publish:` precedes `build:` and where `publish:` omits `needs: build` to `assert_release_workflow_invariants` under `std::panic::catch_unwind` -> both invocations panic, proving ordering and dependency invariants remain enforced.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn assert_release_workflow_invariants\b' tests/ci_parity.rs && grep -qE 'fn ci_parity_release_workflow_check_handles_crlf_line_endings\b' tests/ci_parity.rs && grep -qE 'fn ci_parity_release_workflow_check_rejects_missing_or_reordered_publish_job\b' tests/ci_parity.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 25 Step Blocks

### STEP 25A: Tighten Release Workflow Indentation Checks and Negative Test Coverage

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0069`, `BUG-0070`

```text
[STEP_ID]
STEP 25A: Restrict publish job key checks in tests/ci_parity.rs to 4-space job-level indentation (BUG-0069) and expand negative tests to cover missing publish job, step-level indentation rejection, and panic message assertions (BUG-0070).

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/ci_parity.rs
READ_ONLY_REFS:
  - .github/workflows/release.yml:97-115 (publish job 4-space job-level keys)
  - tests/ci_parity.rs:101-299 (assert_release_workflow_invariants and CRLF tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify .github/workflows/release.yml, .github/workflows/ci.yml, src/, or tests/e2e.rs.

[PRE_GATE]
grep -qE 'fn assert_release_workflow_invariants\b' tests/ci_parity.rs

[MUTATION_SPEC]
Goal: `assert_release_workflow_invariants` in `tests/ci_parity.rs` accepts `needs: build` and `if: startsWith(github.ref, 'refs/tags/v')` only at 4-space job-level indentation inside `publish:` (`BUG-0069`), and negative tests explicitly verify missing `publish:`, reordered `publish:`, missing `needs: build`, and step-level indented `if:` with panic-message assertions (`BUG-0070`).

Contract & Behavior:
  1. `tests/ci_parity.rs` (`assert_release_workflow_invariants`): While scanning lines inside the `publish:` job section (`in_publish_job`), match `needs: build` and `if: startsWith(github.ref, 'refs/tags/v')` only when the raw line is a 4-space-indented job-level key (starts with exactly four ASCII spaces `"    "` followed by a non-whitespace byte — not 6+ spaces or a tab). Deeper-indented step keys or `run:` body lines must not satisfy `publish_needs_build` or `publish_tag_gate`.
  2. `tests/ci_parity.rs` (panic-message verification in negative tests): For every `std::panic::catch_unwind` negative test case against `assert_release_workflow_invariants`, extract the panic payload message (`&str` or `String`) and assert it contains the expected diagnostic substring (not just `.is_err()`):
     - Reordered `publish:` before `build:` -> panic message contains `must define \`publish:\` after \`build:\``.
     - Missing `publish:` job under `jobs:` (valid `build:` job + required release snippets, no `publish:` header) -> panic message contains `missing \`publish:\` job under \`jobs:\``.
     - `publish:` omitting `needs: build` -> panic message contains `` `publish` job must declare `needs: build` ``.
     - `publish:` with `if: startsWith(github.ref, 'refs/tags/v')` only at step-level indentation (e.g., 8 spaces under `steps:`) and omitted at 4-space job level -> panic message contains `` `publish` job must gate on `if: startsWith(github.ref, 'refs/tags/v')` ``.
  3. Preserve all existing LF/CRLF passing assertions in `ci_parity_workflows_pin_shas_and_define_required_jobs`, `ci_parity_release_workflow_check_handles_crlf_line_endings`, `ci_parity_cargo_metadata_and_release_docs_present`, and `ci_parity_release_archive_packaging_and_sha256_verification`.

Must still work:
  - Real `.github/workflows/release.yml` (both LF and synthetic CRLF) passes `assert_release_workflow_invariants` with 4-space `needs: build` and `if: startsWith(github.ref, 'refs/tags/v')`; all existing unit, `tests/e2e.rs`, `tests/regression.rs`, and `tests/ci_parity.rs` tests pass.

Drops: none

Tests:
  - `ci_parity_release_workflow_check_rejects_missing_or_reordered_publish_job`: run `assert_release_workflow_invariants` under `std::panic::catch_unwind` on synthetic CRLF fixtures for (a) reordered `publish:` before `build:`, (b) missing `publish:` job, and (c) `publish:` missing `needs: build` -> each panics with the corresponding diagnostic message substring.
  - `ci_parity_release_workflow_check_rejects_step_level_publish_gate`: run `assert_release_workflow_invariants` under `std::panic::catch_unwind` on a synthetic CRLF fixture where `publish:` has 4-space `needs: build` but `if: startsWith(github.ref, 'refs/tags/v')` appears only at 8-space step-level indentation -> panics with message containing `` `publish` job must gate on `if: startsWith(github.ref, 'refs/tags/v')` ``.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn ci_parity_release_workflow_check_rejects_missing_or_reordered_publish_job\b' tests/ci_parity.rs && grep -qE 'fn ci_parity_release_workflow_check_rejects_step_level_publish_gate\b' tests/ci_parity.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 25B: Parse NUL-Delimited `git status -z` in `scripts/phased-step.sh` `fingerprint()`

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0067`

```text
[STEP_ID]
STEP 25B: Parse NUL-delimited git status --porcelain=v1 -z output in scripts/phased-step.sh fingerprint() so paths containing spaces are hashed accurately without literal quotes (BUG-0067), and add a Linux regression test in tests/ci_parity.rs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - scripts/phased-step.sh
  - tests/ci_parity.rs
READ_ONLY_REFS:
  - scripts/phased-step.sh:235-286 (fingerprint, changed_since_snapshot, snap_has_path)
  - .github/workflows/ci.yml:68-74 (scripts job checks)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify scripts/neon-dispatch, .github/workflows/, or src/.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `fingerprint()` in `scripts/phased-step.sh` hashes dirty/untracked files whose paths contain spaces without literal double quotes, so `changed_since_snapshot()` recognizes newly gitignored unchanged files with spaces instead of recording `DELETED  "..."` (`BUG-0067`).

Contract & Behavior:
  1. `scripts/phased-step.sh` (`fingerprint()`): Replace the newline-delimited `git -c core.quotePath=false status --porcelain=v1 --no-renames --untracked-files=all | awk ...` pipeline with NUL-delimited `git status --porcelain=v1 -z --no-renames --untracked-files=all` read via `while IFS= read -r -d '' entry; do ... done`. Extract the unquoted path with `${entry:3}` (skipping entries shorter than 4 characters or empty paths), hash existing regular files (`[[ -f "$p" ]]`) with `sha256sum -- "$p" | cut -d' ' -f1`, emit `DELETED  <path>` otherwise, and pipe through `sort -u` to preserve the exact `"<sha256|DELETED>  <path>"` format and collation compatibility with `changed_since_snapshot()`'s `comm -3 <(sort -u "${SNAP}/tree") <(fingerprint)`.
  2. `scripts/phased-step.sh` must remain valid Bash (`bash -n scripts/phased-step.sh`) and free of shellcheck error-level issues (`shellcheck -S error`).
  3. `tests/ci_parity.rs`: Add a `#[cfg(target_os = "linux")]` integration test `ci_parity_phased_step_fingerprint_handles_paths_with_spaces` that initializes a temporary git repo (`user.name = "testuser"`, `user.email = "testuser@example.com"`), commits a minimal phased `STEPPED_IMPLEMENTATION_PLAN.md` allowing `.gitignore`, creates an untracked file with a space in its path (`.agents/my note.txt`), runs `scripts/phased-step.sh start 1A`, adds `.agents/` to `.gitignore`, and verifies:
     - `.git/phased/snap/1A/tree` records a 64-char hex SHA-256 hash (not `DELETED`) followed by `  .agents/my note.txt` (unquoted).
     - `scripts/phased-step.sh check 1A --no-gate` exits 0 (newly gitignored unchanged file with spaces is not flagged as out-of-scope).
     - Modifying `.agents/my note.txt` afterward causes `scripts/phased-step.sh check 1A --no-gate` to exit non-zero and report `.agents/my note.txt` as changed outside `ALLOWED_FILES`.

Must still work:
  - `scripts/phased-step.sh` `start`, `check`, `commit`, `defer`, `status`, and `new-phase` continue working for normal paths without spaces, deleted files, and newly gitignored unchanged files; `cargo test --workspace` continues passing on Linux, macOS, and Windows (the shell-execution test is gated with `#[cfg(target_os = "linux")]`).

Drops: none

Tests:
  - `ci_parity_phased_step_fingerprint_handles_paths_with_spaces` (`#[cfg(target_os = "linux")]`): in a tempdir git repo with untracked `.agents/my note.txt`, run `scripts/phased-step.sh start 1A`, append `.agents/` to `.gitignore`, run `scripts/phased-step.sh check 1A --no-gate` -> snapshot records `<64-hex-sha256>  .agents/my note.txt` and `check` exits 0; then modify `.agents/my note.txt` and re-run `check 1A --no-gate` -> exits non-zero and output names `.agents/my note.txt`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash -n scripts/phased-step.sh && grep -qE 'porcelain=v1.*-z|-z.*porcelain=v1' scripts/phased-step.sh && grep -qE 'fn ci_parity_phased_step_fingerprint_handles_paths_with_spaces\b' tests/ci_parity.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 26 Step Blocks

### STEP 26A: Box `RbError::TomlParse` Source to Fix Windows `clippy::result_large_err`

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0072`

```text
[STEP_ID]
STEP 26A: Box `toml::de::Error` inside `RbError::TomlParse` in `src/error.rs` and update its constructors in `src/storage.rs` and `src/adapter.rs` so `RbError` stays strictly below Clippy's 128-byte `result_large_err` threshold (`BUG-0072`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/error.rs
  - src/storage.rs
  - src/adapter.rs
READ_ONLY_REFS:
  - src/error.rs:1-54 (RbError definition and RbResult alias)
  - src/storage.rs:343-348,401-406,671-700 (TomlParse constructors and tests)
  - src/adapter.rs:124-142 (load_adapters_file TomlParse constructor)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not add `#[allow(clippy::result_large_err)]` anywhere, do not change `RbError`'s formatted `Display` strings, and do not modify `Cargo.toml`, `.github/`, or `scripts/`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Eliminate the `clippy::result_large_err` failure on `windows-latest` (`BUG-0072`) by boxing the large `toml::de::Error` payload inside `RbError::TomlParse` so `std::mem::size_of::<RbError>() < 128` without suppressing any Clippy lints.

Contract & Behavior:
  1. `src/error.rs`: Change `RbError::TomlParse`'s `source` field type from `toml::de::Error` to `Box<toml::de::Error>` while keeping the variant name (`TomlParse`), `path: PathBuf` field, `#[source]` attribute, and `#[error("TOML parse error in {path}: {source}")]` display format unchanged. Keep `pub type RbResult<T> = std::result::Result<T, RbError>;` and all other `RbError` variants unchanged.
  2. `src/storage.rs` and `src/adapter.rs`: Update every `RbError::TomlParse { path, source }` construction site (`src/storage.rs` `load_project` for `project.toml` and component `.toml` files; `src/adapter.rs` `load_adapters_file`) to pass `source: Box::new(source)`.
  3. `src/error.rs` (`#[cfg(test)] mod tests`): Add unit tests proving `std::mem::size_of::<RbError>() < 128` and proving `RbError::TomlParse` preserves both its `"TOML parse error in <path>:"` display format and its `std::error::Error::source()` chain.

Must still work:
  - All `storage` and `adapter` callers and pattern matches (`Err(RbError::TomlParse { .. })`), `Display` error formatting for malformed `project.toml`, component `.toml`, and `adapters.toml`, and `cargo clippy --workspace --all-targets -- -D warnings` with zero `#[allow(clippy::result_large_err)]` attributes.

Drops: none

Tests:
  - `rb_error_size_is_below_clippy_large_err_threshold`: assert `std::mem::size_of::<RbError>() < 128` -> passes with clear diagnostic showing actual byte size on failure.
  - `toml_parse_error_preserves_display_and_source`: parse invalid TOML (`"= invalid"`) via `toml::from_str::<toml::Value>`, wrap in `RbError::TomlParse { path: PathBuf::from("sample.toml"), source: Box::new(err) }` -> `to_string()` contains `"TOML parse error in sample.toml:"` and `std::error::Error::source(&rb_err).is_some()`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'source:\s*Box<toml::de::Error>' src/error.rs && grep -qE 'fn rb_error_size_is_below_clippy_large_err_threshold\b' src/error.rs && grep -qE 'fn toml_parse_error_preserves_display_and_source\b' src/error.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 26B: Upgrade `ratatui` to `0.30` (No `layout-cache`) and `crossterm` to `0.29`

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0073`
* **Restaged:** 1

```text
[STEP_ID]
STEP 26B: Upgrade `ratatui` to `0.30` (with `default-features = false`, omitting `layout-cache`) and `crossterm` to `0.29` in `Cargo.toml`/`Cargo.lock` to remove `paste` and upgrade `lru` to patched `>= 0.18.2`, and add a `Cargo.lock` regression test in `tests/ci_parity.rs` (`BUG-0073`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - Cargo.lock
  - tests/ci_parity.rs
READ_ONLY_REFS:
  - Cargo.toml:1-51 (package metadata, rust-version 1.88, dependencies)
  - src/tui/terminal.rs:7-78 (CrosstermBackend and crossterm event/terminal usage)
  - src/tui/ui.rs:3-7,330-345 (ratatui widgets and layout imports)
  - tests/ci_parity.rs:1-15,203-240 (repo_root helper and workflow parity tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `.github/workflows/ci.yml`, `src/`, `tests/e2e.rs`, `tests/regression.rs`, or `scripts/`. Do not raise `rust-version` above `1.88` or weaken `[lints.rust] unsafe_code = "forbid"`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Resolve all 3 RustSec audit warnings in `Cargo.lock` (`RUSTSEC-2024-0436` unmaintained `paste`, `RUSTSEC-2026-0002` and `RUSTSEC-2026-0253` unsound `lru`) by upgrading to `ratatui 0.30` without `layout-cache` and `crossterm 0.29`, and lock the clean lockfile invariant with a test (`BUG-0073`).

Contract & Behavior:
  1. `Cargo.toml`: Under `[dependencies]`, update `ratatui` to version `"0.30"` with `default-features = false` and only the required features (including `"crossterm"`, plus `"std"` if required by `ratatui 0.30`, and explicitly omitting `"layout-cache"`), and update `crossterm` to `"0.29"`. Leave all other dependencies, package metadata, `rust-version = "1.88"`, and `[lints.rust]` unchanged.
  2. `Cargo.lock`: Regenerate `Cargo.lock` so `cargo check --workspace --all-targets --locked` passes cleanly, `ratatui` resolves to `0.30.x`, `crossterm` resolves to `0.29.x`, `paste` does not appear as a `[[package]]` in `Cargo.lock`, and every `lru` `[[package]]` in `Cargo.lock` (unconditional dependency of `ratatui-core 0.1.x`) is at a patched version `>= 0.18.2` (fixing `RUSTSEC-2026-0002` and `RUSTSEC-2026-0253`).
  3. `tests/ci_parity.rs`: Add integration test `ci_parity_cargo_lock_excludes_flagged_rustsec_crates` that reads `Cargo.lock` from `repo_root()`, parses its `[[package]]` entries (e.g. via `toml::from_str::<toml::Value>`), and asserts:
     - a `ratatui` package exists with a version starting with `"0.30."`;
     - a `crossterm` package exists with a version starting with `"0.29."`;
     - no package has `name == "paste"`;
     - any package with `name == "lru"` has semver `(major, minor, patch) >= (0, 18, 2)` (excluding all versions flagged by `RUSTSEC-2026-0002` and `RUSTSEC-2026-0253`).

Must still work:
  - All existing library, binary, E2E, regression, and CI parity tests (`cargo test --workspace --locked`), `cargo doc --no-deps --workspace --locked`, and `cargo clippy --workspace --all-targets --locked -- -D warnings` with zero warnings across all TUI rendering and `TestBackend` tests.

Drops: none

Tests:
  - `ci_parity_cargo_lock_excludes_flagged_rustsec_crates`: read and parse `Cargo.lock` -> verifies `ratatui` is `0.30.*`, `crossterm` is `0.29.*`, `paste` is absent from `Cargo.lock`, and any `lru` package in `Cargo.lock` has version `>= 0.18.2`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo check --workspace --all-targets --locked && grep -qE 'ratatui.*0\.30' Cargo.toml && grep -qE 'crossterm.*0\.29' Cargo.toml && grep -qE 'fn ci_parity_cargo_lock_excludes_flagged_rustsec_crates\b' tests/ci_parity.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 26C: Migrate CI Security Audit to `cargo-audit`

* **Recommended Command:** `/goal`
* **Advances:** `TASK-0150`, `BUG-0071`
* **Restaged:** 1

```text
[STEP_ID]
STEP 26C: Replace `rustsec/audit-check@v2.0.0` in `.github/workflows/ci.yml` with pinned `dtolnay/rust-toolchain`, `Swatinem/rust-cache`, `cargo install cargo-audit --locked`, and `cargo audit --deny warnings`, and update `tests/ci_parity.rs` invariants (`TASK-0150`, `BUG-0071`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/ci.yml
  - tests/ci_parity.rs
READ_ONLY_REFS:
  - .github/workflows/ci.yml:1-110 (pinned action SHAs, top-level permissions, security-and-scripts job)
  - tests/ci_parity.rs:14-100,203-240 (SHA pinning helper, permissions helper, ci_required_snippets)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `.github/workflows/release.yml`, `Cargo.toml`, `Cargo.lock`, `src/`, or `scripts/`. Do not add `checks: write` to workflow or job permissions.

[PRE_GATE]
grep -qE 'fn ci_parity_cargo_lock_excludes_flagged_rustsec_crates\b' tests/ci_parity.rs

[MUTATION_SPEC]
Goal: Eliminate the HTTP 403 `Resource not accessible by integration` failure and deprecated Node 20 `rustsec/audit-check` action in CI (`BUG-0071`, `TASK-0150`) by running `cargo audit --deny warnings` directly inside the `security-and-scripts` job under `permissions: contents: read`, and enforce the new invariants in `tests/ci_parity.rs`.

Contract & Behavior:
  1. `.github/workflows/ci.yml`:
     - Keep top-level `permissions: contents: read` unchanged; do not add `checks: write` at workflow or job level.
     - In job `security-and-scripts` (`runs-on: ubuntu-latest`), remove the `rustsec/audit-check` step (and its `token: ${{ secrets.GITHUB_TOKEN }}` input) and replace it with steps reusing the exact 40-char SHA-pinned actions already used in `ci.yml`:
       a. `Checkout`: `actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2`
       b. `Install Rust toolchain`: `dtolnay/rust-toolchain@4cda84d5c5c54efe2404f9d843567869ab1699d4 # stable` (`with: toolchain: stable`)
       c. `Cache Cargo`: `Swatinem/rust-cache@98c8021b550208e191a6a3145459bfc9fb29c4c0 # v2.8.0`
       d. `Install cargo-audit`: `run: cargo install cargo-audit --locked`
       e. `Security audit`: `run: cargo audit --deny warnings`
       f. `Validate shell scripts`: preserve `run: bash -n scripts/phased-step.sh scripts/neon-dispatch && shellcheck -S error scripts/phased-step.sh scripts/neon-dispatch` unchanged.
     - Ensure every `uses:` directive in `.github/workflows/ci.yml` remains pinned to a 40-char lowercase hex SHA and no reference to `rustsec/audit-check` remains anywhere in `.github/workflows/ci.yml`.
  2. `tests/ci_parity.rs`:
     - In `ci_parity_workflows_pin_shas_and_define_required_jobs`, update `ci_required_snippets` to replace `"rustsec/audit-check@"` with `"cargo install cargo-audit --locked"` and `"cargo audit --deny warnings"`.
     - Add integration test `ci_parity_security_audit_uses_cargo_audit_without_audit_check_action` that reads `.github/workflows/ci.yml` and asserts:
       - `ci_content` contains `"cargo install cargo-audit --locked"` and `"cargo audit --deny warnings"`;
       - `!ci_content.contains("rustsec/audit-check")`;
       - `!ci_content.contains("checks: write")`;
       - `assert_top_level_permissions_contents_read(&ci_path, &ci_content)` passes;
       - `assert_all_uses_pinned_to_40_char_sha(&ci_path, &ci_content)` passes.

Must still work:
  - All other jobs in `.github/workflows/ci.yml` (`check` 3-OS matrix, `linux-git-build`, `Validate shell scripts` step, triggers including weekly `schedule`), `.github/workflows/release.yml`, and every existing test in `tests/ci_parity.rs`.

Drops: GitHub Checks API annotation posting from `rustsec/audit-check@v2.0.0` in `.github/workflows/ci.yml` (replaced by `cargo audit --deny warnings` CLI output in the `Security Audit & Script Checks` job per `TASK-0150`).

Tests:
  - `ci_parity_workflows_pin_shas_and_define_required_jobs`: reads `.github/workflows/ci.yml` and `.github/workflows/release.yml` -> passes with `"cargo install cargo-audit --locked"` and `"cargo audit --deny warnings"` required.
  - `ci_parity_security_audit_uses_cargo_audit_without_audit_check_action`: reads `.github/workflows/ci.yml` -> verifies `cargo install cargo-audit --locked`, `cargo audit --deny warnings`, absence of `rustsec/audit-check` and `checks: write`, `permissions: contents: read`, and 40-char SHA pinning on all `uses:` lines.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'cargo install cargo-audit --locked' .github/workflows/ci.yml && grep -qE 'cargo audit --deny warnings' .github/workflows/ci.yml && grep -qE 'fn ci_parity_security_audit_uses_cargo_audit_without_audit_check_action\b' tests/ci_parity.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 27 Step Blocks

### STEP 27A: Pin & Cache `cargo-audit` in CI and Harden Security Audit Parity Checks

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0074`, `BUG-0076`

```text
[STEP_ID]
STEP 27A: Pin `cargo-audit` to `0.23.0` and cache `~/.cargo/bin/cargo-audit` via SHA-pinned `actions/cache` in `.github/workflows/ci.yml` (`BUG-0074`), and replace raw substring checks in `tests/ci_parity.rs` with job-, comment-, and order-scoped structural checks (`BUG-0076`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/ci.yml
  - tests/ci_parity.rs
READ_ONLY_REFS:
  - .github/workflows/ci.yml:59-82 (security-and-scripts job)
  - tests/ci_parity.rs:14-241,753-778 (SHA pinning, permissions, release workflow structural helper, and security audit tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `.github/workflows/release.yml`, `Cargo.toml`, `Cargo.lock`, `src/`, or `scripts/`. Do not add job-level `permissions:` to `security-and-scripts` or weaken top-level `permissions: contents: read`.

[PRE_GATE]
grep -qE 'fn ci_parity_security_audit_uses_cargo_audit_without_audit_check_action\b' tests/ci_parity.rs

[MUTATION_SPEC]
Goal: Pin `cargo-audit` to exact version `0.23.0` and cache its binary in `.github/workflows/ci.yml`'s `security-and-scripts` job (`BUG-0074`), and harden `tests/ci_parity.rs` so security-audit workflow invariants are verified line-by-line with comment stripping, job scoping, step ordering, exact version pinning, and job-level permission rejection (`BUG-0076`).

Contract & Behavior:
  1. `.github/workflows/ci.yml` (`security-and-scripts` job):
     - Keep top-level `permissions: contents: read` unchanged and do not add any job-level `permissions:` key to `security-and-scripts`.
     - Replace the ineffective `Cache Cargo` (`Swatinem/rust-cache`) step inside `security-and-scripts` with a `Cache cargo-audit` step (`id: cache-cargo-audit`) using `actions/cache@d4323d4df104b026c6a166049fb557cb5d0bedfc # v4.2.0` with `path: ~/.cargo/bin/cargo-audit` and `key: ${{ runner.os }}-${{ runner.arch }}-cargo-audit-0.23.0`.
     - Update `Install cargo-audit` to run only on cache miss (`if: steps.cache-cargo-audit.outputs.cache-hit != 'true'`) with `run: cargo install cargo-audit --version 0.23.0 --locked`.
     - Keep `Checkout`, `Install Rust toolchain` (`dtolnay/rust-toolchain`, stable), `Security audit` (`run: cargo audit --deny warnings`, strictly after `Install cargo-audit`), and `Validate shell scripts` intact. Leave `check` and `linux-git-build` jobs unchanged.
  2. `tests/ci_parity.rs`:
     - Add a line-by-line structural helper `assert_security_audit_workflow_invariants(workflow_path: &Path, content: &str)` (modeled on `assert_release_workflow_invariants`) that handles LF and CRLF line endings identically, strips YAML `#` comments before inspection, and asserts:
       a. `assert_top_level_permissions_contents_read(workflow_path, content)` and `assert_all_uses_pinned_to_40_char_sha(workflow_path, content)` pass.
       b. No non-comment line anywhere in the workflow contains `rustsec/audit-check`.
       c. A 2-space indented `security-and-scripts:` job exists under `jobs:`.
       d. No 4-space indented job-level `permissions:` key (whether inline such as `permissions: write-all` or multi-line such as `permissions:` followed by `checks:  write`) appears inside `security-and-scripts:`.
       e. Inside `security-and-scripts:` (not in any other job), no step uses `Swatinem/rust-cache`.
       f. Inside `security-and-scripts:`, in strictly increasing line order:
          - a pinned `actions/cache@<40-char-sha>` step caching `~/.cargo/bin/cargo-audit` whose `key:` includes the exact pinned `cargo-audit` version;
          - a conditional `cache-hit != 'true'` guard and `cargo install cargo-audit --version <MAJOR.MINOR.PATCH> --locked` command where `<MAJOR.MINOR.PATCH>` consists of three dot-separated ASCII integers with no caret/tilde/wildcard prefix and matches the version in the cache `key:`;
          - a `cargo audit --deny warnings` command strictly after the install line.
     - In `ci_parity_workflows_pin_shas_and_define_required_jobs`, remove the stale unpinned `"cargo install cargo-audit --locked"` (and redundant `"cargo audit --deny warnings"`) raw substring checks from `ci_required_snippets` and call `assert_security_audit_workflow_invariants(&ci_path, &ci_content)` while keeping all `check` and `linux-git-build` assertions intact.
     - Update `ci_parity_security_audit_uses_cargo_audit_without_audit_check_action` to run `assert_security_audit_workflow_invariants` on `.github/workflows/ci.yml` for both original LF and synthetic `\r\n` CRLF content.
     - Add negative unit tests calling `assert_security_audit_workflow_invariants` via `std::panic::catch_unwind` to prove each defect class is rejected.

Must still work:
  - All other jobs in `.github/workflows/ci.yml` (`check` 3-OS matrix, `linux-git-build`, `Validate shell scripts`, triggers including weekly `schedule`), `.github/workflows/release.yml`, and all existing tests in `tests/ci_parity.rs` and `cargo test --workspace`.

Drops: `Swatinem/rust-cache` step inside the `security-and-scripts` job in `.github/workflows/ci.yml` (ineffective there because `security-and-scripts` never compiles workspace crates and `Swatinem/rust-cache` does not cache `~/.cargo/bin`; replaced by `actions/cache` targeting `~/.cargo/bin/cargo-audit` per `BUG-0074`).

Tests:
  - `ci_parity_security_audit_uses_cargo_audit_without_audit_check_action`: reads `.github/workflows/ci.yml` and runs `assert_security_audit_workflow_invariants` on both original content and synthetic CRLF content -> passes.
  - `ci_parity_security_audit_rejects_commented_or_reordered_or_misplaced_commands`: tests synthetic CI workflows with (a) `# cargo audit --deny warnings` commented out, (b) `cargo audit --deny warnings` placed before `cargo install cargo-audit --version 0.23.0 --locked`, and (c) install/audit steps placed inside another job outside `security-and-scripts:` -> each panics in `assert_security_audit_workflow_invariants`.
  - `ci_parity_security_audit_rejects_unpinned_version_or_job_permissions`: tests synthetic CI workflows with (a) unpinned `cargo install cargo-audit --locked`, (b) caret-ranged `cargo install cargo-audit --version ^0.23.0 --locked`, (c) cache key version mismatching install version, (d) job-level `permissions: write-all` inside `security-and-scripts:`, (e) multi-line job-level `permissions:` with `checks:  write` inside `security-and-scripts:`, and (f) non-comment `rustsec/audit-check` reference -> each panics in `assert_security_audit_workflow_invariants`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'actions/cache@d4323d4df104b026c6a166049fb557cb5d0bedfc' .github/workflows/ci.yml && grep -qE 'cargo install cargo-audit --version 0\.23\.0 --locked' .github/workflows/ci.yml && grep -qE 'fn assert_security_audit_workflow_invariants\b' tests/ci_parity.rs && grep -qE 'fn ci_parity_security_audit_rejects_commented_or_reordered_or_misplaced_commands\b' tests/ci_parity.rs && grep -qE 'fn ci_parity_security_audit_rejects_unpinned_version_or_job_permissions\b' tests/ci_parity.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 27B: Enforce SemVer Pre-Release Precedence for `lru` in `tests/ci_parity.rs`

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0075`

```text
[STEP_ID]
STEP 27B: Replace `parse_semver_core` in `tests/ci_parity.rs` with full SemVer pre-release-aware comparison (`is_semver_at_least`) so `lru` pre-releases below `0.18.2` are rejected (`BUG-0075`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/ci_parity.rs
READ_ONLY_REFS:
  - tests/ci_parity.rs:669-751 (parse_semver_core and ci_parity_cargo_lock_excludes_flagged_rustsec_crates)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `Cargo.toml`, `Cargo.lock`, `.github/`, `src/`, or `scripts/`. Do not weaken existing `ratatui`, `crossterm`, `paste`, or `lru` checks in `ci_parity_cargo_lock_excludes_flagged_rustsec_crates`.

[PRE_GATE]
grep -qE 'fn ci_parity_cargo_lock_excludes_flagged_rustsec_crates\b' tests/ci_parity.rs

[MUTATION_SPEC]
Goal: Enforce SemVer 2.0.0 pre-release precedence when checking `lru >= 0.18.2` in `tests/ci_parity.rs` so pre-release versions such as `0.18.2-alpha.1` are rejected instead of falsely passing `ci_parity_cargo_lock_excludes_flagged_rustsec_crates` (`BUG-0075`).

Contract & Behavior:
  1. `tests/ci_parity.rs`: Replace `parse_semver_core` with a SemVer-aware helper `is_semver_at_least(version: &str, min_stable: (u64, u64, u64)) -> bool` that:
     - Splits off optional `+<build>` metadata first (rejecting an empty `<build>` suffix such as `"0.18.2+"`, and ensuring hyphens inside `+<build>` such as `"0.18.2+exp-2026"` are treated as build metadata rather than pre-release identifiers).
     - Splits the remaining portion on the first `-` into `<core>` and optional `<prerelease>` (rejecting an empty `<prerelease>` suffix such as `"0.18.2-"` or `"0.18.2-+meta"`).
     - Parses `<core>` as exactly three dot-separated ASCII `u64` components `(major, minor, patch)`, panicking with a diagnostic containing `version` on any malformed input.
     - Returns `true` iff `(major, minor, patch) > min_stable` OR (`(major, minor, patch) == min_stable` and no `<prerelease>` suffix is present); returns `false` otherwise (so `0.18.2-alpha.1 < 0.18.2`, `0.18.2+build.1 >= 0.18.2`, and `0.18.3-alpha.1 >= 0.18.2`).
  2. `tests/ci_parity.rs` (`ci_parity_cargo_lock_excludes_flagged_rustsec_crates`): Update the `"lru"` match arm to assert `is_semver_at_least(version, (0, 18, 2))` while preserving the `ratatui` (`0.30.`), `crossterm` (`0.29.`), and `paste` (forbidden) checks unchanged.
  3. `tests/ci_parity.rs`: Add unit tests verifying accepted versions, rejected pre-releases and lower versions, build-metadata handling, and panic diagnostics on malformed SemVer strings.

Must still work:
  - `ci_parity_cargo_lock_excludes_flagged_rustsec_crates` passes on the current `Cargo.lock` (`ratatui 0.30.2`, `crossterm 0.29.0`, `lru 0.18.5`, no `paste`), and all other tests in `tests/ci_parity.rs` and `cargo test --workspace` pass cleanly.

Drops: none

Tests:
  - `ci_parity_semver_rejects_prerelease_below_minimum_and_accepts_stable_or_higher`: calls `is_semver_at_least(v, (0, 18, 2))` -> returns `true` for `"0.18.2"`, `"0.18.2+build.1"`, `"0.18.2+exp-2026"`, `"0.18.3-alpha.1"`, `"0.18.5"`, `"1.0.0-rc.1"` and `false` for `"0.18.1"`, `"0.18.2-alpha.1"`, `"0.18.2-rc.1+build.5"`, `"0.18.2-0"`, `"0.17.9"`.
  - `ci_parity_semver_rejects_malformed_version_strings`: calls `is_semver_at_least(v, (0, 18, 2))` inside `std::panic::catch_unwind` -> panics for `"0.18"`, `"0.18.2.1"`, `"0.18.2-"`, `"0.18.2+"`, `"0.18.2-+meta"`, `"not-a-version"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn is_semver_at_least\b' tests/ci_parity.rs && grep -qE 'fn ci_parity_semver_rejects_prerelease_below_minimum_and_accepts_stable_or_higher\b' tests/ci_parity.rs && grep -qE 'fn ci_parity_semver_rejects_malformed_version_strings\b' tests/ci_parity.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 28 Step Blocks

### STEP 28A: Reject Job-Level `permissions:` Across All CI Jobs in `tests/ci_parity.rs`

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0077`

```text
[STEP_ID]
STEP 28A: Reject job-level `permissions:` declarations across all jobs in `ci.yml` inside `assert_security_audit_workflow_invariants` and add sibling-job regression tests.

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/ci_parity.rs
READ_ONLY_REFS:
  - .github/workflows/ci.yml:1-124 (top-level `permissions: contents: read`; jobs `check`, `security-and-scripts`, `linux-git-build`)
  - tests/ci_parity.rs:853-935,1103-1130,1210-1273 (`assert_security_audit_workflow_invariants`, `valid_synthetic_security_ci`, `ci_parity_security_audit_rejects_unpinned_version_or_job_permissions`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `src/`, or `scripts/`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Restore whole-workflow job-level `permissions:` rejection across every job in `ci.yml` inside `assert_security_audit_workflow_invariants` so sibling jobs (`check`, `linux-git-build`, or any future job) cannot add `permissions: write-all` or `permissions:\n      checks: write` undetected.

Contract & Behavior:
  1. `tests/ci_parity.rs` (`assert_security_audit_workflow_invariants`):
     - While scanning under top-level `jobs:`, track the active job name whenever a 2-space-indented job header (`  <job>:`) is parsed (after stripping inline `#` comments and trimming).
     - Inspect 4-space-indented job-level keys (`    <key>:...`, where bytes `0..4` are ASCII spaces and byte `4` is non-whitespace) for EVERY job under `jobs:` — before skipping non-`security-and-scripts` jobs.
     - If any job declares a 4-space-indented key starting with `permissions:` (whether inline scalar such as `permissions: write-all` or multi-line mapping such as `permissions:` followed by `checks: write`), panic with a message containing `<workflow_path>:<line>`, the active job name, and `must not define job-level \`permissions:\``.
     - Ignore comment-only lines (`# ...`) and strip `#` comments prior to key inspection so commented `# permissions: write-all` inside any job does not trigger a panic.
     - Keep all `security-and-scripts`-specific step checks (cache, install, audit, `Swatinem/rust-cache` rejection) scoped strictly to `security-and-scripts:`.

Must still work:
  - `ci_parity_workflows_pin_shas_and_define_required_jobs` and `ci_parity_security_audit_uses_cargo_audit_without_audit_check_action` pass on `.github/workflows/ci.yml` (both LF and CRLF) and `.github/workflows/release.yml`.
  - All existing negative assertions in `ci_parity_security_audit_rejects_commented_or_reordered_or_misplaced_commands` and `ci_parity_security_audit_rejects_unpinned_version_or_job_permissions` (including inline and multi-line `permissions:` inside `security-and-scripts:`) continue to pass with their expected panic substrings.

Drops: none

Tests:
  - `ci_parity_security_audit_rejects_sibling_job_permissions`: constructs synthetic `ci.yml` variants from `valid_synthetic_security_ci()` and calls `assert_security_audit_workflow_invariants` -> panics with `must not define job-level \`permissions:\`` for (a) `    permissions: write-all` under `jobs.check`, (b) multi-line `    permissions:\n      checks: write` under `jobs.check`, and (c) multi-line `    permissions:\n      checks: write` under an added sibling job `jobs.linux-git-build`; passes when `jobs.check` contains only a commented `    # permissions: write-all`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn ci_parity_security_audit_rejects_sibling_job_permissions\b' tests/ci_parity.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 28B: Harden Step Cohesion, Guard Correlation, `run:` Parsing & `assert_panics_with` in `tests/ci_parity.rs`

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0078`

```text
[STEP_ID]
STEP 28B: Harden `assert_security_audit_workflow_invariants` step cohesion, cache `id:`/`if:` guard correlation, strict `run:`-only command parsing, unguarded `cargo audit` enforcement, and generalize `assert_panics_with` in `tests/ci_parity.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/ci_parity.rs
READ_ONLY_REFS:
  - .github/workflows/ci.yml:59-87 (`security-and-scripts` job steps)
  - tests/ci_parity.rs:260-275,836-1273 (`assert_panics_with`, `is_exact_semver`, `key_contains_exact_version`, `assert_security_audit_workflow_invariants`, `valid_synthetic_security_ci`, security-audit tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `src/`, or `scripts/`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Close all remaining false-pass parser gaps in `assert_security_audit_workflow_invariants` and remove the stale hardcoded helper name from `assert_panics_with`.

Contract & Behavior:
  1. `tests/ci_parity.rs` (`assert_security_audit_workflow_invariants` — discrete step parsing inside `security-and-scripts:`):
     - Parse steps under `security-and-scripts:` `steps:` as discrete step records delimited by step-list entries (lines at step indentation starting with `- `, e.g. `      - `, when not inside a multi-line `run:` block scalar). Capture step keys regardless of order within a step (in particular, `id:` may appear before or after `uses:`).
     - Single-step `actions/cache` cohesion: for each step, capture `id:` (inline `#` comment stripped, trimmed, surrounding single/double quotes stripped), `uses:` action/SHA (validating 40-char lowercase hex SHA on `actions/cache@...`), and `with:` child keys `path:` and `key:` (captured only while inside that step's `with:` mapping). Require a single `actions/cache` step in `security-and-scripts:` to supply all four: valid 40-char lowercase hex SHA `actions/cache@...`, non-empty `id:`, `with.path == "~/.cargo/bin/cargo-audit"`, and `with.key` containing the exact pinned `cargo-audit` install version (verified via `key_contains_exact_version`). Two separate `actions/cache` steps where one defines `path: ~/.cargo/bin/cargo-audit` and another defines a versioned `key:` must panic.
     - Cache `id:` <-> install `if:` guard correlation: on the `cargo install cargo-audit` step, require a step-level `if:` whose normalized expression (after stripping inline `#` comments, trimming whitespace, and optionally unwrapping an outer `${{ ... }}` expression wrapper) matches `steps.<cache_id>.outputs.cache-hit != 'true'` (accepting `'true'` or `"true"`), where `<cache_id>` is the exact `id:` captured from that cohesive `actions/cache` step. Panic on missing cache `id:`, missing install `if:`, mismatched step ID (e.g., `steps.wrong-id.outputs.cache-hit != 'true'`), or compound/prefixed expressions (e.g., `false && steps.<cache_id>.outputs.cache-hit != 'true'`).
     - Strict `run:`-only command matching: collect runnable command lines ONLY from inline `run: <cmd>` / `- run: <cmd>` scalars and indented body lines of multi-line YAML `run:` block scalars (`run: |`, `|-`, `|+`, `>`, `>-`, `>+`, staying inside the block while leading-space indentation is strictly greater than the `run:` key column and exiting once indentation returns to or below that column). Never treat `name:`, `id:`, `uses:`, `if:`, `with:`, or `env:` lines as commands.
       - A `cargo install cargo-audit` command line must have whitespace-split tokens starting with `["cargo", "install", "cargo-audit"]`, containing `"--locked"`, and containing `"--version"` immediately followed by an exact `<MAJOR.MINOR.PATCH>` token (`is_exact_semver`).
       - A `cargo audit --deny warnings` command line must have whitespace-split tokens starting with `["cargo", "audit"]` and containing adjacent `["--deny", "warnings"]` (so `name: Run cargo audit --deny warnings` and `run: echo cargo audit --deny warnings` do NOT satisfy the check).
     - Unguarded `cargo audit` step & ordering: require the step running `cargo audit --deny warnings` to have no step-level `if:` condition and to be a distinct step appearing strictly after the `cargo install cargo-audit` step (so combining install and audit inside one guarded `run: |` step or adding `if:` to the audit step panics). Preserve the requirement that the `cargo install cargo-audit` step appears strictly after the cohesive `actions/cache` step.
     - Preserve existing panic message substrings relied upon by existing tests: `must cache \`cargo-audit\` with pinned \`actions/cache\``, `must pin an exact \`--version <MAJOR.MINOR.PATCH>\``, `must include exact pinned \`cargo-audit\` version`, `must run \`cargo audit --deny warnings\``, `must appear strictly after \`cargo install cargo-audit\``, `must not define job-level \`permissions:\``, and `rustsec/audit-check`.
  2. `tests/ci_parity.rs` (`assert_panics_with`):
     - Replace `.expect_err("expected panic from assert_release_workflow_invariants")` with a helper-agnostic failure message that includes `expected_substring` and does not hardcode `assert_release_workflow_invariants`.

Must still work:
  - `ci_parity_workflows_pin_shas_and_define_required_jobs` and `ci_parity_security_audit_uses_cargo_audit_without_audit_check_action` pass on `.github/workflows/ci.yml` (both LF and CRLF) and `.github/workflows/release.yml`.
  - All existing negative tests in `tests/ci_parity.rs` (`ci_parity_release_workflow_check_rejects_missing_or_reordered_publish_job`, `ci_parity_security_audit_rejects_commented_or_reordered_or_misplaced_commands`, `ci_parity_security_audit_rejects_unpinned_version_or_job_permissions`, `ci_parity_security_audit_rejects_sibling_job_permissions`) continue to pass.

Drops: none

Tests:
  - `ci_parity_security_audit_rejects_broken_cache_id_guard_or_split_cache_steps`: runs `assert_security_audit_workflow_invariants` via `assert_panics_with` on synthetic `ci.yml` variants -> panics for (a) `actions/cache` step missing `id: cache-cargo-audit`, (b) install `if:` referencing mismatched `steps.wrong-id.outputs.cache-hit != 'true'`, (c) install `if:` with compound `false && steps.cache-cargo-audit.outputs.cache-hit != 'true'`, and (d) two separate `actions/cache` steps splitting `path: ~/.cargo/bin/cargo-audit` (with unversioned `key:`) and `key: ...-0.23.0` (with unrelated `path:`) across different steps.
  - `ci_parity_security_audit_rejects_non_run_or_guarded_audit_step`: runs `assert_security_audit_workflow_invariants` via `assert_panics_with` on synthetic `ci.yml` variants -> panics for (a) `cargo audit --deny warnings` placed only in `- name: Run cargo audit --deny warnings` with `run: true`, (b) `run: echo cargo audit --deny warnings`, (c) `cargo audit --deny warnings` placed inside the same `if: steps.cache-cargo-audit.outputs.cache-hit != 'true'` multi-line `run: |` install step, and (d) a separate `Security audit` step guarded by `if: steps.cache-cargo-audit.outputs.cache-hit != 'true'`; also verifies a valid multi-line `run: |` unguarded audit step passes.
  - `ci_parity_assert_panics_with_uses_generic_failure_message`: calls `std::panic::catch_unwind(|| assert_panics_with(|| {}, "sentinel-expected"))` -> panics with a string containing `"sentinel-expected"` and NOT containing `"assert_release_workflow_invariants"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn ci_parity_security_audit_rejects_broken_cache_id_guard_or_split_cache_steps\b' tests/ci_parity.rs && grep -qE 'fn ci_parity_security_audit_rejects_non_run_or_guarded_audit_step\b' tests/ci_parity.rs && grep -qE 'fn ci_parity_assert_panics_with_uses_generic_failure_message\b' tests/ci_parity.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

## Phase 29 Step Blocks

### STEP 29A: Accept YAML-Quoted Install `if:` Guards and Column-4 Step Sequences in `tests/ci_parity.rs` (`BUG-0079`, `BUG-0081`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 29A: Update `is_exact_cache_hit_guard` and the `security-and-scripts` YAML line loop in `tests/ci_parity.rs` so valid outer-YAML-quoted install `if:` guards (`BUG-0079`) and column-4 step sequence items under `steps:` (`BUG-0081`) are accepted and parsed without dropping steps or falsely accepting nested-quote string literals.

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/ci_parity.rs
READ_ONLY_REFS:
  - .github/workflows/ci.yml:59-87 (security-and-scripts job)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including .github/workflows/ci.yml, .github/workflows/release.yml, scripts/*, and src/*.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `assert_security_audit_workflow_invariants` accepts valid outer-YAML-quoted `if:` cache-hit guards on the `cargo install cargo-audit` step (`BUG-0079`) while still rejecting nested-quote GitHub Actions string-literal guards, and parses column-4 YAML sequence items (`    - ...`) under `    steps:` in `security-and-scripts:` without resetting `in_steps` or skipping step/cache assertions (`BUG-0081`).

Contract & Behavior:
  1. `tests/ci_parity.rs` (`is_exact_cache_hit_guard(if_expr: &str, cache_id: &str) -> bool` and `SecurityStepParser::apply_key`):
     - Strip inline YAML comment (`#...`) and outer whitespace, then unwrap at most one outer YAML scalar quote layer before checking `${{ ... }}` and comparing against `steps.<cache_id>.outputs.cache-hit != 'true'` or `steps.<cache_id>.outputs.cache-hit != "true"`:
       - If wrapped in outer double quotes `"..."`, strip that single outer pair and unescape YAML `\"` to `"`.
       - If wrapped in outer single quotes `'...'`, strip that single outer pair and unescape YAML `''` to `'`.
       - Do not strip a second layer of quotes (neither across `apply_key` + `is_exact_cache_hit_guard` nor after unwrapping `${{ ... }}`), so GitHub Actions string-literal expressions that are always truthy — such as `if: "'steps.cache-cargo-audit.outputs.cache-hit != \"true\"'"` or `if: "${{ 'steps.cache-cargo-audit.outputs.cache-hit != \"true\"' }}"` — return `false` and panic.
     - Valid YAML-quoted guards such as `if: "${{ steps.cache-cargo-audit.outputs.cache-hit != 'true' }}"`, `if: '${{ steps.cache-cargo-audit.outputs.cache-hit != "true" }}'`, `if: "steps.cache-cargo-audit.outputs.cache-hit != 'true'"`, `if: 'steps.cache-cargo-audit.outputs.cache-hit != "true"'`, `if: "steps.cache-cargo-audit.outputs.cache-hit != \"true\""`, and `if: 'steps.cache-cargo-audit.outputs.cache-hit != ''true'''` return `true` for matching `cache_id` and pass `assert_security_audit_workflow_invariants`.
  2. `tests/ci_parity.rs` (`assert_security_audit_workflow_invariants` job-key vs. sequence-item classification):
     - A column-4 line (`4` leading ASCII spaces followed by a non-whitespace byte) whose comment-stripped trimmed text is a YAML block sequence item (`trimmed == "-"` or `trimmed.starts_with("- ")`) is not a job-level mapping key (`is_job_key` is `false`).
     - Under `security-and-scripts:` -> `    steps:`, column-4 step items (`    - name: ...`, `    - uses: ...`, `    - run: ...`, with sibling step keys at column 6 and nested `with:` / `run: |` lines at column > 6) keep `in_steps == true`, populate `steps`, and still run the `Swatinem/rust-cache` prohibition check (`    - uses: Swatinem/rust-cache@...` at column 4 panics with `` `security-and-scripts` job must not use `Swatinem/rust-cache` ``).
     - If a bare sequence dash (`    -` or `      -` with no inline `key: value` on the `-` line) is encountered under `steps:`, infer `step_key_col` from the first subsequent step mapping key line (`indent > step_list_indent`) so its keys are parsed onto that `SecurityStep`.
     - Non-sequence column-4 mapping keys (`    runs-on:`, `    env:`, `    permissions:`, `    steps:`, etc.) remain `is_job_key == true`: job-level `permissions:` in any job (including immediately after column-4 steps or column-4 `runs-on:` sequence items) still panics with ``must not define job-level `permissions:` ``, and any non-`steps:` column-4 mapping key after `steps:` ends `in_steps` (`in_steps = false`).

Must still work:
  - `.github/workflows/ci.yml` (both LF and CRLF) continues to pass `ci_parity_security_audit_uses_cargo_audit_without_audit_check_action`.
  - Existing negative security-audit parity tests (`ci_parity_security_audit_rejects_commented_or_reordered_or_misplaced_commands`, `ci_parity_security_audit_rejects_unpinned_version_or_job_permissions`, `ci_parity_security_audit_rejects_sibling_job_permissions`, `ci_parity_security_audit_rejects_broken_cache_id_guard_or_split_cache_steps`, `ci_parity_security_audit_rejects_non_run_or_guarded_audit_step`) continue to panic with their expected substrings.

Drops: none

Tests:
  - `ci_parity_security_audit_accepts_yaml_quoted_if_guards_and_rejects_nested_string_literals`: runs `assert_security_audit_workflow_invariants` on synthetic `ci.yml` variants -> passes for `"${{ steps.cache-cargo-audit.outputs.cache-hit != 'true' }}"`, `'${{ steps.cache-cargo-audit.outputs.cache-hit != "true" }}'`, `"steps.cache-cargo-audit.outputs.cache-hit != 'true'"`, `'steps.cache-cargo-audit.outputs.cache-hit != "true"'`, `"steps.cache-cargo-audit.outputs.cache-hit != \"true\""`, and `'steps.cache-cargo-audit.outputs.cache-hit != ''true'''`, and panics via `assert_panics_with` (`"must match \`steps.cache-cargo-audit.outputs.cache-hit != 'true'\`"`) for nested string-literal guards `"'steps.cache-cargo-audit.outputs.cache-hit != \"true\"'"` and `"${{ 'steps.cache-cargo-audit.outputs.cache-hit != \"true\"' }}"`.
  - `ci_parity_security_audit_parses_column_four_step_sequences`: runs `assert_security_audit_workflow_invariants` on column-4-aligned `steps:` (`    - name: ...` with 6-space step keys and 8-space `with:` / `run: |` lines) -> passes on a valid column-4 workflow, and panics via `assert_panics_with` when column-4 steps (a) use `    - uses: Swatinem/rust-cache@98c8021b550208e191a6a3145459bfc9fb29c4c0` (`"Swatinem/rust-cache"`), (b) omit `cargo audit --deny warnings` (`"must run \`cargo audit --deny warnings\`"`), (c) reorder audit before install (`"must appear strictly after \`cargo install cargo-audit\`"`), or (d) are followed by column-4 `    permissions: write-all` (`"must not define job-level \`permissions:\`"`).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn ci_parity_security_audit_accepts_yaml_quoted_if_guards_and_rejects_nested_string_literals\b' tests/ci_parity.rs && grep -qE 'fn ci_parity_security_audit_parses_column_four_step_sequences\b' tests/ci_parity.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 29B: Reject Security-Audit Failure Suppression and `continue-on-error` in `tests/ci_parity.rs` (`BUG-0080`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 29B: Harden `assert_security_audit_workflow_invariants` in `tests/ci_parity.rs` so shell failure suppression/chaining, multi-line error masking, custom `shell:`, and job- or step-level `continue-on-error` on security-audit steps are rejected (`BUG-0080`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/ci_parity.rs
READ_ONLY_REFS:
  - .github/workflows/ci.yml:59-87 (security-and-scripts job)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including .github/workflows/ci.yml, .github/workflows/release.yml, scripts/*, and src/*.

[PRE_GATE]
grep -qE 'fn ci_parity_security_audit_accepts_yaml_quoted_if_guards_and_rejects_nested_string_literals\b' tests/ci_parity.rs && grep -qE 'fn ci_parity_security_audit_parses_column_four_step_sequences\b' tests/ci_parity.rs

[MUTATION_SPEC]
Goal: `assert_security_audit_workflow_invariants` rejects any workflow that suppresses or masks `cargo audit` or `cargo install cargo-audit` failures via shell operators (`|| true`, `; true`, `| ...`, `&`, etc.), extra/ignoring audit flags, multi-line `run:` commands (`set +e`, trailing `true`/`exit 0`), `shell:` overrides, or job-/step-level `continue-on-error:` (`BUG-0080`).

Contract & Behavior:
  1. `tests/ci_parity.rs` (`SecurityStep`, `SecurityStepParser::apply_key`, and job-level check in `assert_security_audit_workflow_invariants`):
     - Record step-level `continue-on-error:` (`continue_on_error: Option<String>`) and `shell:` (`shell: Option<String>`) on `SecurityStep` whenever `key_text` starts with `"continue-on-error:"` or `"shell:"` (including empty values or block-scalar headers).
     - Reject job-level `continue-on-error:` inside `security-and-scripts:` (`in_security_job && is_job_key && trimmed.starts_with("continue-on-error:")`), panicking with a diagnostic containing `"continue-on-error"`.
  2. `tests/ci_parity.rs` (`run_lines` command validation in `assert_security_audit_workflow_invariants`):
     - Identify `cargo install cargo-audit` and `cargo audit` lines using the leading command segment before any shell operator (`|`, `&`, `;`), e.g. `cmd.split(['|', '&', ';']).next()`, so unspaced operators such as `cargo audit --deny warnings||true` or `cargo audit --deny warnings;true` are caught as `cargo audit` / `cargo install cargo-audit` invocations rather than ignored.
     - Reject any shell control, chaining, piping, backgrounding, redirection, subshell, expansion, or line-continuation character (`|`, `&`, `;`, `<`, `>`, `(`, `)`, `` ` ``, `$`, `\`) anywhere in the `cargo install cargo-audit` or `cargo audit` command line, panicking with a line-numbered diagnostic referencing `{workflow_path}` and `{raw_line}`.
     - For `cargo audit`, require exact unquoted tokens `["cargo", "audit", "--deny", "warnings"]` (so extra flags such as `--ignore RUSTSEC-0000-0000` or missing `--deny warnings` panic rather than passing).
  3. `tests/ci_parity.rs` (post-loop step-level invariants in `assert_security_audit_workflow_invariants`, evaluated after `install_step_idx > cache_step_idx`, `audit_step_idx > install_step_idx`, and `steps[audit_step_idx].if_expr.is_none()` so existing panic-message expectations for combined/reordered/guarded steps remain unchanged):
     - Panic if `steps[install_step_idx]` or `steps[audit_step_idx]` sets `continue-on-error:` (any value, including `true`, `"true"`, or `${{ ... }}`), containing `"continue-on-error"` in the panic message.
     - Panic if `steps[install_step_idx]` or `steps[audit_step_idx]` sets `shell:`, containing `"shell:"` in the panic message.
     - Require `steps[install_step_idx].run_lines.len() == 1` and `steps[audit_step_idx].run_lines.len() == 1` (comment-only lines inside `run: |` are skipped before `run_lines.push`, so comment + single command still has `len() == 1`, whereas `set +e` / trailing `true` / `exit 0` / folded `run: >` trailing `|| true` has `len() > 1` and panics).

Must still work:
  - `.github/workflows/ci.yml` (including `Validate shell scripts` using `&&` in its own separate step) continues to pass `ci_parity_security_audit_uses_cargo_audit_without_audit_check_action`.
  - `ci_parity_security_audit_rejects_non_run_or_guarded_audit_step` continues to pass: the combined guarded `run: |` install+audit case still panics with `"must appear strictly after \`cargo install cargo-audit\`"`, and the valid multi-line `run: |` step with `# Run security audit` + `cargo audit --deny warnings` still passes.
  - All `STEP 29A` and Phase 26–28 security-audit parity tests continue to pass.

Drops: none

Tests:
  - `ci_parity_security_audit_rejects_shell_failure_suppression_or_extra_audit_flags`: runs `assert_security_audit_workflow_invariants` via `assert_panics_with` on synthetic `ci.yml` variants -> panics for (a) `run: cargo audit --deny warnings || true`, (b) unspaced `run: cargo audit --deny warnings||true`, (c) `run: cargo audit --deny warnings; true`, (d) `run: cargo audit --deny warnings | cat`, (e) `run: cargo audit --deny warnings &`, (f) `run: cargo audit --deny warnings --ignore RUSTSEC-0000-0000`, (g) `run: cargo install cargo-audit --version 0.23.0 --locked || true`, and (h) multi-line `run: |` containing `set +e` / `cargo audit --deny warnings` / `exit 0`.
  - `ci_parity_security_audit_rejects_continue_on_error_or_custom_shell`: runs `assert_security_audit_workflow_invariants` via `assert_panics_with` on synthetic `ci.yml` variants -> panics for (a) `continue-on-error: true` on the `Security audit` step (`"continue-on-error"`), (b) `continue-on-error: ${{ true }}` on the `Security audit` step (`"continue-on-error"`), (c) `continue-on-error: true` on the `Install cargo-audit` step (`"continue-on-error"`), (d) job-level `    continue-on-error: true` under `security-and-scripts:` (`"continue-on-error"`), and (e) `shell: sh {0}` on the `Security audit` step (`"shell:"`).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn ci_parity_security_audit_rejects_shell_failure_suppression_or_extra_audit_flags\b' tests/ci_parity.rs && grep -qE 'fn ci_parity_security_audit_rejects_continue_on_error_or_custom_shell\b' tests/ci_parity.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

## Phase 30 Step Blocks

### STEP 30A: Pin Verified `actions/cache` and `actions/download-artifact` SHAs in CI/Release Workflows and Parity Tests

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 30A: Replace unresolvable `actions/cache` and `actions/download-artifact` commit SHAs in `.github/workflows/ci.yml` and `.github/workflows/release.yml` with GitHub-verified `v4.3.0` commit SHAs, and update `tests/ci_parity.rs` fixtures and SHA parity assertions.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/ci.yml
  - .github/workflows/release.yml
  - tests/ci_parity.rs
READ_ONLY_REFS:
  - .github/workflows/ci.yml:59-87 (security-and-scripts job)
  - .github/workflows/release.yml:97-115 (publish job)
  - tests/ci_parity.rs:215-245 (ci_parity_workflows_pin_shas_and_define_required_jobs)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including Cargo.toml, Cargo.lock, src/*, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not change any other verified action SHA (`actions/checkout`, `dtolnay/rust-toolchain`, `Swatinem/rust-cache`, `actions/upload-artifact`, `softprops/action-gh-release`) or workflow job permissions/triggers/steps.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Live GitHub Actions `CI` (`Security Audit & Script Checks`) and `Release` (`Publish Release`) resolve all pinned action SHAs cleanly without `Unable to resolve action` errors, and `tests/ci_parity.rs` locks in the verified `actions/cache` and `actions/download-artifact` SHAs.

Contract & Behavior:
  1. `.github/workflows/ci.yml`:
     - In `jobs.security-and-scripts.steps` (`Cache cargo-audit` step), replace the unresolvable `actions/cache` SHA with the GitHub-verified `v4.3.0` commit SHA:
       `uses: actions/cache@0057852bfaa89a56745cba8c7296529d2fc39830 # v4.3.0`
     - Keep `id: cache-cargo-audit`, `with.path: ~/.cargo/bin/cargo-audit`, `with.key: ${{ runner.os }}-${{ runner.arch }}-cargo-audit-0.23.0`, `Install cargo-audit`, `Security audit`, `Validate shell scripts`, top-level `permissions: contents: read`, and all other jobs unchanged.
  2. `.github/workflows/release.yml`:
     - In `jobs.publish.steps` (`Download build artifacts` step), replace the unresolvable `actions/download-artifact` SHA with the GitHub-verified `v4.3.0` commit SHA:
       `uses: actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093 # v4.3.0`
     - Keep `with.pattern: release-*`, `with.merge-multiple: true`, `with.path: dist`, `needs: build`, `if: startsWith(github.ref, 'refs/tags/v')`, `permissions: contents: write`, and all other jobs/steps unchanged.
  3. `tests/ci_parity.rs`:
     - Update all synthetic `actions/cache@` fixture lines in `tests/ci_parity.rs` that still embed the invalid SHA `d4323d4df104b026c6a166049fb557cb5d0bedfc` to use the verified `v4.3.0` SHA `0057852bfaa89a56745cba8c7296529d2fc39830`.
     - Add a test `ci_parity_workflows_pin_verified_cache_and_download_artifact_shas` that parses non-comment `uses:` lines in `.github/workflows/ci.yml` and `.github/workflows/release.yml` (stripping inline `#` comments and outer quotes, handling both LF and CRLF) and asserts:
       - `.github/workflows/ci.yml` contains at least one `actions/cache@` reference and every `actions/cache@` reference equals `actions/cache@0057852bfaa89a56745cba8c7296529d2fc39830`.
       - `.github/workflows/release.yml` contains at least one `actions/download-artifact@` reference and every `actions/download-artifact@` reference equals `actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093`.

Must still work:
  - All existing `tests/ci_parity.rs` tests (including `ci_parity_workflows_pin_shas_and_define_required_jobs`, `ci_parity_release_workflow_check_handles_crlf_line_endings`, and all Phase 27–29 security-audit parity tests) continue to pass unchanged.
  - All other pinned action SHAs in `.github/workflows/ci.yml` and `.github/workflows/release.yml` remain untouched.

Drops: none

Tests:
  - `ci_parity_workflows_pin_verified_cache_and_download_artifact_shas`: reads `.github/workflows/ci.yml` and `.github/workflows/release.yml` from `repo_root()` -> asserts every non-comment `uses: actions/cache@...` ref in `ci.yml` is `actions/cache@0057852bfaa89a56745cba8c7296529d2fc39830` (at least 1 found) and every non-comment `uses: actions/download-artifact@...` ref in `release.yml` is `actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093` (at least 1 found).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'uses: actions/cache@0057852bfaa89a56745cba8c7296529d2fc39830 # v4\.3\.0' .github/workflows/ci.yml && grep -qE 'uses: actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093 # v4\.3\.0' .github/workflows/release.yml && grep -qE 'fn ci_parity_workflows_pin_verified_cache_and_download_artifact_shas\b' tests/ci_parity.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


## Phase 31 Step Blocks

### STEP 31A: Fix TUI Canvas Orthogonal Connection Routing & Card Avoidance (`BUG-0086`)

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 31A: Update `src/tui/canvas.rs` so orthogonal connection routing and intersection merging avoid all visible component cards across `Expanded`, `Normal`, and `Compact` zoom scales (`BUG-0086`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/canvas.rs
READ_ONLY_REFS:
  - src/tui/canvas.rs:258-316 (corridor_mask, mask_to_corridor_glyph, merge_corridor_glyph)
  - src/tui/canvas.rs:317-536 (route_orthogonal_edge)
  - src/tui/canvas.rs:759-960 (render_canvas_with_cache)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/tui/ui.rs, src/tui/app/*, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.

[PRE_GATE]
true

[MUTATION_SPEC]
Advances: BUG-0086
Goal: Orthogonal connection lines, arrowheads, and line intersections route through inter-card corridors and never cut through intermediate component card borders or interiors across `Expanded`, `Normal`, and `Compact` zoom scales.

Contract & Behavior:
  1. `src/tui/canvas.rs` (`route_orthogonal_edge_avoiding` or obstacle-aware routing used by `render_canvas_with_cache`):
     - Keep `pub fn route_orthogonal_edge(from_rect: Rect, to_rect: Rect, label: Option<&str>, bounds: Rect) -> RoutedEdge` intact with its existing signature for direct callers/tests.
     - Add an obstacle-aware routing path used by `render_canvas_with_cache` that receives all `visible_cards` (`&[(usize, Rect)]`) as obstacles.
     - Every routed segment cell `(x, y, ch)` must lie strictly within `bounds` (`inner`) and must NOT lie inside `from_rect`, `to_rect`, or any other visible card `Rect` (neither border nor interior).
     - When a direct 1-bend/2-bend orthogonal path between `from_rect` and `to_rect` would cross another visible card, route around obstacle cards through open corridor rows/columns (e.g., orthogonal BFS/A* or corridor detour within `bounds`) while preserving clean box-drawing corner/junction glyphs (`─`, `│`, `┌`, `┐`, `└`, `┘`, `├`, `┤`, `┬`, `┴`, `┼`) and terminal arrowheads (`▶`, `◀`, `▼`, `▲`).
     - In `render_canvas_with_cache`, never overwrite any card cell or card border cell with corridor segments or edge labels, and ensure `merge_corridor_glyph` preserves existing arrowheads when crossed by another segment.
     - Works cleanly at all three `ZoomLevel`s (`Expanded`, `Normal`, `Compact`).

Must still work:
  - All existing `src/tui/canvas.rs` unit tests for `route_orthogonal_edge`, `merge_corridor_glyph`, and `render_canvas` continue to pass unchanged.
  - Overlapping or touching cards still return empty segments without panicking or integer underflow/overflow.

Drops: none

Tests:
  - `canvas_routing_avoids_intermediate_cards_across_all_zoom_levels`: renders/routes an edge between two non-adjacent cards with an intermediate obstacle card directly between them under `Expanded`, `Normal`, and `Compact` zoom -> asserts no routed segment cell or rendered edge glyph/label overlaps any card `Rect` (border or interior) and the target card receives its terminal arrowhead.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn canvas_routing_avoids_intermediate_cards_across_all_zoom_levels\b' src/tui/canvas.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 31B: Fix Keyboard Help Modal Layout, Padding & Canvas Bleed-Through (`BUG-0087`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 31B: Fix Keyboard Help modal column alignment, right-border padding, footer hint alignment, and opaque canvas bleed-through prevention in `src/tui/ui.rs` (`BUG-0087`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/ui.rs
READ_ONLY_REFS:
  - src/tui/ui.rs:844-950 (ModalState::Help rendering)
  - src/tui/ui.rs:1044-1098 (footer_hint, popup_area, Clear, render_widget)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/tui/canvas.rs, src/tui/modal.rs, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.

[PRE_GATE]
true

[MUTATION_SPEC]
Advances: BUG-0087
Goal: Opening `?` (`Keyboard Help`) displays cleanly aligned left/right columns with at least 1 cell of right-side inner padding before the right border, a cleanly aligned `[Esc/?/Enter/q] Close` footer, and zero underlying canvas card/connection bleed-through.

Contract & Behavior:
  1. `src/tui/ui.rs` (`render_modal` for `ModalState::Help` and modal overlay clearing):
     - Pad/format `ModalState::Help` two-column rows so the widest right-column description (e.g. `r / S  Pull status from active adapters`) has at least 1 trailing space before the right modal border at `>= 80` columns, and remains non-wrapping at `< 80` columns (`68x24`, `79x24`).
     - Align the `Help` footer hint (`[Esc/?/Enter/q] Close`) cleanly within the modal (matching modal left margin or centered cleanly without awkward raggedness).
     - Before rendering `content`, explicitly fill/clear every cell in `popup_area` with `Clear` AND an opaque `Block::default().style(base)` (spaces with `base` fg/bg) so no underlying Snap Grid card borders, text, connection lines, or arrowheads can bleed through any cell of the modal interior or border.

Must still work:
  - All existing `src/tui/ui.rs` tests (`render_help_and_theme_switcher_modals_display_entries_and_footer_hints`, `render_help_modal_fits_80x24_without_wrapping_or_footer_clipping`, `render_help_modal_shows_close_hint_at_68_and_79_cols`, `render_help_modal_clarifies_connect_dependency_direction`) continue to pass.

Drops: none

Tests:
  - `render_help_modal_blocks_canvas_bleed_through_and_keeps_right_padding`: renders a canvas containing cards and vertical/horizontal connections/arrowheads underneath `ModalState::Help` at `80x24` -> asserts every cell inside `popup_area` has the modal's `base` background/foreground without any box-drawing/arrowhead/card characters from the underlying canvas leaking through, and every help row leaves at least 1 blank space before the right border.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn render_help_modal_blocks_canvas_bleed_through_and_keeps_right_padding\b' src/tui/ui.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 31C: Add Full TUI View & Terminal Buffer Refresh (`FEAT-0011`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 31C: Add `pending_terminal_clear` state, `Ctrl+L` / `F5` keybindings, and full `terminal.clear()` + redraw handling across `src/tui/app/state.rs`, `src/tui/app/actions.rs`, and `src/tui/terminal.rs` (`FEAT-0011`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app/state.rs
  - src/tui/app/actions.rs
  - src/tui/terminal.rs
READ_ONLY_REFS:
  - src/tui/app/actions.rs:825-1060 (handle_key)
  - src/tui/terminal.rs:479-525 (run_event_loop)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/tui/ui.rs, src/tui/canvas.rs, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.

[PRE_GATE]
true

[MUTATION_SPEC]
Advances: FEAT-0011
Goal: Pressing `Ctrl+L` or `F5` in `Navigate` mode clears the terminal buffer and forces a full TUI redraw so users can recover on demand from visual artifacts or resize residue.

Contract & Behavior:
  1. `src/tui/app/state.rs` (`App`):
     - Add `pub pending_terminal_clear: bool` (initialized to `false` in `App::new`).
  2. `src/tui/app/actions.rs` (`handle_key`):
     - On `Ctrl+L` (`KeyCode::Char('l')` with `KeyModifiers::CONTROL`) or `KeyCode::F(5)` when `self.mode != InputMode::Modal`, set `self.pending_terminal_clear = true`, set `self.status_message = "View refreshed".to_string()`, and return `true` (dirty).
  3. `src/tui/terminal.rs` (`run_event_loop` / helper):
     - Extract or run a testable helper `process_pending_terminal_clear(terminal: &mut Terminal<B>, app: &mut App) -> RbResult<bool>` (generic over `ratatui::backend::Backend`) that, when `app.pending_terminal_clear` is `true`, resets `app.pending_terminal_clear = false`, calls `terminal.clear()`, and returns `Ok(true)` so `run_event_loop` performs a full `terminal.draw(...)`.

Must still work:
  - Normal `l` (without `Ctrl`) in `Navigate` mode still moves right (`handle_direction_key(Direction::Right)`).
  - `Ctrl+C` still force-quits, and modal text input still receives keys when `self.mode == InputMode::Modal`.

Drops: none

Tests:
  - `refresh_view_keybind_sets_pending_clear_and_clears_terminal`: sends `Ctrl+L` and `F5` to `App::handle_key` -> asserts `app.pending_terminal_clear == true` and `app.status_message == "View refreshed"`; runs `process_pending_terminal_clear` against a `TestBackend` terminal -> resets `app.pending_terminal_clear` to `false` and clears the terminal buffer cleanly.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pending_terminal_clear' src/tui/app/state.rs && grep -qE 'fn refresh_view_keybind_sets_pending_clear_and_clears_terminal\b' src/tui/terminal.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 31D: Replace `vi` Default Editor Fallback with `nano` (`FEAT-0012`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 31D: Update `parse_editor_command` in `src/tui/terminal.rs` to fall back to `nano` instead of `vi` when `$EDITOR` is unset, blank, or has unclosed quotes (`FEAT-0012`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/terminal.rs
READ_ONLY_REFS:
  - src/tui/terminal.rs:99-222 (parse_editor_command, suspend_for_editor)
  - src/tui/terminal.rs:603-675 (parse_editor_command unit tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/tui/app/*, src/tui/ui.rs, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.

[PRE_GATE]
true

[MUTATION_SPEC]
Advances: FEAT-0012
Goal: The `view MD` (`v`) action launches `nano` instead of `vi` whenever `$EDITOR` is unset, empty, whitespace-only, or contains unclosed quotes.

Contract & Behavior:
  1. `src/tui/terminal.rs` (`parse_editor_command`):
     - Change all fallback returns (`None`, empty/whitespace, unclosed quote) from `("vi".to_string(), Vec::new())` to `("nano".to_string(), Vec::new())`.
     - Continue honoring explicit `$EDITOR` values (including quoted paths with spaces and extra flags).
  2. `src/tui/terminal.rs` (unit tests):
     - Update `parse_editor_command` unit tests to assert `"nano"` instead of `"vi"` for `None`, `""`, whitespace, and unclosed-quote inputs.

Must still work:
  - Explicit `$EDITOR` commands (`"code --wait"`, `"  nvim   -u  NONE  "`, quoted paths with spaces) parse identically.
  - `suspend_for_editor` terminal restore/re-enter alternate screen sequence remains intact.

Drops: "vi" is no longer used as the default fallback editor when $EDITOR is unset or invalid.

Tests:
  - `parse_editor_command_splits_args_and_falls_back_to_nano`: verifies `"code --wait"` and `"  nvim   -u  NONE  "` still parse as before, while `None`, `Some("")`, and `Some("   \t\n ")` return `("nano", [])`.
  - `parse_editor_command_handles_unclosed_quotes_and_defaults`: verifies unclosed quote strings fall back to `("nano", [])`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn parse_editor_command_splits_args_and_falls_back_to_nano\b' src/tui/terminal.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 31E: Add `Settings` Menu Option & Modal Housing Theme Selection (`FEAT-0013`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 31E: Add `ModalState::Settings` (`s` keybind) housing `Theme` selection and extensible settings rows across `src/tui/modal.rs`, `src/tui/app/actions.rs`, and `src/tui/ui.rs` (`FEAT-0013`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/modal.rs
  - src/tui/app/actions.rs
  - src/tui/ui.rs
READ_ONLY_REFS:
  - src/tui/modal.rs:148-200 (ThemeSwitcherForm, ModalState)
  - src/tui/app/actions.rs:580-630 (ThemeSwitcher action handling)
  - src/tui/ui.rs:951-975 (ThemeSwitcher rendering)
  - src/tui/app/mod.rs:930-960 (existing 't' ThemeSwitcher test)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/tui/canvas.rs, src/tui/app/state.rs, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.

[PRE_GATE]
true

[MUTATION_SPEC]
Advances: FEAT-0013
Goal: Users can press `s` in `Navigate` mode to open a `Settings` modal that lists configurable preferences starting with `Theme` (showing the active theme and opening `ThemeSwitcher` on `Enter`), while removing `t theme` from the bottom keybind bar.

Contract & Behavior:
  1. `src/tui/modal.rs`:
     - Add `SettingsForm` (holding `pub selected_index: usize`, `pub error: Option<String>`, and extensible settings items starting with `SettingsItem::Theme`) and `ModalState::Settings(SettingsForm)` with `ModalState::settings()` constructor and `ModalAction::OpenThemeSwitcher` (or `ActivateSetting(SettingsItem)`).
     - Handle `Up`/`Down`/`k`/`j` selection, `Enter` to activate the selected setting, and `Esc`/`q` to cancel in `ModalState::Settings`; `modal.title()` returns `"Settings"`.
  2. `src/tui/app/actions.rs`:
     - Bind `KeyCode::Char('s')` in `InputMode::Navigate` to open `ModalState::settings()` (`self.mode = InputMode::Modal`).
     - Handle `ModalAction::OpenThemeSwitcher` by transitioning `self.modal` to `Some(ModalState::theme_switcher(themes, &self.project.config.theme))`.
     - Retain `KeyCode::Char('t')` in `InputMode::Navigate` as a direct secondary shortcut to `ThemeSwitcher` so existing callers/tests remain compatible.
  3. `src/tui/ui.rs`:
     - Render `ModalState::Settings(form)` showing `"  > Theme: <current_theme>"` (or highlighted selected row) with footer hint `"  [↑/↓] Select  [Enter] Open  [Esc] Cancel"`.
     - Remove `("t", true), ("heme", false)` from `render_footer` (and update `render_help_and_theme_switcher_modals_display_entries_and_footer_hints` if it asserted `"theme"` in the base footer).

Must still work:
  - `ModalState::ThemeSwitcher` selection, error handling on broken RON, and `.rocket/project.toml` persistence continue to work identically.
  - Existing `'t'` keybind test in `src/tui/app/mod.rs` continues to pass.

Drops: "theme" is removed from the bottom keybind bar (moved into Settings).

Tests:
  - `settings_modal_opens_with_s_and_transitions_to_theme_switcher`: presses `s` in `Navigate` mode -> opens `ModalState::Settings`, presses `Enter` -> transitions to `ModalState::ThemeSwitcher`.
  - `render_settings_modal_displays_theme_entry_and_footer_hint`: renders `ModalState::settings()` at `80x24` -> asserts `"Settings"`, `"Theme"`, current theme name, and `"[↑/↓] Select  [Enter] Open  [Esc] Cancel"` appear and `"theme"` is absent from the base footer.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn settings_modal_opens_with_s_and_transitions_to_theme_switcher\b' src/tui/modal.rs && grep -qE 'fn render_settings_modal_displays_theme_entry_and_footer_hint\b' src/tui/ui.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 31F: Reorganize TUI Keybind Bars Across Header, `Snap Grid` Border & Clustered Footer (`FEAT-0014`)

* **Recommended Command:** `/boost`
* **Restaged:** 1

```text
[STEP_ID]
STEP 31F: Reorganize TUI keybind hints across a new right-aligned top utility bar (`settings`, `? help`), right-aligned `ROCKET BENCH` header (`r/S sync`, `push`), `Snap Grid` border (`+/- zoom`, `filter`), and clustered bottom bar (`Tab focus` left, card/edge actions clustered center, `quit` right-aligned) in `src/tui/ui.rs` and `src/tui/canvas.rs`, updating `tests/regression.rs` for the relocated `? help` hint (`FEAT-0014`, `TASK-0168`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/ui.rs
  - src/tui/canvas.rs
  - tests/regression.rs
READ_ONLY_REFS:
  - src/tui/ui.rs:50-181 (render, render_header)
  - src/tui/ui.rs:553-612 (render_footer)
  - src/tui/ui.rs:1330-1385 (footer layout tests)
  - src/tui/canvas.rs:759-785 (Snap Grid Block title)
  - tests/regression.rs:845-903 (regression_tui_narrow_terminal_renders_cleanly_with_help_and_footer)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/tui/app/*, src/tui/modal.rs, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.

[PRE_GATE]
grep -qE 'fn render_help_modal_blocks_canvas_bleed_through_and_keeps_right_padding\b' src/tui/ui.rs && grep -qE 'fn render_settings_modal_displays_theme_entry_and_footer_hint\b' src/tui/ui.rs

[MUTATION_SPEC]
Advances: FEAT-0014, TASK-0168
Goal: The TUI displays a clean, domain-clustered keybind layout across four regions: top-right utility bar (`settings`, `? help`), `ROCKET BENCH` top bar (`r/S sync`, `push` right-aligned), `Snap Grid` panel border (`+/- zoom`, `filter`), and bottom bar (`Tab focus` left, component card + connection actions clustered in the middle, `quit` right-aligned).

Contract & Behavior:
  1. `src/tui/ui.rs` (`render`, `render_header`, `render_footer`):
     - Split the top area to include a 1-row right-aligned utility line above the `ROCKET BENCH :: ...` header bar displaying `settings` (`s` mnemonic) and `? help` (`?` mnemonic).
     - In `render_header`, right-align `r/S sync` and `push` on the right side of the `ROCKET BENCH :: <name> | MODE: ... | GAPS: ... | <status>` bar (without truncating `ROCKET BENCH :: <name>` or `GAPS: <n>` at `>= 80` columns).
     - In `render_footer`, keep `Tab focus` on the left, cluster component card actions (`new`, `edit`, `view MD`, `move`) followed by connection/hierarchy actions (`conn`, `add sub`, `Edit edge`) in the middle (`new   edit   view MD   move  conn   add sub   Edit edge`, fitting gracefully at 80+ cols), and right-align `quit` (`[q] quit` or bold underlined `quit`) at the far right edge of the bottom bar.
     - Update `ModalState::Help` (`STEP 31B`) if needed so `s` (`Settings`) and `Ctrl+L / F5` (`Refresh view`) are documented in the Help modal.
  2. `src/tui/canvas.rs` (`render_canvas_with_cache`):
     - Include `+/- zoom` and `filter` hints on the `Snap Grid` panel border line (e.g., top-right title or bottom border title on the `Snap Grid` `Block`), keeping `Snap Grid (CxR) [Zoom]` clearly visible.
  3. `src/tui/ui.rs` (tests):
     - Update `render_footer_uses_real_case_underlined_mnemonics_and_fits_80_cols` (and add layout tests) to verify the relocated hints in their new regions at both `80x24` and `120x30` without `[` / `]` clutter on mnemonic items where applicable and with `quit` right-aligned on the bottom row.
  4. `tests/regression.rs`:
     - Update `regression_tui_narrow_terminal_renders_cleanly_with_help_and_footer` so the `80x24` check asserts `? help` in the top utility row (`Rect::new(0, 0, 80, 1)`) while keeping the `quit` assertion in the bottom footer row (`Rect::new(0, 23, 80, 1)`) and preserving all Help modal and `40x16` assertions.

Must still work:
  - 3-column layout (`Component List`, `Snap Grid`, `Detail Panel`) proportions and minimum widths remain usable at `80x24`.
  - All existing `src/tui/ui.rs` and `src/tui/canvas.rs` tests continue to pass.

Drops: "settings", "? help", "r/S sync", "push", "+/- zoom", and "filter" are removed from the bottom keybind bar (relocated to the top header field, top bar, and Snap Grid border).

Tests:
  - `render_reorganized_keybind_bars_across_header_canvas_and_footer`: renders `App` at `80x24` and `120x30` -> asserts `settings` and `? help` appear right-aligned in the top utility row, `r/S sync` and `push` appear right-aligned in the `ROCKET BENCH` header row, `+/- zoom` and `filter` appear on the `Snap Grid` border, and the bottom bar has `Tab focus` on the left, clustered card/edge actions in the middle, and `quit` at the far right.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn render_reorganized_keybind_bars_across_header_canvas_and_footer\b' src/tui/ui.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 32 Step Blocks

### STEP 32A: Fix Help Modal Right-Column Alignment, Refresh Key Prefix & Narrow-Width Padding (`BUG-0088`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 32A: Fix Keyboard Help modal right-column alignment (row 13 `"q      Quit"` shift), uniform 7-column right-key description alignment, and `< 80` col right-border padding in `src/tui/ui.rs` (`BUG-0088`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/ui.rs
READ_ONLY_REFS:
  - src/tui/ui.rs:972-1082 (render_modal, ModalState::Help)
  - src/tui/ui.rs:1220-1250 (render_modal popup sizing and wrapping)
  - src/tui/ui.rs:1671-1703, 1927-1955, 2021-2049, 2354-2546 (Help modal unit tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/tui/canvas.rs, src/tui/modal.rs, src/tui/app/*, src/tui/terminal.rs, tests/*, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.

[PRE_GATE]
grep -qE 'fn render_help_modal_blocks_canvas_bleed_through_and_keeps_right_padding\b' src/tui/ui.rs

[MUTATION_SPEC]
Advances: BUG-0088
Goal: Opening Keyboard Help (`?`) at narrow (`60x24`, `68x24`, `79x24`) and wide (`80x24`, `120x30`) terminal sizes renders every right-column row aligned at the exact same x-coordinate with uniform 7-column right-key description alignment, preserved `"Connect (A depends on B)"` wording, zero line wrapping, and at least 1 blank space before the right border on every interior row.

Contract & Behavior:
  1. `src/tui/ui.rs` (`render_modal`, `ModalState::Help`):
     - Keep the two width layouts (`area.width < 80` with `left_col_width = 28`, and `area.width >= 80` with `left_col_width = 34`) and keep `15` content rows so the `80x24` Help modal retains `centered_rect(78, 19, area)` (`15` rows + `1` blank + `1` centered close hint + `2` borders).
     - Ensure every `left_rows` entry fits within `<= left_col_width` display columns in both layouts while preserving the exact substring `"Connect (A depends on B)"` on the `c` row (use a uniform compact key prefix for the single-character keys under `" Editing & Canvas"`: 4-column prefix `" c  "` at `< 80` so `" c  Connect (A depends on B)"` is 28 cols, and a `<= 10`-column prefix such as `" c     "` at `>= 80` so `" c     Connect (A depends on B)"` is `<= 34` cols). When pairing a left cell with a right cell, enforce `left_col_width` via display-width truncation/padding so no left cell can ever push a right-column cell rightward.
     - Align every non-heading entry in `right_rows` (both `< 80` and `>= 80`) to the exact same 7-column key prefix (description begins at offset `7` from the start of the right column), updating the refresh entry to `"^L/F5  Refresh view"` so `"Refresh view"` aligns vertically with `"Settings"`, `"Switch RON theme"`, `"Quit"`, and `"Force quit"`.
     - In the `area.width < 80` layout, keep every `right_rows` entry `<= 23` display columns (updating `"r / S  Pull adapter status"` to `"r / S  Pull sync status"`, 23 cols) so `28 + 2 + 23 = 53 <= 54` (`popup_inner_width - 1` at `60x24`), ensuring at least 1 blank space before the right border `"│"` and zero wrapping down to `58` cols.
     - In the `area.width >= 80` layout, keep `"r / S  Pull status from active adapters"` (39 cols), `"Switch RON theme"`, and `"Confirm connect target"` verbatim so total row width stays `<= 75` (`34 + 2 + 39 = 75`) with at least 1 blank space before `"│"` at `80x24`.
  2. `src/tui/ui.rs` (unit tests):
     - Add `render_help_modal_aligns_right_column_across_narrow_and_wide_widths` covering `60x24`, `68x24`, `79x24`, `80x24`, and `120x30`, and extend `render_help_modal_blocks_canvas_bleed_through_and_keeps_right_padding` to assert right-column alignment (`"Enter"`, `"q"`, `"Ctrl+C"` share the exact same x-coordinate).

Must still work:
  - All existing Help modal tests in `src/tui/ui.rs`, `tests/e2e.rs`, and `tests/regression.rs` pass unchanged (including `centered_rect(78, 19, area)` opaque backdrop, zero canvas bleed-through, `"Connect (A depends on B)"`, `"r / S  Pull status from active adapters"`, `"Switch RON theme"`, and `"[Esc/?/Enter/q] Close"`).

Drops: In `ModalState::Help`, the refresh key label `"Ctrl+L / F5"` (and `"Ctrl+L/F5"` at `< 80`) is shortened to `"^L/F5"` for uniform 7-column right-key alignment, and `"Pull adapter status"` at `< 80` cols is shortened to `"Pull sync status"` so `60x24` keeps right-border padding without wrapping.

Tests:
  - `render_help_modal_aligns_right_column_across_narrow_and_wide_widths`: opens `ModalState::Help` via `?` and renders at `60x24`, `68x24`, `79x24`, `80x24`, and `120x30` -> locates the rendered modal box, asserts every right-column heading/key starts at the exact same x-coordinate (`popup.x + 1 + left_col_width + 2`), every right-column description (`"Zoom in"`, `"Pull ..."`, `"Settings"`, `"Refresh view"`, `"Quit"`, `"Force quit"`, etc.) starts at `right_x + 7`, `"Connect (A depends on B)"` and `"[Esc/?/Enter/q] Close"` appear unclipped, and every interior row ends with `" "` immediately before `"│"`.
  - `render_help_modal_blocks_canvas_bleed_through_and_keeps_right_padding`: continues verifying `80x24` opaque backdrop, `centered_rect(78, 19, area)`, zero canvas glyph bleed-through, right-border padding, and asserts `"Enter"`, `"q"`, and `"Ctrl+C"` start at the same x-coordinate.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn render_help_modal_aligns_right_column_across_narrow_and_wide_widths\b' src/tui/ui.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 32B: Fix Header Width Budgeting to Preserve `MODE` and `GAPS` Alert Styling & Add Narrow/Long-Name Tests (`BUG-0089`, `TASK-0169`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 32B: Fix `render_header` width budgeting in `src/tui/ui.rs` to truncate only `title_text` first so `MODE` and `GAPS: N` (with bold `alert_error` `gap_style`) stay intact across narrow widths and medium/long project names, and add regression tests (`BUG-0089`, `TASK-0169`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/ui.rs
READ_ONLY_REFS:
  - src/tui/ui.rs:187-292 (render_header)
  - src/tui/ui.rs:790-813 (truncate_text)
  - src/tui/ui.rs:1549-1668 (render_reorganized_keybind_bars_across_header_canvas_and_footer)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/tui/canvas.rs, src/tui/modal.rs, src/tui/app/*, src/tui/terminal.rs, tests/*, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.

[PRE_GATE]
grep -qE 'fn render_help_modal_aligns_right_column_across_narrow_and_wide_widths\b' src/tui/ui.rs

[MUTATION_SPEC]
Advances: BUG-0089, TASK-0169
Goal: `render_header` keeps `MODE: <mode>` and `GAPS: <n>` (preserving bold `alert_error` `gap_style` when `gap_count > 0`) visible on narrow terminals (`60x24`, `68x24`, `74x24`) and with medium/long project names (`>= 21` and `>= 44` chars at `80x24`) by truncating only `title_text` before ever dropping `MODE` or dropping/re-styling `GAPS`.

Contract & Behavior:
  1. `src/tui/ui.rs` (`render_header`):
     - When `inner_w > right_w + 1` (`left_budget = inner_w - right_w - 1`):
       a. If `title_w + mode_w + gaps_w <= left_budget`: render full `title_text` (`header_style`), `mode_text` (`base`), and `gaps_text` (`gap_style`), appending `" | {status_text}"` inline if `3 + status_w <= rem` or storing `overflow_status` otherwise (unchanged Tier 1).
       b. Else if `left_budget >= mode_w + gaps_w + 12` (minimum recognizable title width of `12` display columns): render `truncate_text(&title_text, left_budget - mode_w - gaps_w)` (`header_style`), full `mode_text` (`base`), and full `gaps_text` (`gap_style`), overflowing non-empty `status_text` to `overflow_status`.
       c. Else if `left_budget >= 4 + gaps_w` (at least `1` title col + `" | "` + `gaps_w`): drop `mode_text` and render `truncate_text(&title_text, left_budget - 3 - gaps_w)` (`header_style`), `" | "` (`base`), and full `gaps_text` (`gap_style`), overflowing non-empty `status_text`.
       d. Else: render `truncate_text(&gaps_text, left_budget)` in `gap_style`, overflowing non-empty `status_text`.
       - Pad `inner_w.saturating_sub(left_w + right_w)` spaces and append `right_spans` (`r/S sync  push `) without wrapping or overflowing `area.width`.
     - When `inner_w <= right_w + 1` (ultra-narrow, right keybinds omitted):
       - If `inner_w >= 4 + gaps_w`: render `truncate_text(&title_text, inner_w - 3 - gaps_w)` (`header_style`), `" | "` (`base`), and full `gaps_text` (`gap_style`).
       - Else: render `truncate_text(&gaps_text, inner_w)` in `gap_style`.
       - Overflow any non-empty `status_text` to `overflow_status`.
     - Never concatenate `title_text` and `gaps_text` into a single `header_style` string before truncating.
  2. `src/tui/ui.rs` (unit tests):
     - Extend `render_reorganized_keybind_bars_across_header_canvas_and_footer` to assert `MODE: Navigate` in row `y = 1` at `80x24` and `120x30`.
     - Add `render_header_preserves_mode_and_gap_alert_on_narrow_and_long_names` verifying narrow widths, medium/long project names, active modes (`Navigate`, `MoveCard`), bold `alert_error` styling on `"GAPS: 1"`, right-aligned `r/S sync` / `push`, and `status_message` bottom-border overflow.

Must still work:
  - At `80x24` and `120x30` with `"Example Project"`, `ROCKET BENCH :: Example Project` remains untruncated alongside `MODE: Navigate`, `GAPS: 1`, `r/S sync`, and `push`.
  - When `gap_count == 0`, `GAPS: 0` continues rendering in `base` style without `alert_error`.
  - Inline status display when width allows, bottom-border status overflow when tight, and all existing tests across `src/tui/ui.rs`, `tests/e2e.rs`, and `tests/regression.rs` continue to pass.

Drops: none

Tests:
  - `render_header_preserves_mode_and_gap_alert_on_narrow_and_long_names`: renders `App` with `gap_count == 1` across: (a) `60x24`, `68x24`, `74x24` with `"Example Project"` -> asserts `MODE: Navigate`, `GAPS: 1` (every `"GAPS: 1"` cell has `fg == alert_error` and `Modifier::BOLD`), `r/S sync`, and `push` appear on `y = 1`; (b) `80x24` with a 25-char project name and a 55-char project name in both `InputMode::Navigate` and `InputMode::MoveCard` -> asserts `"ROCKET BENCH ::"`, `"…"`, `MODE: Navigate`/`MODE: MoveCard`, `GAPS: 1` (bold `alert_error`), `r/S sync`, and `push` appear on `y = 1`; (c) `40x16` with a 55-char project name and non-empty `status_message` -> asserts `GAPS: 1` (bold `alert_error`), `r/S sync`, and `push` appear on `y = 1` while `status_message` appears on `y = 2`; (d) `16x16` -> asserts `GAPS: 1` (bold `alert_error`) renders without panicking.
  - `render_reorganized_keybind_bars_across_header_canvas_and_footer`: verifies `MODE: Navigate` and `GAPS: 1` alongside all existing 4-region assertions at `80x24` and `120x30`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn render_header_preserves_mode_and_gap_alert_on_narrow_and_long_names\b' src/tui/ui.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 33 Step Blocks

### STEP 33A: Replace Ambiguous Unicode Canvas Arrowheads with Strictly 1-Cell ASCII Arrowheads (`BUG-0092`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 33A: Replace Unicode triangle arrowheads (`▶`, `◀`, `▼`, `▲`) in `src/tui/canvas.rs` with strictly 1-cell ASCII arrowheads (`>`, `<`, `v`, `^`) so horizontal connections never shift subsequent card or Component Details borders, and update/add border-alignment tests across `src/tui/canvas.rs`, `src/tui/ui.rs`, and `tests/e2e.rs` (`BUG-0092`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/canvas.rs
  - src/tui/ui.rs
  - tests/e2e.rs
READ_ONLY_REFS:
  - src/tui/canvas.rs:255-316 (is_arrow, merge_corridor_glyph)
  - src/tui/canvas.rs:394-438 (primary_edge_endpoints)
  - src/tui/canvas.rs:816-847 (candidate_end_anchors)
  - src/tui/canvas.rs:1078-1085 (place_label_for_edge)
  - src/tui/canvas.rs:1219-1251 (alternate_label_candidates)
  - src/tui/ui.rs:1405-1424 (render_canvas_column_displays_connected_cards_progress_and_arrow)
  - tests/e2e.rs:379-390 (e2e_cli_and_tui_pull_sync_and_render_with_mock_adapter)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/tui/app/*, src/tui/modal.rs, src/tui/style.rs, src/tui/terminal.rs, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not modify `forbidden_canvas_chars` in `src/tui/ui.rs:2635` (Help modal legitimately contains `'v'` and `'^'`).

[PRE_GATE]
true

[MUTATION_SPEC]
Advances: BUG-0092
Goal: Every canvas connection arrowhead uses a guaranteed 1-cell-wide ASCII glyph (`'>'`, `'<'`, `'v'`, `'^'`) instead of emoji/ambiguous-width Unicode triangles (`'▶'`, `'◀'`, `'▼'`, `'▲'`), eliminating right-shift corruption on subsequent component card borders and the `Component Details` panel border across all zoom scales.

Contract & Behavior:
  1. `src/tui/canvas.rs`:
     - Replace `'▶'` -> `'>'`, `'◀'` -> `'<'`, `'▼'` -> `'v'`, and `'▲'` -> `'^'` in:
       - `is_arrow`
       - `primary_edge_endpoints` (`RouteDir::Right` -> `'>'`, `RouteDir::Left` -> `'<'`, `RouteDir::Down` -> `'v'`, `RouteDir::Up` -> `'^'`)
       - `candidate_end_anchors` (same directional mapping)
       - `place_label_for_edge` (`is_horizontal_seg` matches `'─' | '>' | '<'`)
       - `alternate_label_candidates` (horizontal matches `'─' | '>' | '<'`, vertical matches `'│' | 'v' | '^'`)
     - Preserve all existing orthogonal routing, card-avoidance, intersection-merging (`merge_corridor_glyph` keeps arrowheads over box-drawing corridors), and label placement rules.
     - Update existing unit tests in `src/tui/canvas.rs` asserting `'▶'`, `'◀'`, `'▼'`, `'▲'` to assert `'>'`, `'<'`, `'v'`, `'^'`.
     - Add unit test `horizontal_and_vertical_arrows_use_single_cell_ascii_and_keep_borders_aligned`.
  2. `src/tui/ui.rs`:
     - Update `render_canvas_column_displays_connected_cards_progress_and_arrow` (`src/tui/ui.rs:1422`) to assert `text.contains('>')`.
  3. `tests/e2e.rs`:
     - Update `e2e_cli_and_tui_pull_sync_and_render_with_mock_adapter` (`tests/e2e.rs:385`) to assert `snapshot.contains('>')`.

Must still work:
  - Card-avoiding orthogonal routing, corridor merging (`├`, `┤`, `┬`, `┴`, `┼`), and label placement across `Compact`, `Normal`, and `Expanded` zoom scales.
  - `render_help_modal_blocks_canvas_bleed_through_and_keeps_right_padding` and all existing E2E and regression tests.

Drops: none

Tests:
  - `horizontal_and_vertical_arrows_use_single_cell_ascii_and_keep_borders_aligned` (`src/tui/canvas.rs`): builds a multi-card `App` with horizontal (`left -> right` and `right -> left`) and vertical (`top -> bottom` and `bottom -> top`) connections on shared rows/columns and renders via `crate::tui::ui::render` at `140x36` across `ZoomLevel::Compact`, `ZoomLevel::Normal`, and `ZoomLevel::Expanded` -> asserts routed segments and buffer cells contain ASCII arrowheads (`'>'`, `'<'`, `'v'`, `'^'`) at target anchor positions, asserts zero occurrences of `'▶'`, `'◀'`, `'▼'`, `'▲'` anywhere in the rendered buffer, and asserts every card right border (`│`/`║`) and the `Component Details` left/right borders sit at their exact expected x-coordinates on rows shared with horizontal arrows.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn horizontal_and_vertical_arrows_use_single_cell_ascii_and_keep_borders_aligned\b' src/tui/canvas.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 33B: Move `r/S sync` and `push` Inline into Top Utility Bar & Unify Header Width Budgeting (`BUG-0093`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 33B: Place `r/S sync` and `push` inline to the left of right-aligned `settings  ? help` in `render_top_utility_bar`, remove right-aligned keybinds from `render_header` with a single unified `inner_w` width-tier ladder, and update/add UI tests in `src/tui/ui.rs` (`BUG-0093`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/ui.rs
READ_ONLY_REFS:
  - src/tui/ui.rs:146-317 (mnemonic_key_style, push_mnemonic_item, render_top_utility_bar, render_header)
  - src/tui/ui.rs:1524-1829 (render_footer_uses_real_case_underlined_mnemonics_and_fits_80_cols, render_reorganized_keybind_bars_across_header_canvas_and_footer, render_header_preserves_mode_and_gap_alert_on_narrow_and_long_names)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/tui/canvas.rs, src/tui/app/*, src/tui/modal.rs, src/tui/terminal.rs, tests/*, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.

[PRE_GATE]
grep -qE 'fn horizontal_and_vertical_arrows_use_single_cell_ascii_and_keep_borders_aligned\b' src/tui/canvas.rs

[MUTATION_SPEC]
Advances: BUG-0093
Goal: `r/S sync` and `push` render inline on row `y = 0` immediately left of far-right `settings  ? help` instead of stacking below them in row `y = 1`, while `render_header` uses the entire `area.width` budget for project title, `MODE`, `GAPS: N`, and `status_message` with no width discontinuities.

Contract & Behavior:
  1. `src/tui/ui.rs` (`render_top_utility_bar`, `y = 0`):
     - Right-align utility hints using `mnemonic_key_style` (underlined accent) for `r`, `S`, `p`, `s`, `?` and `muted_style` for labels:
       - Sync cluster: `r/S sync  push` (14 display cols: `r/S sync` + 2 spaces + `push`).
       - Inter-cluster gap: 3 spaces (`"   "`), matching `render_footer`'s cluster spacing.
       - Right cluster: `settings  ? help ` (17 display cols: `settings` + 2 spaces + `? help` + trailing space).
       - Combined inline line width: 34 display cols (`r/S sync  push   settings  ? help `).
     - Width handling:
       - If `usize::from(area.width) >= 34`: render `r/S sync  push   settings  ? help ` right-aligned on `y = 0`.
       - Else (including `17..=33` and `< 17`): omit `r/S sync  push` and render `settings  ? help ` right-aligned on `y = 0` so `? help` stays intact down to width `17` and clips cleanly without panicking below `17`.
  2. `src/tui/ui.rs` (`render_header`, `y = 1..=2`):
     - Remove `right_spans` (`r/S sync` and `push`) completely from `render_header`.
     - Budget the full `inner_w = usize::from(area.width)` with a single unified width-tier ladder (never concatenating `title_text` and `gaps_text` into one style before truncation):
       a. If `title_w + mode_w + gaps_w <= inner_w`: render full `title_text` (`header_style`), `mode_text` (`base`), and `gaps_text` (`gap_style`); if `!status_text.is_empty()` and `3 + status_w <= inner_w - (title_w + mode_w + gaps_w)`, append `" | {status_text}"` (`base`), else store `overflow_status = Some(status_text)` for `y = 2`.
       b. Else if `inner_w >= mode_w + gaps_w + 12`: render `truncate_text(&title_text, inner_w - mode_w - gaps_w)` (`header_style`), full `mode_text` (`base`), and full `gaps_text` (`gap_style`); overflow any non-empty `status_text` to `y = 2`.
       c. Else if `inner_w >= 6 + gaps_w` (ensuring `>= 3` title columns so at least `" R…"` appears rather than a content-free `"… | "`/`" … | "` prefix): render `truncate_text(&title_text, inner_w - 3 - gaps_w)` (`header_style`), `" | "` (`base`), and full `gaps_text` (`gap_style`); overflow any non-empty `status_text` to `y = 2`.
       d. Else: render `truncate_text(&gaps_text, inner_w)` (`gap_style`); overflow any non-empty `status_text` to `y = 2`.
  3. `src/tui/ui.rs` (unit tests):
     - Update `render_footer_uses_real_case_underlined_mnemonics_and_fits_80_cols` so `r/S sync` and `push` (and underlined `r`, `S`, `p`) are verified on `y = 0` (`utility_row`) and absent from `y = 1` (`header_row`).
     - Update `render_reorganized_keybind_bars_across_header_canvas_and_footer` so `y = 0` contains `r/S sync`, `push`, `settings`, `? help` in strict left-to-right order (`sync_pos < push_pos < settings_pos < help_pos`, `utility_row.trim_end().ends_with("? help")`) and `y = 1` contains title, `MODE: Navigate`, `GAPS: 1` without `r/S sync` or `push`.
     - Update `render_header_preserves_mode_and_gap_alert_on_narrow_and_long_names` so `r/S sync` and `push` are asserted on `y = 0` (at widths `>= 34`) and absent from `y = 1`, and verify `GAPS: 1` with bold `alert_error` styling remains intact across every ultra-narrow width `16..=22` as well as `40x16`.
     - Add `render_top_utility_bar_places_sync_and_push_inline_left_of_settings_and_help`.

Must still work:
  - `settings` and `? help` remain far right on `y = 0` (so `tests/regression.rs:873` continues to pass).
  - `MODE` and `GAPS: N` (with bold `alert_error` styling when `gap_count > 0`, `base` when `0`) and bottom-border `status_message` overflow on `y = 2` continue working across narrow and long-project-name terminals.
  - Bottom footer row (`y = h - 1`) and `Snap Grid` border hints remain unchanged.

Drops: none

Tests:
  - `render_top_utility_bar_places_sync_and_push_inline_left_of_settings_and_help`: renders `App` at `120x30`, `80x24`, `60x24`, `34x24`, `24x16`, and `16x16` -> at `>= 34` cols asserts `y = 0` ends with `"r/S sync  push   settings  ? help "` with underlined `r`, `S`, `p`, `s`, `?` and `y = 1` omits `"r/S sync"` and `"push"`; at `24x16` asserts `y = 0` omits `"r/S sync"` and `"push"` while keeping `"settings  ? help "` intact at far right; at `16x16` asserts no panic and `y = 1` keeps `"GAPS: 1"` intact.
  - `render_header_preserves_mode_and_gap_alert_on_narrow_and_long_names`: verifies `GAPS: 1` (bold `alert_error`) across every width `16..=22`, `40x16`, `60x24`–`74x24`, and `80x24` with medium/long names, with zero `"r/S sync"` / `"push"` on `y = 1`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn render_top_utility_bar_places_sync_and_push_inline_left_of_settings_and_help\b' src/tui/ui.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 33C: Add Canvas-Protected Column Width Scaling Layout & `App` State Methods (`FEAT-0015`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 33C: Add `column_layout_for` and column-width bounds in `src/tui/ui.rs` plus `App` column-width delta state and focus-aware `scale_focused_up`/`scale_focused_down` methods in `src/tui/app/state.rs`, wired into `render()` with layout/clamping unit tests (`FEAT-0015`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/ui.rs
  - src/tui/app/state.rs
READ_ONLY_REFS:
  - src/tui/ui.rs:34-75 (column_layout, render)
  - src/tui/app/state.rs:48-120 (App, App::new, zoom_in, zoom_out)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/tui/app/actions.rs, src/tui/app/mod.rs, src/tui/canvas.rs, tests/*, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not change `pub fn column_layout(area: Rect) -> [Rect; 3]` signature or its default `(0, 0)` widths.
  - Do not change `App::zoom_in` or `App::zoom_out` behavior.

[PRE_GATE]
grep -qE 'fn render_top_utility_bar_places_sync_and_push_inline_left_of_settings_and_help\b' src/tui/ui.rs

[MUTATION_SPEC]
Advances: FEAT-0015
Goal: `App` tracks independent width deltas for `Components` and `Component Details`, `render()` computes three-column rects through a canvas-protected `column_layout_for`, and `App::scale_focused_up` / `App::scale_focused_down` step the focused column cleanly with dead-keypress-free clamping and safe resize behavior.

Contract & Behavior:
  1. `src/tui/ui.rs`:
     - Export constants:
       - `pub const COLUMN_WIDTH_STEP: i16 = 4;`
       - `pub const MIN_LIST_WIDTH: u16 = 10;`
       - `pub const MAX_LIST_WIDTH: u16 = 48;`
       - `pub const MIN_DETAIL_WIDTH: u16 = 12;`
       - `pub const MAX_DETAIL_WIDTH: u16 = 60;`
       - `pub const MIN_CANVAS_WIDTH: u16 = 20;`
     - Add `pub fn column_layout_for(area: Rect, list_width_delta: i16, detail_width_delta: i16) -> [Rect; 3]` and have `pub fn column_layout(area: Rect) -> [Rect; 3]` delegate to `column_layout_for(area, 0, 0)`:
       - Base widths remain `base_left = ((u32::from(area.width) * 19 / 100) as u16).clamp(14, 22).min(area.width / 3)` and `base_right = ((u32::from(area.width) * 25 / 100) as u16).clamp(18, 30).min(area.width / 3)`.
       - When `list_width_delta == 0 && detail_width_delta == 0`, return the exact default split `(base_left, remaining, base_right)`.
       - Otherwise clamp `left_w` to `[MIN_LIST_WIDTH.min(base_left), MAX_LIST_WIDTH.min(area.width / 2).max(base_left)]` and `right_w` to `[MIN_DETAIL_WIDTH.min(base_right), MAX_DETAIL_WIDTH.min(area.width / 2).max(base_right)]`.
       - Protect center canvas: `min_canvas = MIN_CANVAS_WIDTH.min(area.width / 3)` and `side_budget = area.width.saturating_sub(min_canvas)`. If `left_w.saturating_add(right_w) > side_budget`, trim excess first from any positive expansion above `(base_left, base_right)` (proportionally / deterministically) and if still above `side_budget` down toward `(min_left, min_right)` until `left_w + right_w <= side_budget`, guaranteeing `cols[1].width >= min_canvas`, non-overlapping columns, and `cols[0].width + cols[1].width + cols[2].width == area.width` with zero underflow/panic for all `area.width` including `0`.
     - In `render(frame, app)`: set `app.last_body_width = Some(chunks[2].width)` and call `column_layout_for(chunks[2], app.list_width_delta, app.detail_width_delta)`.
  2. `src/tui/app/state.rs`:
     - Add public fields on `App` initialized in `App::new`:
       - `pub list_width_delta: i16` (`0`)
       - `pub detail_width_delta: i16` (`0`)
       - `pub last_body_width: Option<u16>` (`None`)
     - Add `pub fn scale_focused_up(&mut self)` and `pub fn scale_focused_down(&mut self)`:
       - `FocusColumn::Canvas`: delegates to `self.zoom_in()` / `self.zoom_out()`.
       - `FocusColumn::List`: computes candidate delta (`saturating_add`/`saturating_sub(COLUMN_WIDTH_STEP)`). When `self.last_body_width` is `Some(body_w)`, evaluates `column_layout_for` at `Rect::new(0, 0, body_w, 1)` against default `(0, 0)` and stores the achieved `i16` delta `(new_left - base_left)` so repeated presses past min/max accumulate zero dead-keypress debt, setting `self.status_message = format!("Components width: {} cols", new_cols[0].width)`. When `self.last_body_width` is `None`, clamps delta to `-12..=34` and sets `self.status_message` to `"Components width: default"` (if `0`) or `format!("Components width: {delta:+} cols")`.
       - `FocusColumn::Detail`: identical logic for `self.detail_width_delta`, `new_cols[2].width`, headless clamp `-18..=42`, and `self.status_message` `"Details width: {} cols"` / `"Details width: default"` / `format!("Details width: {delta:+} cols")`.
  3. `src/tui/ui.rs` (unit tests):
     - Add `column_layout_for_scales_side_columns_and_protects_canvas_across_widths`.

Must still work:
  - `column_layout(area)` returns identical rects to prior behavior (including `>= 60%` canvas width at `140` cols and 4x4 Compact capacity at `114x26`).
  - Existing `+`/`=`/`-` key handling in `actions.rs` and all existing unit/E2E/regression tests continue to pass until `STEP 33D` wires key dispatch.

Drops: none

Tests:
  - `column_layout_for_scales_side_columns_and_protects_canvas_across_widths` (`src/tui/ui.rs`): calls `column_layout_for` at widths `140`, `120`, `80`, `60`, `40`, and `0` with default `(0, 0)`, positive/negative `list_width_delta`, positive/negative `detail_width_delta`, and extreme simultaneous deltas `(+200, +200)` / `(-200, -200)` -> asserts `(0, 0)` matches `column_layout(area)`, positive deltas widen the target column up to max bounds, negative deltas narrow it down to min bounds, center canvas width is always `>= MIN_CANVAS_WIDTH.min(width / 3)`, rects never overlap, and widths always sum to `area.width`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn column_layout_for\b' src/tui/ui.rs && grep -qE 'pub fn scale_focused_up\b' src/tui/app/state.rs && grep -qE 'fn column_layout_for_scales_side_columns_and_protects_canvas_across_widths\b' src/tui/ui.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 33D: Wire Focus-Aware `+/-` Key Dispatch & Update/Add Zoom and Column-Scaling Tests (`FEAT-0015`)

* **Recommended Command:** `/boost`
* **Restaged:** 2

```text
[STEP_ID]
STEP 33D: Route `+`/`=`/`-` in `App::handle_key` (`src/tui/app/actions.rs`) to `scale_focused_up`/`scale_focused_down` so canvas zoom requires `FocusColumn::Canvas` while `List`/`Detail` focus scales column width, update existing canvas-zoom tests in `src/tui/app/mod.rs`, `src/tui/canvas.rs`, `src/tui/ui.rs`, and `tests/e2e.rs`, and add focus-aware scaling tests (`FEAT-0015`, `TASK-0177`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app/actions.rs
  - src/tui/app/mod.rs
  - src/tui/canvas.rs
  - src/tui/ui.rs
  - tests/e2e.rs
READ_ONLY_REFS:
  - src/tui/app/state.rs:105-160 (zoom_in, zoom_out, scale_focused_up, scale_focused_down)
  - src/tui/app/actions.rs:860-880 (handle_key)
  - src/tui/app/mod.rs:1638-1671 (zoom_keys_cycle_between_compact_normal_and_expanded)
  - src/tui/canvas.rs:2100-2145 (zoom_out_pulls_scroll_back_to_show_all_fitting_cards)
  - src/tui/ui.rs:2071-2125 (render_component_list_shows_expand_collapse_indicators_and_nested_indentation)
  - tests/e2e.rs:1145-1206 (e2e_canvas_zoom_levels_and_compact_4x4_capacity)
  - tests/e2e.rs:1320-1374 (e2e_vertical_scroll_and_minimum_4x4_compact_canvas)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/tui/modal.rs, src/tui/terminal.rs, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md; also do not modify production rendering code in src/tui/ui.rs (reserved for STEP 33E).

[PRE_GATE]
grep -qE 'pub fn scale_focused_up\b' src/tui/app/state.rs && grep -qE 'pub fn column_layout_for\b' src/tui/ui.rs

[MUTATION_SPEC]
Advances: FEAT-0015, TASK-0177
Goal: Pressing `+`/`=` or `-` scales the currently focused column (`Components` when `FocusColumn::List`, `Snap Grid` zoom when `FocusColumn::Canvas`, `Component Details` when `FocusColumn::Detail`), verified end-to-end across unit and integration tests.

Contract & Behavior:
  1. `src/tui/app/actions.rs`:
     - In `App::handle_key`, route `KeyCode::Char('+') | KeyCode::Char('=')` to `self.scale_focused_up()` and `KeyCode::Char('-')` to `self.scale_focused_down()`.
  2. `src/tui/app/mod.rs`:
     - Update `zoom_keys_cycle_between_compact_normal_and_expanded` to switch focus to `FocusColumn::Canvas` (via `KeyCode::Tab`) before testing `+`/`=`/`-` canvas zoom transitions.
     - Add unit test `scale_keys_are_focus_aware_for_list_canvas_and_detail`.
  3. `src/tui/canvas.rs`:
     - Update `zoom_out_pulls_scroll_back_to_show_all_fitting_cards` (`src/tui/canvas.rs:2120`) to focus `FocusColumn::Canvas` (via `KeyCode::Tab`) before pressing `+`/`-`.
  4. `tests/e2e.rs`:
     - Update `e2e_canvas_zoom_levels_and_compact_4x4_capacity` and `e2e_vertical_scroll_and_minimum_4x4_compact_canvas` to focus `FocusColumn::Canvas` (via `KeyCode::Tab`) before pressing `+`/`=`/`-` for canvas zoom, switching back to `FocusColumn::List` (`KeyCode::BackTab`) around `select_component_by_id` (which navigates linearly with `Down`/`Up`), then returning to `FocusColumn::Canvas` (`KeyCode::Tab`) before `-`/`-`.
     - Add E2E test `e2e_focus_aware_column_width_scaling_and_canvas_zoom`.
  5. `src/tui/ui.rs` (tests only):
     - Update `render_component_list_shows_expand_collapse_indicators_and_nested_indentation` (`src/tui/ui.rs:2075`) to focus `FocusColumn::Canvas` (via `KeyCode::Tab`) before pressing `+` to zoom the canvas to `Normal`, then return focus to `FocusColumn::List` (via `KeyCode::BackTab`). Leave all production rendering code in `src/tui/ui.rs` untouched (reserved for `STEP 33E`).

Must still work:
  - Modal text input (`+`, `=`, `-` inside modals) remains captured by the active modal before `handle_key` reaches column/zoom dispatch.
  - `Tab` / `BackTab` focus cycling (`List -> Canvas -> Detail -> List`) and directional navigation (`hjkl`/arrows) behave identically.
  - `App::zoom_in()` and `App::zoom_out()` direct methods continue to zoom the canvas unconditionally.

Drops:
  - Pressing `+`/`=`/`-` while focused on `FocusColumn::List` or `FocusColumn::Detail` no longer zooms the `Snap Grid` canvas; it now expands/contracts the focused side column instead, and canvas zoom requires `FocusColumn::Canvas` (`FEAT-0015`).

Tests:
  - `scale_keys_are_focus_aware_for_list_canvas_and_detail` (`src/tui/app/mod.rs`): starts on `FocusColumn::List`, exercises `+`, `=`, `-` (verifying `list_width_delta` changes while `viewport.zoom == ZoomLevel::Compact` and `detail_width_delta == 0`), presses `Tab` to `FocusColumn::Canvas` and exercises `+`/`-` (verifying `viewport.zoom` changes while deltas stay constant), presses `Tab` to `FocusColumn::Detail` and exercises `+`/`-` (verifying `detail_width_delta` changes while `viewport.zoom` and `list_width_delta` stay constant), and sets `last_body_width = Some(80)` then presses `+` repeatedly past max followed by a single `-` to prove zero dead-keypress debt.
  - `e2e_focus_aware_column_width_scaling_and_canvas_zoom` (`tests/e2e.rs`): creates a workspace `App`, renders at `120x30`, widens `Components` on `List` focus (`+`/`+`) and verifies the rendered buffer's `Components` column expands while `Snap Grid` stays `[Compact]`, tabs to `Canvas` and verifies `+` transitions `[Compact]` -> `[Normal]` without altering side column widths, tabs to `Detail` and widens/narrows `Component Details` verifying its rendered border moves accordingly, then re-renders at `60x24` to prove safe canvas-protected clamping on terminal shrink.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'scale_focused_up' src/tui/app/actions.rs && grep -qE 'fn scale_keys_are_focus_aware_for_list_canvas_and_detail\b' src/tui/app/mod.rs && grep -qE 'fn e2e_focus_aware_column_width_scaling_and_canvas_zoom\b' tests/e2e.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 33E: Add Column Width Border Hints, Update Keyboard Help Modal & Add Rendered UI Tests (`FEAT-0015`)

* **Recommended Command:** `/goal`
* **Restaged:** 2

```text
[STEP_ID]
STEP 33E: Add `+/- width` bottom-border hints on `Components` and `Component Details` panels, update `ModalState::Help` right-column zoom/width wording while preserving 19-row height and 7-column alignment, and add rendered column-scaling UI tests in `src/tui/ui.rs` (`FEAT-0015`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/ui.rs
READ_ONLY_REFS:
  - src/tui/canvas.rs:1281-1300 (Snap Grid bottom-border hint styling)
  - src/tui/ui.rs:395-510 (render_component_list, render_detail_panel)
  - src/tui/ui.rs:1007-1117 (ModalState::Help)
  - src/tui/ui.rs:1584-1707 (render_reorganized_keybind_bars_across_header_canvas_and_footer)
  - src/tui/ui.rs:1832-1864 (render_help_modal_fits_80x24_without_wrapping_or_footer_clipping)
  - src/tui/ui.rs:2735-2876 (render_help_modal_aligns_right_column_across_narrow_and_wide_widths)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/tui/canvas.rs, src/tui/app/*, src/tui/modal.rs, src/tui/terminal.rs, tests/*, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.

[PRE_GATE]
grep -qE 'fn e2e_focus_aware_column_width_scaling_and_canvas_zoom\b' tests/e2e.rs

[MUTATION_SPEC]
Advances: FEAT-0015
Goal: Users see discoverable `+/- width` hints on the `Components` and `Component Details` panel borders (paralleling `+/- zoom  filter` on `Snap Grid`) and updated focus-aware `Zoom & Width` descriptions in the Keyboard Help modal without regressing Help alignment or narrow-terminal rendering.

Contract & Behavior:
  1. `src/tui/ui.rs` (`render_component_list` and `render_detail_panel`):
     - Attach a right-aligned `.title_bottom(...)` hint using `mnemonic_key_style(&app.theme)` on `"+/-"` and `style::muted_style(&app.theme)` on surrounding spaces/`" width "` (matching `Snap Grid`'s border hint styling):
       - When `area.width >= 13`: `" +/- width "` (11 cols, fits inside `area.width - 2 >= 11`).
       - When `7 <= area.width < 13`: `" +/- "` (5 cols, fits cleanly even when narrowed to `MIN_LIST_WIDTH = 10` or `MIN_DETAIL_WIDTH = 12`).
       - When `area.width < 7`: omit the bottom border hint.
  2. `src/tui/ui.rs` (`ModalState::Help`):
     - Update only the first 3 rows of `right_rows` (preserving 15 total rows, 19-row modal height, 7-column key prefix alignment, zero wrapping, and `>= 1` blank space before right border across `60x24`, `68x24`, `79x24`, `80x24`, and `120x30`):
       - Narrow (`area.width < 80`, max right width `<= 23` cols):
         - `("Zoom & Width", true)`
         - `("+ / =  Zoom in / widen", false)`
         - `("-      Zoom out/narrow", false)`
       - Wide (`area.width >= 80`, max right width `<= 39` cols):
         - `("Zoom & Width", true)`
         - `("+ / =  Zoom in / widen pane", false)`
         - `("-      Zoom out / narrow pane", false)`
     - Notice both narrow and wide variants preserve `"Zoom in"` and `"Zoom out"` substrings so existing Help modal tests in `src/tui/ui.rs` and `tests/e2e.rs` remain satisfied.
  3. `src/tui/ui.rs` (unit tests):
     - Update `render_help_modal_aligns_right_column_across_narrow_and_wide_widths` (`expected_right_rows` rows 0–2) to assert the updated `Zoom & Width` heading and descriptions across all 5 terminal sizes (`60x24`, `68x24`, `79x24`, `80x24`, `120x30`).
     - Extend `render_reorganized_keybind_bars_across_header_canvas_and_footer` to assert `+/- width` appears on both `Components` and `Component Details` bottom borders at `80x24` and `120x30` (and stays absent from the bottom footer bar).
     - Add `render_focus_aware_column_scaling_updates_rendered_borders_and_hints`.

Must still work:
  - `render_help_modal_fits_80x24_without_wrapping_or_footer_clipping`, `render_help_modal_blocks_canvas_bleed_through_and_keeps_right_padding`, and `tests/e2e.rs` Help modal assertions all continue to pass.
  - `Snap Grid` keeps its `+/- zoom  filter` bottom-border hint unchanged.
  - Narrow terminals (`60x24`, `40x16`) and minimized side columns (`10` / `12` cols) render cleanly without panic or border corruption.

Drops: none

Tests:
  - `render_focus_aware_column_scaling_updates_rendered_borders_and_hints`: renders `App` at `80x24` and `120x30` -> verifies default `Components` and `Component Details` bottom borders display `+/- width`; sends `+` on `List` focus and verifies the rendered `Components` right border (`│`) shifts right by 4 cols while `Snap Grid` stays `[Compact]`; narrows `Components` to `MIN_LIST_WIDTH` (`10` cols) and verifies its bottom border cleanly falls back to `+/-` without panic; tabs to `Detail`, sends `+`, and verifies the rendered `Component Details` left border (`│`) shifts left by 4 cols while `Components` stays unchanged.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn render_focus_aware_column_scaling_updates_rendered_borders_and_hints\b' src/tui/ui.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 34 Step Blocks

### STEP 34A: Normalize Both Side-Column Deltas & Fix Budget-Contention / Post-Shrink Scaling (`BUG-0094`, `TASK-0178`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 34A: Fix `scale_list_by` and `scale_detail_by` in `src/tui/app/state.rs` so both side-column deltas normalize idempotently with focused-column priority, and add contention/post-shrink/status-parity unit tests in `src/tui/app/mod.rs` and `src/tui/ui.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app/state.rs
  - src/tui/app/mod.rs
  - src/tui/ui.rs
READ_ONLY_REFS:
  - src/tui/ui.rs:35-119 (MIN_LIST_WIDTH, MAX_LIST_WIDTH, MIN_DETAIL_WIDTH, MAX_DETAIL_WIDTH, MIN_CANVAS_WIDTH, trim_pair_toward_floor, column_layout_for)
  - src/tui/app/state.rs:128-187 (scale_focused_up, scale_focused_down, scale_list_by, scale_detail_by)
  - src/tui/app/mod.rs:1676-1745 (scale_keys_are_focus_aware_for_list_canvas_and_detail)
  - src/tui/ui.rs:3234-3342 (render_focus_aware_column_scaling_updates_rendered_borders_and_hints)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/tui/canvas.rs, src/tui/modal.rs, src/tui/terminal.rs, src/tui/app/actions.rs, tests/*, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not alter `column_layout_for` base ratios, min/max constants, or canvas width protection semantics in `src/tui/ui.rs` (only add the unit test in `src/tui/ui.rs`).

[PRE_GATE]
true

[MUTATION_SPEC]
Advances: BUG-0094, TASK-0178
Goal: Pressing `+`/`=`/`-` on `FocusColumn::List` or `FocusColumn::Detail` never double-trims on the next render, never shrinks the focused pane on `+`, never widens the unfocused pane on `-`, and always displays a `status_message` width that equals the actual rendered pane width — including under `side_budget` contention (`80x24`) and after terminal shrinks (`140x36 -> 60x24`).

Contract & Behavior:
  1. `src/tui/app/state.rs` (`scale_list_by` and `scale_detail_by`):
     - When `self.last_body_width` is `Some(body_w)`:
       - Construct `area = Rect::new(0, 0, body_w, 1)` and compute `base_cols = column_layout_for(area, 0, 0)` and `cur_cols = column_layout_for(area, self.list_width_delta, self.detail_width_delta)`.
       - Derive normalized current rendered deltas relative to `base_cols` (`cur_list_delta = cur_cols[0].width - base_cols[0].width`, `cur_detail_delta = cur_cols[2].width - base_cols[2].width`).
       - When scaling the focused column (`List` in `scale_list_by`, `Detail` in `scale_detail_by`) by `step`:
         - Compute `cand_focused_delta = cur_focused_delta.saturating_add(step)`.
         - If `step > 0`: give the focused column priority over any above-base slack currently held by the opposing side column (`cur_other_delta > 0`), without dipping below the opposing column's base width (or its current width if already below base) and while strictly preserving `MIN_CANVAS_WIDTH.min(area.width / 3)` via `column_layout_for`. Specifically, compute the focused column's achievable target width against `cur_other_delta.min(0)`, cap the opposing column's width to `cur_other_w.min(side_budget.saturating_sub(target_focused_w))`, convert that capped opposing width to its delta relative to `base_other`, and resolve `new_cols = column_layout_for(area, resolved_list_cand, resolved_detail_cand)`.
         - If `step <= 0`: resolve `new_cols = column_layout_for(area, ...)` using `cand_focused_delta` and `cur_other_delta` so narrowing the focused pane gives freed columns to the canvas and never widens the unfocused pane.
       - Normalize and store **both** `self.list_width_delta` and `self.detail_width_delta` from `new_cols[0].width - base_cols[0].width` and `new_cols[2].width - base_cols[2].width` (clamped/converted safely to `i16`).
       - Set `self.status_message` to `format!("Components width: {} cols", new_cols[0].width)` (for `List`) or `format!("Details width: {} cols", new_cols[2].width)` (for `Detail`).
       - Guaranteed invariants for all `body_w: u16` (including `0`, `40`, `60`, `80`, `120`, `140`):
         - Exact idempotence: `column_layout_for(area, self.list_width_delta, self.detail_width_delta) == new_cols`.
         - Monotonicity: `step > 0` guarantees `new_focused_w >= cur_focused_w`; `step < 0` guarantees `new_focused_w <= cur_focused_w` and `new_other_w <= cur_other_w`.
         - Symmetry: at `80x24`, widening `List` to max (`[40, 20, 20]`) then repeatedly pressing `+` on `Detail` steps `Detail` up to `[20, 20, 40]` in clean `4`-col increments without stalling or shrinking; widening `Detail` to max (`[15, 20, 40]`) then pressing `+` on `List` steps `List` up to `[40, 20, 20]` symmetrically.
     - When `self.last_body_width` is `None`: keep existing pre-render fallback clamping (`list: -12..=34`, `detail: -18..=42`) and `"Components width: default"` / `"Details width: default"` / `"{:+} cols"` status messages unchanged.
  2. `src/tui/app/mod.rs`:
     - Add unit test `scale_keys_under_side_budget_contention_and_post_shrink_stay_idempotent`.
  3. `src/tui/ui.rs`:
     - Add rendered `TestBackend` unit test `render_column_scaling_contention_and_post_shrink_match_status_message` (no production code changes in `src/tui/ui.rs`).

Must still work:
  - `scale_keys_are_focus_aware_for_list_canvas_and_detail`, `column_layout_for_scales_side_columns_and_protects_canvas_across_widths`, `render_focus_aware_column_scaling_updates_rendered_borders_and_hints`, and `e2e_focus_aware_column_width_scaling_and_canvas_zoom` all continue to pass.
  - Zero dead-keypress debt after clamping at max or min width on either side column.
  - Ultra-narrow widths (`area.width == 0`, `30`, `40`, `60`) never panic or violate `cols[0].width + cols[1].width + cols[2].width == area.width`.

Drops: none

Tests:
  - `scale_keys_under_side_budget_contention_and_post_shrink_stay_idempotent` (`src/tui/app/mod.rs`):
    - At `body_w = 80`: widen `List` to max (`40/20/20`), Tab to `Detail`, press `+` repeatedly -> each press produces `new_detail >= cur_detail`, `column_layout_for` is idempotent on `(list_width_delta, detail_width_delta)`, `status_message` equals `format!("Details width: {} cols", cols[2].width)`, and `Detail` reaches `40` (`[20, 20, 40]`) with zero dead-keypress debt on the subsequent `-`.
    - At `body_w = 80`: widen `Detail` to max (`15/20/40`), Tab to `List`, press `+` 4 times, Tab back to `Detail`, press `+` -> `Detail` grows (never shrinks) and `status_message` matches rendered `cols[2].width`.
    - Post-shrink `140 -> 60`: widen both panels to max at `140`, set `last_body_width = Some(60)`, record `pre_cols`, press `+` on `List` -> `List` width `>= pre_cols[0].width` and idempotent; then press `-` on `List` -> `List` shrinks while `Detail` does not widen and `Canvas` expands.
  - `render_column_scaling_contention_and_post_shrink_match_status_message` (`src/tui/ui.rs`):
    - Drives real `ui::render` + `App::handle_key` through `80x24` contention (`List` max -> `Detail` `+` presses) and `140x36 -> 60x24` resize followed by `+` and `-` on `List`, verifying every frame's rendered vertical border column (`│`) matches `column_layout_for(body, app.list_width_delta, app.detail_width_delta)` and `app.status_message` matches the rendered column width.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn scale_keys_under_side_budget_contention_and_post_shrink_stay_idempotent\b' src/tui/app/mod.rs && grep -qE 'fn render_column_scaling_contention_and_post_shrink_match_status_message\b' src/tui/ui.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 34B: Escalate `HierarchyDrift` to Error & Add `--fail-on-warnings` to `rktb audit` (`FEAT-0017`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 34B: Escalate `FindingKind::HierarchyDrift` to `FindingSeverity::Error` in `src/audit.rs`, add `--fail-on-warnings` to `Command::Audit` in `src/cli.rs`, and update affected callers/tests in `src/cli.rs` and `tests/e2e.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/audit.rs
  - src/cli.rs
  - tests/e2e.rs
READ_ONLY_REFS:
  - src/audit.rs:190-280 (audit_project HierarchyDrift checks)
  - src/audit.rs:485-530 (audit_detects_duplicates_cycles_missing_parent_self_edge_overlap_and_drift)
  - src/cli.rs:34-120 (Command::Audit and execute_command Audit arm)
  - tests/e2e.rs:206-211,315-320 (existing Command::Audit struct literals)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/model.rs, src/storage.rs, src/tui/*, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not change `FindingKind::UnpushedFeatures` severity (it must remain `FindingSeverity::Warning`).

[PRE_GATE]
true

[MUTATION_SPEC]
Advances: FEAT-0017
Goal: `rktb audit --strict` automatically catches half-wired sub-components (`HierarchyDrift`) with `[ERROR]` output and exit code `1`, and `rktb audit --fail-on-warnings` exits `1` whenever any `[ERROR]` or `[WARN]` finding (such as `UnpushedFeatures`) is present.

Contract & Behavior:
  1. `src/audit.rs`:
     - Both `FindingKind::HierarchyDrift` emission sites (`parent_id` without matching `EdgeKind::Contains` connection, and `EdgeKind::Contains` connection without matching child `parent_id`) must emit `FindingSeverity::Error` (keeping their existing `kind`, `component_id`, and message wording unchanged).
     - `FindingKind::UnpushedFeatures` remains `FindingSeverity::Warning`.
     - Update the existing assertion in `audit_detects_duplicates_cycles_missing_parent_self_edge_overlap_and_drift` for `FindingKind::HierarchyDrift` to expect `FindingSeverity::Error`.
  2. `src/cli.rs`:
     - Extend `Command::Audit` to:
       `Audit { #[arg(long)] strict: bool, #[arg(long)] fail_on_warnings: bool }`
     - Exit code rules in `execute_command` for `Command::Audit { strict, fail_on_warnings }`:
       - If `fail_on_warnings` is `true`: exit code `1` if `!findings.is_empty()` (any `Error` or `Warning`), `0` if `findings.is_empty()`.
       - Else if `strict` is `true`: exit code `1` if any finding has `FindingSeverity::Error` (which now includes `HierarchyDrift`), `0` if only `Warning` findings exist or workspace is clean.
       - Else (`strict == false && fail_on_warnings == false`): exit code `0` (report-only, printing all `[ERROR]` and `[WARN]` findings or `"No audit findings.\n"`).
     - Update existing `Command::Audit` struct literals in `src/cli.rs` unit tests to pass `fail_on_warnings: false`.
     - Add unit test `cli_audit_strict_fails_on_hierarchy_drift_and_fail_on_warnings_fails_on_warnings`.
  3. `tests/e2e.rs`:
     - Update the existing `Command::Audit { strict: true }` struct literals (`tests/e2e.rs:207` and `tests/e2e.rs:316`) to include `fail_on_warnings: false`.

Must still work:
  - Existing `rktb audit` (no flags) remains report-only (`exit_code = 0`).
  - Existing `rktb audit --strict` continues to exit `0` when only `UnpushedFeatures` (`[WARN]`) exists and exits `1` on any structural `[ERROR]`.
  - All existing `audit.rs`, `cli.rs`, `regression.rs`, and `e2e.rs` tests pass.

Drops: none

Tests:
  - `audit_detects_duplicates_cycles_missing_parent_self_edge_overlap_and_drift` (`src/audit.rs`): asserts `FindingKind::HierarchyDrift` has `FindingSeverity::Error`.
  - `cli_audit_strict_fails_on_hierarchy_drift_and_fail_on_warnings_fails_on_warnings` (`src/cli.rs`):
    - Half-wired sub-component (`parent_id` set without `Contains` edge, and separately `Contains` edge without `parent_id`) -> `strict: false, fail_on_warnings: false` exits `0` with `[ERROR]`; `strict: true, fail_on_warnings: false` exits `1` with `[ERROR]`.
    - Warning-only workspace (`UnpushedFeatures` only) -> `strict: true, fail_on_warnings: false` exits `0` with `[WARN]`; `strict: false, fail_on_warnings: true` exits `1` with `[WARN]`; `strict: true, fail_on_warnings: true` exits `1` with `[WARN]`.
    - Error-only workspace (gap component) -> `strict: false, fail_on_warnings: true` exits `1` with `[ERROR]`.
    - Clean workspace -> `strict: true, fail_on_warnings: true` exits `0` with `"No audit findings."`.
    - Clap parsing check: `Cli::try_parse_from(["rktb", "audit", "--fail-on-warnings"])` and `["rktb", "audit", "--strict", "--fail-on-warnings"]` both succeed with expected boolean fields.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fail_on_warnings:\s*bool' src/cli.rs && grep -qE 'fn cli_audit_strict_fails_on_hierarchy_drift_and_fail_on_warnings_fails_on_warnings\b' src/cli.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 34C: Add `rktb component add|edit|remove` CLI Subcommands with Hierarchy & Grid Sync (`FEAT-0016`)

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 34C: Add `rktb component add|edit|remove` subcommands to `src/cli.rs` with automatic `parent_id` <-> `EdgeKind::Contains` sync, global free-grid assignment/auto-expansion, validation, and atomic rollback.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/cli.rs
READ_ONLY_REFS:
  - src/model.rs:11-39,87-179 (ComponentKind, EdgeKind, Component, Connection, GridConfig, GridPos, Project)
  - src/archetype.rs:76-140 (scaffold_component, scaffold_sub_component)
  - src/storage.rs:16-28,203-295 (validate_component_id, save_project_config, save_component, delete_component, load_project)
  - src/tui/app/actions.rs:188-320,636-740 (TUI CreateComponent and DeleteComponent parent_id/Contains sync and rollback patterns)
  - src/error.rs:1-54 (RbError variants)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/model.rs, src/storage.rs, src/archetype.rs, src/tui/*, tests/*, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not change existing CLI subcommand names, flags, or output formats (`init`, `audit`, `export`, `push`, `pull`).

[PRE_GATE]
grep -qE 'fail_on_warnings:\s*bool' src/cli.rs

[MUTATION_SPEC]
Advances: FEAT-0016
Goal: Agents and scripts can create, edit, reparent, detach, and remove `.rocket/` components and sub-components via `rktb component add|edit|remove` without hand-editing TOML files, while maintaining zero `HierarchyDrift` and zero grid overlaps.

Contract & Behavior:
  1. `src/cli.rs` (public CLI types):
     - Define `pub enum ComponentKindArg` deriving `Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum` with `#[value(rename_all = "snake_case")]` covering all 11 `ComponentKind` variants (`Concept`, `Interface`, `Logic`, `Data`, `Integration`, `UiView`, `DataStream`, `ServiceCore`, `CliTool`, `Storage`, `Custom`) and converting 1-to-1 to `ComponentKind`.
     - Define `pub enum ComponentCommand` deriving `Debug, clap::Subcommand` with variants:
       - `Add`:
         - `--id <ID>` (`String`, required)
         - `--name <NAME>` (`String`, required)
         - `--kind <KIND>` (`ComponentKindArg`, default `Concept`)
         - `--parent <PARENT_ID>` (`Option<String>`)
         - `--description <DESC>` (`Option<String>`)
         - `--relative-path <PATH>` (`Option<String>`)
         - `--col <U16>` (`Option<u16>`), `--row <U16>` (`Option<u16>`)
         - `--tag <TAG>` (`Vec<String>`, repeatable), `--tech <TECH>` (`Vec<String>`, repeatable), `--file <FILE>` (`Vec<String>`, repeatable), `--feature <TITLE>` (`Vec<String>`, repeatable)
       - `Edit`:
         - positional `id: String`
         - `--name <NAME>` (`Option<String>`)
         - `--kind <KIND>` (`Option<ComponentKindArg>`)
         - `--parent <PARENT_ID>` (`Option<String>`, `conflicts_with = "clear_parent"`)
         - `--clear-parent` (`bool`, `conflicts_with = "parent"`)
         - `--description <DESC>` (`Option<String>`)
         - `--relative-path <PATH>` (`Option<String>`, `conflicts_with = "clear_relative_path"`)
         - `--clear-relative-path` (`bool`, `conflicts_with = "relative_path"`)
         - `--col <U16>` (`Option<u16>`), `--row <U16>` (`Option<u16>`)
         - `--add-feature <TITLE>` (`Vec<String>`, repeatable)
       - `Remove`:
         - positional `id: String`
     - Add `Command::Component { #[command(subcommand)] action: ComponentCommand }`.
  2. `ComponentCommand::Add` behavior:
     - Validate `storage::validate_component_id(&id)?`; trim `--name` and reject blank (`RbError::InvalidArgument`); reject duplicate ID (`RbError::AlreadyExists`).
     - Validate `--col`/`--row`: supplying only one without the other returns `RbError::InvalidArgument`. If explicit `(col, row)` is provided, reject if occupied by any existing component (`RbError::Validation`), and expand `candidate_config.grid` (`cols = cols.max(col + 1)`, `rows = rows.max(row + 1)`) if outside current bounds.
     - If `--col`/`--row` are omitted, assign a globally unoccupied `GridPos` (checking all `project.components` positions):
       - With `--parent <pid>`: pick the nearest free cell to the parent's `position` by Manhattan distance (tie-breaking deterministically by `(row, col)`); if all cells in current `grid` are occupied, expand `grid.rows += 1` (ensuring `grid.cols >= 1`) and place at `(parent_pos.col.min(grid.cols - 1), old_rows)`.
       - Without `--parent`: pick the first globally unoccupied cell deterministically within `0..grid.rows` x `0..grid.cols`; if full, expand `grid.rows += 1` (ensuring `grid.cols >= 1`) and place at `(0, old_rows)`.
     - If `--parent <pid>` is given: reject `pid == id` (`RbError::Validation`); reject missing parent (`RbError::NotFound`); scaffold with `archetype::scaffold_sub_component(&id, trimmed_name, kind, pos, &pid)`; ensure `Connection { from: pid, to: id, kind: EdgeKind::Contains, label: None }` is present in `candidate_config.connections`.
     - Otherwise scaffold with `archetype::scaffold_component(&id, trimmed_name, kind, pos)`.
     - Apply optional fields: `--description` overrides archetype default; `--relative-path` trims to `Some(non_empty)` or `None`; non-empty `--tag` values (trimmed, dropping empties) replace archetype default tags when provided; `--tech` and `--file` populate `tech_stack` and `files` (trimmed, dropping empties); each `--feature` trims and rejects blank (`RbError::InvalidArgument`), appending `FeatureItem { id: format!("{id}_f{n}"), title, pushed: false, external_id: None }` with unique `n`.
     - Atomic persistence: save component via `storage::save_component`, then save `candidate_config` via `storage::save_project_config` if grid or connections changed; if `save_project_config` fails, roll back by calling `storage::delete_component(root, &id)` before returning the error.
     - Return `CliOutput { stdout: ..., exit_code: 0 }` containing the component ID and assigned `(col, row)`.
  3. `ComponentCommand::Edit` behavior:
     - Load project and locate existing component `id` (`RbError::NotFound` if missing).
     - Validate `--name` (if provided, trim and reject blank -> `RbError::InvalidArgument`), `--col`/`--row` pairing (`InvalidArgument` if only one given; `Validation` if occupied by another component; auto-expand `grid` if outside bounds), and `--add-feature` titles (reject blank -> `InvalidArgument`, append unique `{id}_f{n}` `FeatureItem`s).
     - Parent updates:
       - `--parent <new_pid>`: reject `new_pid == id` (`RbError::Validation`), reject missing `new_pid` (`RbError::NotFound`), reject cycles where walking `parent_id` ancestors from `new_pid` reaches `id` (`RbError::Validation`); remove any stale `EdgeKind::Contains` edges where `c.to == id && c.from != new_pid`; ensure `Contains` edge `(new_pid -> id)` exists; set `candidate.parent_id = Some(new_pid)`.
       - `--clear-parent`: remove all `EdgeKind::Contains` edges where `c.to == id`; set `candidate.parent_id = None`.
     - Apply `--kind`, `--description`, `--relative-path` (trimmed; empty becomes `None`), `--clear-relative-path` (`None`).
     - Atomic persistence: save updated component, then save config if changed; on config save failure, roll back previous component before returning the error.
     - Return `CliOutput { stdout: ..., exit_code: 0 }` naming the updated component ID.
  4. `ComponentCommand::Remove` behavior:
     - Locate existing component `id` (`RbError::NotFound` if missing).
     - Detach every direct child whose `parent_id.as_deref() == Some(id.as_str())` (`parent_id = None`), saving each detached child with rollback of already-written children on failure.
     - Remove all connections where `c.from == id || c.to == id` from `candidate_config.connections` and save config if changed (rolling back detached children on failure).
     - Call `storage::delete_component(root, &id)` (rolling back config and detached children on failure).
     - Return `CliOutput { stdout: ..., exit_code: 0 }` naming the removed component ID.

Must still work:
  - Existing `rktb init`, `audit`, `export`, `push`, and `pull` commands and tests remain unchanged.
  - Projects created or mutated by `rktb component add|edit|remove` pass `audit::audit_project` with zero `HierarchyDrift`, zero `InvalidParent`, and zero `InvalidGrid` findings.

Drops: none

Tests:
  - `cli_component_add_edit_remove_syncs_hierarchy_and_grid` (`src/cli.rs`):
    - Initializes workspace, adds top-level `core` (`--kind logic`, `--feature`), adds sub-component `worker` (`--parent core`, `--feature`, omitted `--col`/`--row`), adds second parent `ui`, verifies distinct grid positions, `parent_id = Some("core")`, matching `Contains` edge, and zero `HierarchyDrift`/`InvalidGrid` audit errors.
    - Fills a small `2x1` grid and adds another component without `--col`/`--row` -> verifies automatic grid expansion and zero overlap.
    - Runs `component edit worker --parent ui --add-feature "Handle jobs"` -> verifies `worker.parent_id == Some("ui")`, old `core -> worker` `Contains` edge removed, new `ui -> worker` `Contains` edge present, unique feature appended, and zero `HierarchyDrift`.
    - Runs `component edit worker --clear-parent` -> verifies `parent_id == None` and `Contains` edge removed.
    - Reparents `worker` under `ui`, then runs `component remove ui` -> verifies `ui` files deleted, `worker.parent_id` detached to `None`, all `ui` edges removed, and zero `HierarchyDrift`/`DanglingConnection`/`InvalidParent`.
  - `cli_component_crud_rejects_invalid_parent_cycles_overlaps_and_bad_args` (`src/cli.rs`):
    - Rejects invalid ID (`../bad`), duplicate ID, blank `--name`, missing `--parent`, self-parent, 2-hop parent cycle (`a -> b`, then edit `a --parent b`), lone `--col` without `--row`, occupied explicit `--col`/`--row`, blank `--feature`, and removing/editing a missing component ID, while verifying on-disk project state remains uncorrupted.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub enum ComponentCommand\b' src/cli.rs && grep -qE 'fn cli_component_add_edit_remove_syncs_hierarchy_and_grid\b' src/cli.rs && grep -qE 'fn cli_component_crud_rejects_invalid_parent_cycles_overlaps_and_bad_args\b' src/cli.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 34D: Add `rktb connect add|remove` CLI Subcommands with `Contains` Sync (`FEAT-0016`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 34D: Add `rktb connect add|remove` subcommands to `src/cli.rs` keeping `EdgeKind::Contains` edges and child `parent_id` synchronized with cycle/duplicate/missing validation and atomic rollback.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/cli.rs
READ_ONLY_REFS:
  - src/model.rs:28-39,77-86 (EdgeKind, Connection)
  - src/tui/app/actions.rs:491-603 (TUI UpdateConnection Contains sync and rollback pattern)
  - src/error.rs:1-54 (RbError variants)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/model.rs, src/storage.rs, src/audit.rs, src/tui/*, tests/*, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not alter `ComponentCommand` or existing CLI subcommand interfaces.

[PRE_GATE]
grep -qE 'pub enum ComponentCommand\b' src/cli.rs

[MUTATION_SPEC]
Advances: FEAT-0016
Goal: Agents and scripts can add and remove component connections via `rktb connect add|remove` with automatic `EdgeKind::Contains` <-> `parent_id` synchronization, cycle prevention, and clean error reporting.

Contract & Behavior:
  1. `src/cli.rs` (public CLI types):
     - Define `pub enum EdgeKindArg` deriving `Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum` with `#[value(rename_all = "snake_case")]` covering all 6 `EdgeKind` variants (`DependsOn`, `DataFlow`, `Renders`, `Invokes`, `Contains`, `Custom`) and converting 1-to-1 to `EdgeKind`.
     - Define `pub enum ConnectCommand` deriving `Debug, clap::Subcommand` with variants:
       - `Add`:
         - `--from <FROM_ID>` (`String`, required)
         - `--to <TO_ID>` (`String`, required)
         - `--kind <KIND>` (`EdgeKindArg`, default `DependsOn`)
         - `--label <LABEL>` (`Option<String>`)
       - `Remove`:
         - `--from <FROM_ID>` (`String`, required)
         - `--to <TO_ID>` (`String`, required)
         - `--kind <KIND>` (`Option<EdgeKindArg>`)
     - Add `Command::Connect { #[command(subcommand)] action: ConnectCommand }`.
  2. `ConnectCommand::Add` behavior:
     - Reject self-connection (`from == to`) -> `RbError::Validation`.
     - Reject missing `from` or `to` component -> `RbError::NotFound`.
     - Reject duplicate connection with the same `(from, to, kind)` -> `RbError::AlreadyExists`.
     - Trim `--label`; store `None` if omitted or whitespace-only.
     - When `kind == EdgeKind::Contains`:
       - Reject cycles where walking `parent_id` ancestors from `from` reaches `to` (`RbError::Validation`).
       - Remove any existing `EdgeKind::Contains` edge pointing to `to` from a different parent (`c.kind == EdgeKind::Contains && c.to == to && c.from != from`) so `to` never has competing `Contains` parents.
       - Push `Connection { from, to, kind: EdgeKind::Contains, label }` onto `candidate_config.connections`.
       - Set `to` component's `parent_id = Some(from.clone())`.
       - Atomic persistence: save `candidate_config` via `storage::save_project_config`, then save updated `to` component via `storage::save_component`; if `save_component` fails, roll back `project.config` before returning the error.
     - For non-`Contains` kinds: push `Connection { from, to, kind, label }` and save `candidate_config`.
     - Return `CliOutput { stdout: ..., exit_code: 0 }` summarizing the added connection (`from -> to`).
  3. `ConnectCommand::Remove` behavior:
     - Filter `project.config.connections` removing entries where `c.from == from && c.to == to` and (when `--kind` is `Some(k)`) `c.kind == k`.
     - If zero connections matched -> `RbError::NotFound`.
     - If any removed connection had `kind == EdgeKind::Contains` and `to` component exists with `parent_id.as_deref() == Some(from.as_str())`, clear `to.parent_id = None`.
     - Atomic persistence: save `candidate_config` via `storage::save_project_config`, then save updated `to` component if cleared; if `save_component` fails, roll back `project.config` before returning the error.
     - Return `CliOutput { stdout: ..., exit_code: 0 }` summarizing the removed connection(s) and count.

Must still work:
  - A parent and child can hold both a `Contains` edge and a functional edge (e.g., `Invokes` or `DependsOn`) simultaneously; `connect remove --from <p> --to <c> --kind invokes` removes only `Invokes` without clearing `parent_id` or `Contains`.
  - Projects mutated by `rktb connect add|remove` pass `audit::audit_project` with zero `HierarchyDrift` and zero `InvalidParent` errors.

Drops: none

Tests:
  - `cli_connect_add_and_remove_syncs_contains_parent_id_and_edges` (`src/cli.rs`):
    - Adds `depends_on` and `invokes` edges with labels (verifying whitespace-only label normalizes to `None`).
    - Adds `contains` edge `parent_a -> child` -> verifies `child.parent_id == Some("parent_a")` and zero `HierarchyDrift`; adds `invokes` edge `parent_a -> child` simultaneously -> removes `--kind invokes` and verifies `Contains` and `parent_id` remain intact.
    - Adds `contains` edge `parent_b -> child` -> verifies stale `parent_a -> child` `Contains` edge is replaced, `child.parent_id == Some("parent_b")`, and zero `HierarchyDrift`.
    - Removes `contains` edge `parent_b -> child` -> verifies `child.parent_id == None`, edge removed, and zero `HierarchyDrift`.
    - Adds two functional edges between `a` and `b`, removes without `--kind` -> verifies both edges removed.
  - `cli_connect_rejects_self_missing_duplicate_cycle_and_absent_remove` (`src/cli.rs`):
    - Rejects self-connection, missing `from`, missing `to`, duplicate `(from, to, kind)`, `Contains` cycle (`a` contains `b`, then `connect add --from b --to a --kind contains`), and `connect remove` for a non-existent edge, verifying on-disk state stays untouched.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub enum ConnectCommand\b' src/cli.rs && grep -qE 'fn cli_connect_add_and_remove_syncs_contains_parent_id_and_edges\b' src/cli.rs && grep -qE 'fn cli_connect_rejects_self_missing_duplicate_cycle_and_absent_remove\b' src/cli.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 34E: Add E2E Scaling Contention & CLI CRUD/Audit Binary Tests + Update `README.md` (`TASK-0178`, `FEAT-0016`, `FEAT-0017`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 34E: Add E2E tests in `tests/e2e.rs` for column-scaling contention/post-shrink/status parity and `rktb` CLI component/connect CRUD + `audit --fail-on-warnings`, and document the new CLI options and subcommands in `README.md`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - tests/e2e.rs
  - README.md
READ_ONLY_REFS:
  - tests/e2e.rs:1470-1565 (existing CARGO_BIN_EXE_rktb CLI binary test helpers)
  - tests/e2e.rs:2312-2443 (e2e_focus_aware_column_width_scaling_and_canvas_zoom)
  - src/cli.rs:1-220 (Command, ComponentCommand, ConnectCommand, Audit flags)
  - README.md:85-105 (existing CLI subcommand table)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/*, tests/ci_parity.rs, tests/regression.rs, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not alter or weaken any existing E2E tests in `tests/e2e.rs`.

[PRE_GATE]
grep -qE 'fn render_column_scaling_contention_and_post_shrink_match_status_message\b' src/tui/ui.rs && grep -qE 'pub enum ConnectCommand\b' src/cli.rs

[MUTATION_SPEC]
Advances: TASK-0178, FEAT-0016, FEAT-0017
Goal: End-to-end TUI and compiled-binary CLI tests prove contention/post-shrink column scaling parity, `rktb audit --strict` / `--fail-on-warnings` exit behavior, and full `rktb component` / `rktb connect` workflows, and `README.md` accurately documents the updated CLI surface.

Contract & Behavior:
  1. `tests/e2e.rs`:
     - Add `e2e_column_scaling_contention_post_shrink_and_status_parity`:
       - Initializes a workspace with reserved placeholders (`testuser@example.com`), loads `App`, and drives real `render_app` + `App::handle_key`:
         - At `80x24`: widen `Components` (`List`) to max, Tab to `Detail`, press `+` repeatedly -> verify every `+` keeps `Detail` width `>=` previous rendered width, reaches `40` cols, keeps `Snap Grid` `>= 20` cols, aligns rendered `│`/`┌`/`┐` borders with `column_layout_for`, and keeps `app.status_message` matching actual rendered column width after every press.
         - At `140x36`: widen both `List` and `Detail` to max, then render at `60x24` (`app.last_body_width == Some(60)`), press `+` on `List` -> verify `List` never shrinks and `status_message` matches rendered `List` width on the next frame; press `-` on `List` -> verify `List` shrinks by 4 while `Detail` stays unchanged and `Snap Grid` expands.
     - Add `e2e_cli_component_connect_crud_and_audit_fail_on_warnings`:
       - Runs the compiled `CARGO_BIN_EXE_rktb` binary end-to-end against a tempdir workspace:
         - `rktb --path <dir> init --name rktb-crud-e2e --description "CLI CRUD E2E"` -> exit `0`.
         - `rktb --path <dir> component add --id core --name "Core Service" --kind logic --feature "Core logic"` and `rktb --path <dir> component add --id worker --name "Worker" --kind logic --parent core --feature "Run jobs"` (omitting `--col`/`--row` to verify automatic non-overlapping coordinates) -> both exit `0`.
         - `rktb --path <dir> audit --strict` -> exit `0` (only `UnpushedFeatures` `[WARN]`, zero `HierarchyDrift`); `rktb --path <dir> audit --fail-on-warnings` -> exit `1` with `[WARN]` in stdout.
         - `rktb --path <dir> component add --id ui --name "UI" --kind interface --feature "Render"` + `rktb --path <dir> component edit worker --parent ui` + `rktb --path <dir> connect add --from ui --to core --kind invokes --label "calls"` + `rktb --path <dir> connect add --from core --to worker --kind contains` -> all exit `0`, `worker.parent_id == Some("core")`, and `rktb --path <dir> audit --strict` exits `0`.
         - Corrupt hierarchy on disk (save a component with `parent_id = Some("ui")` without a `Contains` edge) -> `rktb --path <dir> audit --strict` exits `1` with `[ERROR]` in stdout; repair via `rktb --path <dir> connect add --from ui --to <id> --kind contains` -> `rktb --path <dir> audit --strict` returns to exit `0`.
         - `rktb --path <dir> connect remove --from ui --to core --kind invokes` and `rktb --path <dir> component remove core` -> both exit `0`, `worker.parent_id` detached to `None`, `core` files removed, and `rktb --path <dir> audit --strict` exits `0`.
  2. `README.md`:
     - Update the CLI subcommands table (`README.md:92-97`) to document:
       - `rktb audit [--strict] [--fail-on-warnings]` (noting `--strict` fails on `[ERROR]` including `HierarchyDrift`, and `--fail-on-warnings` fails on any `[ERROR]` or `[WARN]` finding).
       - `rktb component add|edit|remove ...` (brief accurate summary of ID/name/kind/parent/grid/feature flags and automatic `parent_id` <-> `Contains` sync).
       - `rktb connect add|remove ...` (brief accurate summary of `--from`, `--to`, `--kind`, `--label` and automatic `Contains` <-> `parent_id` sync).

Must still work:
  - All existing `tests/e2e.rs`, `tests/regression.rs`, and `tests/ci_parity.rs` tests pass unchanged.

Drops: none

Tests:
  - `e2e_column_scaling_contention_post_shrink_and_status_parity` (`tests/e2e.rs`): verifies `80x24` contention and `140x36 -> 60x24` post-shrink `+`/`-` scaling with rendered border and `status_message` parity.
  - `e2e_cli_component_connect_crud_and_audit_fail_on_warnings` (`tests/e2e.rs`): verifies compiled `rktb` binary end-to-end across `component add|edit|remove`, `connect add|remove`, `audit --strict` (`HierarchyDrift` exit `1`), and `audit --fail-on-warnings` (`UnpushedFeatures` exit `1`).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn e2e_column_scaling_contention_post_shrink_and_status_parity\b' tests/e2e.rs && grep -qE 'fn e2e_cli_component_connect_crud_and_audit_fail_on_warnings\b' tests/e2e.rs && grep -q -- '--fail-on-warnings' README.md && grep -q 'rktb component' README.md && grep -q 'rktb connect' README.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 35 Step Blocks

### STEP 35A: Prune Competing & Duplicate `Contains` Edges in TUI `UpdateConnection` (`BUG-0095`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 35A: Fix `ModalAction::UpdateConnection` in `src/tui/app/actions.rs` to prune competing and duplicate `EdgeKind::Contains` edges targeting `to` when reparenting in the TUI, and add reparenting, deduplication, and rollback unit tests in `src/tui/app/mod.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/app/actions.rs
  - src/tui/app/mod.rs
READ_ONLY_REFS:
  - src/tui/app/actions.rs:491-603 (ModalAction::UpdateConnection)
  - src/tui/app/mod.rs:1480-1563 (edit_connection_contains_ingests_and_detaches_sub_component)
  - src/tui/app/mod.rs:2630-2666 (blocking-directory cross-platform rollback test pattern)
  - src/cli.rs:848-890 (ConnectCommand::Add Contains edge pruning parity)
  - src/audit.rs:140-230 (FindingKind::HierarchyDrift [ERROR] validation)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/cli.rs, src/audit.rs, src/tui/ui.rs, src/tui/modal.rs, tests/*, scripts/*, .rocket/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not alter or weaken any existing tests in `src/tui/app/mod.rs`.

[PRE_GATE]
true

[MUTATION_SPEC]
Advances: BUG-0095
Goal: Editing an existing connection to `EdgeKind::Contains` in the TUI cleanly reparents `to` under `from` with exactly one `Contains` edge targeting `to` on disk and in memory, preserving non-`Contains` edges, cycle rejection, and atomic rollback, and producing zero `FindingKind::HierarchyDrift` errors in `audit_project`.

Contract & Behavior:
  1. `src/tui/app/actions.rs` (`ModalAction::UpdateConnection`):
     - Keep existing connection lookup (`pos`), cycle guard (`kind == EdgeKind::Contains && self.is_descendant_of(&from, &to)`), and `conn.kind = kind; conn.label = label;`.
     - When `kind == EdgeKind::Contains`, before calling `save_project_config(&self.root, &candidate_config)`, remove every other connection in `candidate_config.connections` at index `idx != pos` where `c.kind == EdgeKind::Contains && c.to == to`:
       - Any competing `other_parent -> to (Contains)` edge is pruned.
       - Any pre-existing duplicate `from -> to (Contains)` edge at `idx != pos` (e.g., when a parent has both `Contains` and a functional edge to `to` and the user edits the functional edge to `Contains`) is also pruned, keeping the edited connection at `pos` with its updated `label`.
       - Non-`Contains` edges targeting `to` (e.g., `DependsOn`, `Invokes`, `DataFlow`, `Renders`, `Custom`) and `Contains` edges targeting components other than `to` are preserved untouched.
     - Keep existing `updated_to_comp` behavior (`parent_id = Some(from)` when `kind == EdgeKind::Contains`; `parent_id = None` when `prev_kind == EdgeKind::Contains && kind != EdgeKind::Contains && c.parent_id.as_deref() == Some(from.as_str())`).
     - Keep transactional persistence & rollback unchanged: `save_project_config(&self.root, &candidate_config)` runs first; if `save_component(&self.root, updated_comp)` subsequently fails, `save_project_config(&self.root, &self.project.config)` restores the original `project.toml` (including any prior `Contains` edge and original `prev_kind`), keeps the modal open with `form.error`, sets `self.status_message`, and leaves `self.project` unchanged in memory.
     - Keep post-commit `resolve_visible_collisions_for(&to)` (when `kind == EdgeKind::Contains && self.expanded_components.contains(&from)`), `self.clamp_selection()`, `self.status_message`, `self.refresh_audit()`, and `self.mode = InputMode::Navigate`.
  2. `src/tui/app/mod.rs`:
     - Add `edit_connection_contains_reparents_without_hierarchy_drift_or_duplicates`:
       - Initializes a tempdir workspace (`init_workspace`) with 3 tracked components (each with at least one `FeatureItem` so `audit_project` has zero `UntrackedComponent` errors): `parent_a` at `(0, 0)`, `parent_b` at `(1, 0)`, and `child` at `(2, 0)` with `child.parent_id = Some("parent_a")`.
       - Saves `project.toml` containing `parent_a -> child (Contains)`, `parent_a -> child (DependsOn, label: Some("dep"))`, and `parent_b -> child (Invokes, label: Some("calls"))`.
       - Loads `App` and drives real key events (`App::handle_key`): select `parent_b`, press `E`, cycle edge kind to `EdgeKind::Contains`, and submit with `Enter`.
       - Verifies both in-memory `app` and freshly reloaded `load_project(dir.path())`:
         - `child.parent_id.as_deref() == Some("parent_b")`.
         - Exactly one `EdgeKind::Contains` edge targets `"child"`, and its `from == "parent_b"`.
         - `parent_a -> child (DependsOn, label: Some("dep"))` is still present.
         - `app.audit_findings` and `audit_project(&reloaded)` contain zero `FindingKind::HierarchyDrift` findings and zero `FindingSeverity::Error` findings.
       - Adds a second functional edge `parent_b -> child (Invokes)` to disk and reloads `App`, selects `parent_b`, opens `E`, cycles to the `Invokes` edge (`]`), switches kind to `EdgeKind::Contains`, sets label `"owned"`, and submits with `Enter` -> verifies exactly one `parent_b -> child (Contains)` edge remains on disk with `label.as_deref() == Some("owned")` and zero `FindingKind::HierarchyDrift` findings.
     - Add `edit_connection_contains_reparent_rolls_back_on_component_save_failure`:
       - Initializes a tempdir workspace with `parent_a`, `parent_b`, and `child` (`parent_id = Some("parent_a")`), with `parent_a -> child (Contains)` and `parent_b -> child (DependsOn)`.
       - Loads `App`, saves the raw bytes of `.rocket/components/child.toml`, removes `child.toml`, and creates a directory at `.rocket/components/child.toml` (cross-platform `save_component` failure without OS permission quirks).
       - Selects `parent_b`, presses `E`, cycles edge kind to `EdgeKind::Contains`, and submits with `Enter`.
       - Verifies `app.mode == InputMode::Modal`, `ModalState::EditConnection(form)` has `form.error.is_some()`, `app.status_message.contains("Failed to save component child")`, in-memory `child.parent_id == Some("parent_a")`, and in-memory connections still have `parent_a -> child (Contains)` and `parent_b -> child (DependsOn)`.
       - Removes the blocking directory and restores `child.toml` bytes, then reloads with `load_project` and verifies on-disk `project.toml` rolled back completely (`parent_a -> child (Contains)` restored, `parent_b -> child` remains `DependsOn`, `child.parent_id == Some("parent_a")`, zero `FindingKind::HierarchyDrift` findings).

Must still work:
  - `edit_connection_contains_ingests_and_detaches_sub_component`, `app_mutations_rollback_in_memory_state_on_disk_save_failure`, `multi_edge_edit_and_delete_select_non_first_edge`, and all other existing `src/tui/app/mod.rs` and workspace tests pass unchanged.

Drops: none

Tests:
  - `edit_connection_contains_reparents_without_hierarchy_drift_or_duplicates` (`src/tui/app/mod.rs`): real `App::handle_key` reparenting `child` from `parent_a` to `parent_b` and same-parent duplicate `Contains` conversion -> exactly one `Contains` edge targeting `child`, non-`Contains` edge preserved, `parent_id == Some("parent_b")`, and zero `HierarchyDrift` / `Error` audit findings in memory and on disk.
  - `edit_connection_contains_reparent_rolls_back_on_component_save_failure` (`src/tui/app/mod.rs`): real `App::handle_key` reparenting when `save_component("child")` fails -> modal stays open with error and both in-memory and on-disk `project.toml` roll back to `parent_a -> child (Contains)` + `parent_b -> child (DependsOn)`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn edit_connection_contains_reparents_without_hierarchy_drift_or_duplicates\b' src/tui/app/mod.rs && grep -qE 'fn edit_connection_contains_reparent_rolls_back_on_component_save_failure\b' src/tui/app/mod.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 36 Step Blocks

### STEP 36A: Upgrade `serde_json` (`>= 1.0.157`) & `serde` (`>= 1.0.230`) to Clear RustSec Advisories & Yanked Crates + Lock in `tests/ci_parity.rs`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 36A: Upgrade `serde_json` to `>= 1.0.157` (`RUSTSEC-2026-0649`, `RUSTSEC-2026-0650`, `RUSTSEC-2026-0659`) and `serde`/`serde_core`/`serde_derive` from yanked `1.0.229` to `>= 1.0.230` in `Cargo.toml` and `Cargo.lock`, and enforce both lockfile and manifest floors in `tests/ci_parity.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - Cargo.lock
  - tests/ci_parity.rs
READ_ONLY_REFS:
  - Cargo.toml:1-51 (package version, rust-version 1.88, [dependencies] serde and serde_json)
  - Cargo.lock:762-810 (serde, serde_core, serde_derive, and serde_json package lock entries)
  - tests/ci_parity.rs:672-716 (is_semver_at_least)
  - tests/ci_parity.rs:780-838 (ci_parity_cargo_lock_excludes_flagged_rustsec_crates)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/*, .github/workflows/*, CHANGELOG.md, README.md, tests/e2e.rs, tests/regression.rs, scripts/*, .rocket/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not bump `[package] version` in `Cargo.toml` (reserved for `STEP 36C`), do not raise `rust-version` above `1.88`, and do not weaken `[lints.rust] unsafe_code = "forbid"` or any existing `tests/ci_parity.rs` assertion.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Resolve all 6 `cargo audit --deny warnings` failures in CI (3 vulnerabilities on `serde_json 1.0.154`: `RUSTSEC-2026-0649`, `RUSTSEC-2026-0650`, `RUSTSEC-2026-0659`; and 3 yanked-crate denied warnings on `serde`, `serde_core`, `serde_derive` `1.0.229`) by requiring and locking `serde_json >= 1.0.157` and `serde`/`serde_core`/`serde_derive >= 1.0.230`, with regression tests in `tests/ci_parity.rs` preventing future lockfile or manifest regressions.

Contract & Behavior:
  1. `Cargo.toml`:
     - Under `[dependencies]`, change `serde = { version = "1", features = ["derive"] }` to `serde = { version = "1.0.230", features = ["derive"] }` and `serde_json = "1"` to `serde_json = "1.0.157"` so both locked builds and unlocked downstream builds require non-yanked `serde >= 1.0.230` (pulling matching `serde_core` and `serde_derive >= 1.0.230`) and patched `serde_json >= 1.0.157`.
     - Keep `[package] version = "0.1.0"`, `rust-version = "1.88"`, `[lints.rust]`, and all other dependencies unchanged.
  2. `Cargo.lock`:
     - Run `cargo update -p serde -p serde_core -p serde_derive -p serde_json` so every `[[package]]` entry with `name = "serde_json"` resolves to `>= 1.0.157` and every `[[package]]` entry with `name` in `["serde", "serde_core", "serde_derive"]` resolves to `>= 1.0.230` (none at yanked `1.0.229`), and verify `cargo check --workspace --all-targets --locked` and `cargo test --workspace --locked` pass cleanly.
     - Leave `rocket-bench` version at `"0.1.0"` and avoid unrelated dependency churn outside `serde` / `serde_core` / `serde_derive` / `serde_json` (and any direct transitive deps required by those versions).
  3. `tests/ci_parity.rs`:
     - Extend `ci_parity_cargo_lock_excludes_flagged_rustsec_crates` to:
       - Track `saw_serde_json`, assert every `[[package]]` with `name == "serde_json"` satisfies `is_semver_at_least(version, (1, 0, 157))` (citing `RUSTSEC-2026-0649`, `RUSTSEC-2026-0650`, and `RUSTSEC-2026-0659` in the assertion message), and assert `saw_serde_json` is `true`.
       - Track `saw_serde`, `saw_serde_core`, and `saw_serde_derive`, assert every `[[package]]` with `name` in `["serde", "serde_core", "serde_derive"]` satisfies `is_semver_at_least(version, (1, 0, 230))` (citing yanked `1.0.229` in the assertion message), and assert `saw_serde`, `saw_serde_core`, and `saw_serde_derive` are all `true`.
     - Add `ci_parity_cargo_toml_requires_patched_serde_and_serde_json` that reads and parses `Cargo.toml` as `toml::Value`, extracts `[dependencies].serde` and `[dependencies].serde_json` (supporting either a string version spec or a table containing a `version` string), strips a single optional leading `^` or `>=` comparator prefix (trimmed), and passes each stripped version directly to the existing strict 3-component `is_semver_at_least` — asserting `serde >= (1, 0, 230)` and `serde_json >= (1, 0, 157)` so unpinned `"1"` / `"1.0"`, yanked `"1.0.229"`, or vulnerable `< 1.0.157` floors fail.

Must still work:
  - Existing `ratatui` (`0.30.*`), `crossterm` (`0.29.*`), `paste` exclusion, `lru >= 0.18.2`, and workflow parity tests in `tests/ci_parity.rs`; all serde/TOML/RON/JSON serialization and deserialization paths in `src/model.rs`, `src/storage.rs`, `src/theme.rs`, `src/export.rs`, `src/adapter.rs`, `tests/e2e.rs`, and `tests/regression.rs`; and `cargo doc --no-deps --workspace --locked`.

Drops: none

Tests:
  - `ci_parity_cargo_lock_excludes_flagged_rustsec_crates` (`tests/ci_parity.rs`): reads `Cargo.lock` -> verifies `serde_json >= 1.0.157` and `serde`/`serde_core`/`serde_derive >= 1.0.230` alongside existing `ratatui`, `crossterm`, `paste`, and `lru` assertions.
  - `ci_parity_cargo_toml_requires_patched_serde_and_serde_json` (`tests/ci_parity.rs`): reads `Cargo.toml` `[dependencies]` -> verifies `serde >= 1.0.230` and `serde_json >= 1.0.157`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo check --workspace --all-targets --locked && grep -qE '^serde_json[[:space:]]*=[[:space:]]*"1\.0\.157"' Cargo.toml && grep -qE '^serde[[:space:]]*=[[:space:]]*\{[^}]*version[[:space:]]*=[[:space:]]*"1\.0\.230"' Cargo.toml && grep -qE 'fn ci_parity_cargo_toml_requires_patched_serde_and_serde_json\b' tests/ci_parity.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 36B: Stagger Weekly CI Schedule Off Top-of-Hour Monday Burst (`macos-latest` Queue Mitigation)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 36B: Stagger the weekly `schedule` cron in `.github/workflows/ci.yml` off minute `0` (`37 11 * * 1`) to mitigate `macos-latest` arm64 runner acquisition starvation while preserving full OS matrix coverage, and lock the invariant in `tests/ci_parity.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/ci.yml
  - tests/ci_parity.rs
READ_ONLY_REFS:
  - .github/workflows/ci.yml:1-35 (on.schedule, permissions, check matrix)
  - tests/ci_parity.rs:203-240 (ci_parity_workflows_pin_shas_and_define_required_jobs)
  - tests/ci_parity.rs:260-278 (assert_panics_with)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including .github/workflows/release.yml, Cargo.toml, Cargo.lock, src/*, CHANGELOG.md, README.md, scripts/*, .rocket/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not remove, downgrade, or add `continue-on-error` to `macos-latest` in `.github/workflows/ci.yml`, and do not weaken any existing SHA-pinning, permissions, or security-audit invariant in `tests/ci_parity.rs`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Reduce scheduled GitHub Actions `macos-latest` arm64 runner queue timeouts (observed on Monday top-of-hour scheduled run `47884953024` with `runner_id: 0` and zero executed steps) by staggering `.github/workflows/ci.yml`'s weekly cron off minute `0` without weakening macOS CI coverage, with parity tests enforcing the invariant.

Contract & Behavior:
  1. `.github/workflows/ci.yml`:
     - Update `on.schedule` entry from `- cron: "0 6 * * 1"` to `- cron: "37 11 * * 1"` (off-peak non-zero minute on Mondays).
     - Keep `matrix.os: [ubuntu-latest, macos-latest, windows-latest]`, `fail-fast: false`, top-level `permissions: contents: read`, all 40-char SHA-pinned `uses:` lines, and all job definitions unchanged.
  2. `tests/ci_parity.rs`:
     - Add helper `assert_ci_schedule_cron_avoids_top_of_hour(workflow_path: &Path, content: &str)` that scans the `on:` -> `schedule:` section (handling both LF and CRLF line endings and ignoring full-line or inline `#` comments), extracts every `- cron:` entry (stripping surrounding YAML single or double quotes), asserts at least one schedule cron entry exists, asserts each cron expression has exactly 5 whitespace-separated fields, and asserts the minute field (field 0) parses as an unsigned integer in `1..=59` (rejecting `"0"` and `"*"` top-of-hour / every-minute triggers).
     - Invoke `assert_ci_schedule_cron_avoids_top_of_hour(&ci_path, &ci_content)` inside `ci_parity_workflows_pin_shas_and_define_required_jobs`.
     - Add test `ci_parity_schedule_cron_check_rejects_top_of_hour_or_missing_schedule` verifying via `assert_panics_with` that synthetic workflows with `cron: "0 6 * * 1"`, `cron: "* 6 * * 1"`, or no `schedule:` cron entry panic with diagnostic messages, while a synthetic CRLF workflow with `cron: "37 11 * * 1"` passes.

Must still work:
  - All existing `ci_parity_*` tests (SHA pinning, permissions, security-audit invariants, CRLF handling, release workflow parity, and `Cargo.lock` RustSec checks) pass unchanged; `macos-latest` remains a required, un-suppressed matrix runner.

Drops: none

Tests:
  - `ci_parity_workflows_pin_shas_and_define_required_jobs` (`tests/ci_parity.rs`): validates real `.github/workflows/ci.yml` keeps `[ubuntu-latest, macos-latest, windows-latest]` and passes `assert_ci_schedule_cron_avoids_top_of_hour`.
  - `ci_parity_schedule_cron_check_rejects_top_of_hour_or_missing_schedule` (`tests/ci_parity.rs`): passes synthetic top-of-hour (`"0 6 * * 1"`), wildcard (`"* 6 * * 1"`), missing-schedule, and valid CRLF staggered (`"37 11 * * 1"`) workflows to `assert_ci_schedule_cron_avoids_top_of_hour` -> rejects invalid/top-of-hour cases and accepts staggered CRLF.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qF 'cron: "37 11 * * 1"' .github/workflows/ci.yml && grep -qF '[ubuntu-latest, macos-latest, windows-latest]' .github/workflows/ci.yml && grep -qE 'fn ci_parity_schedule_cron_check_rejects_top_of_hour_or_missing_schedule\b' tests/ci_parity.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 36C: Bump Crate Version & Release Docs to `0.1.1`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 36C: Bump Rocket Bench from `0.1.0` to patch release `0.1.1` across `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, and `README.md` with locked test and package verification.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - Cargo.lock
  - CHANGELOG.md
  - README.md
READ_ONLY_REFS:
  - Cargo.toml:1-51 ([package] version and dependencies)
  - Cargo.lock:685-700 (rocket-bench package version entry)
  - CHANGELOG.md:1-32 (Keep a Changelog format and [0.1.0] anchors)
  - README.md:10-25,344-362 (Installation and Releases v0.1.0 references)
  - tests/e2e.rs:1485-1522 (e2e_binary_cli_subprocess_lifecycle_and_errors --version assertion)
  - tests/regression.rs:334-362 (regression_cli_auto_pull_defaults_false_and_version_flag_succeeds)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/*, tests/*, .github/workflows/*, scripts/*, .rocket/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not downgrade `serde` (`>= 1.0.230`) or `serde_json` (`>= 1.0.157`) or alter existing `## [0.1.0]` changelog entries.

[PRE_GATE]
grep -qE '^serde_json[[:space:]]*=[[:space:]]*"1\.0\.157"' Cargo.toml && grep -qE '^serde[[:space:]]*=[[:space:]]*\{[^}]*version[[:space:]]*=[[:space:]]*"1\.0\.230"' Cargo.toml && grep -qF 'cron: "37 11 * * 1"' .github/workflows/ci.yml

[MUTATION_SPEC]
Goal: Prepare patch sub-version `v0.1.1` cleanly across crate manifest, lockfile, changelog, and README so `rktb --version` outputs `0.1.1`, locked tests and `cargo package` pass, and release docs match the upcoming `v0.1.1` tag.

Contract & Behavior:
  1. `Cargo.toml`:
     - Update `[package] version` from `"0.1.0"` to `"0.1.1"`.
     - Keep all other metadata, `exclude` entries, `rust-version = "1.88"`, `[lints.rust]`, and `[dependencies]` (including `serde = { version = "1.0.230", features = ["derive"] }` and `serde_json = "1.0.157"`) unchanged.
  2. `Cargo.lock`:
     - Update the `rocket-bench` `[[package]]` entry version to `"0.1.1"` (via `cargo check --workspace` / `cargo update -w`) without altering resolved dependency versions (`serde`/`serde_core`/`serde_derive >= 1.0.230`, `serde_json >= 1.0.157`), so `cargo test --workspace --locked` and `cargo package --locked --allow-dirty` pass cleanly.
  3. `CHANGELOG.md`:
     - Prepend a new `## [0.1.1] - 2026-12-14` section above `## [0.1.0] - 2026-12-06` following Keep a Changelog format with:
       - `### Security`: notes upgrading `serde_json` to `>= 1.0.157` (`RUSTSEC-2026-0649`, `RUSTSEC-2026-0650`, `RUSTSEC-2026-0659`), replacing yanked `serde` / `serde_core` / `serde_derive` `1.0.229` with `>= 1.0.230`, and locking both manifest and lockfile floors in `Cargo.toml` and `tests/ci_parity.rs`.
       - `### Changed`: notes staggering `.github/workflows/ci.yml`'s weekly schedule off top-of-hour Mondays (`37 11 * * 1`) to mitigate `macos-latest` arm64 runner queue contention while keeping full OS matrix coverage.
     - Keep `## [0.1.0] - 2026-12-06` and its contents unchanged.
     - Add `[0.1.1]: https://github.com/TheInfoMoose/Rocket-Bench/compare/v0.1.0...v0.1.1` above `[0.1.0]` at the bottom of `CHANGELOG.md`.
  4. `README.md`:
     - Update tagged release references from `v0.1.0` to `v0.1.1` in `### Install directly from Git (recommended)` (`README.md:14,17`) and `## Releases` (`README.md:348,359,360`).

Must still work:
  - `rktb --version` prints `rktb 0.1.1`; `e2e_binary_cli_subprocess_lifecycle_and_errors`, `regression_cli_auto_pull_defaults_false_and_version_flag_succeeds`, `ci_parity_cargo_metadata_and_release_docs_present`, `ci_parity_cargo_lock_excludes_flagged_rustsec_crates`, `ci_parity_cargo_toml_requires_patched_serde_and_serde_json`, `cargo doc --no-deps --workspace --locked`, and `cargo package --locked --allow-dirty` all pass cleanly.

Drops: none

Tests:
  - `e2e_binary_cli_subprocess_lifecycle_and_errors` (`tests/e2e.rs`) and `regression_cli_auto_pull_defaults_false_and_version_flag_succeeds` (`tests/regression.rs`): run compiled `rktb --version` -> stdout contains `rktb` and `0.1.1` (`env!("CARGO_PKG_VERSION")`).
  - `ci_parity_cargo_metadata_and_release_docs_present`, `ci_parity_cargo_lock_excludes_flagged_rustsec_crates`, and `ci_parity_cargo_toml_requires_patched_serde_and_serde_json` (`tests/ci_parity.rs`): validate `Cargo.toml`, `Cargo.lock`, `README.md`, and `LICENSE` under `cargo test --workspace --locked`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo test --workspace --locked && cargo package --locked --allow-dirty && grep -qE '^version[[:space:]]*=[[:space:]]*"0\.1\.1"' Cargo.toml && grep -qF '## [0.1.1]' CHANGELOG.md && grep -qF 'v0.1.1' README.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 37 Step Blocks

### STEP 37A: Upgrade `toml` (`1.2`), `ron` (`0.12`), and `Cargo.lock` with Boxed `RbError::RonParse` & Parity Guards

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 37A: Upgrade `toml` to `1.2`, `ron` to `0.12`, and refresh `Cargo.lock` to latest stable releases, box `RbError::RonParse` for `< 128`-byte error size safety, and enforce manifest/lockfile floors in `tests/ci_parity.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - Cargo.lock
  - src/error.rs
  - src/theme.rs
  - tests/ci_parity.rs
READ_ONLY_REFS:
  - .phased/interfaces/phase-37.md (§1.1, §1.2, §4.3)
  - Cargo.toml:1-51 ([package], [lints.rust], [dependencies])
  - src/error.rs:1-84 (RbError, rb_error_size_is_below_clippy_large_err_threshold, toml_parse_error_preserves_display_and_source)
  - src/theme.rs:65-103,341-360 (default_theme, load_theme_file, RonParse test)
  - tests/ci_parity.rs:673-717,781-930 (is_semver_at_least, ci_parity_cargo_lock_excludes_flagged_rustsec_crates, dependency_version_spec, strip_leading_version_comparator, ci_parity_cargo_toml_requires_patched_serde_and_serde_json)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/storage.rs, src/export.rs, src/adapter.rs, src/model.rs, src/tui/*, .github/workflows/*, README.md, CHANGELOG.md, docs/*, .rocket/*, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not bump `[package] version` (`"0.1.1"`, reserved for `STEP 37E`) or change `[package] description` (reserved for `STEP 37D`). Do not raise `rust-version` above `"1.88"`, do not weaken `[lints.rust] unsafe_code = "forbid"`, and do not downgrade `serde` (`>= 1.0.230`) or `serde_json` (`>= 1.0.157`).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Move `toml` (`0.8` -> `1.2`) and `ron` (`0.8` -> `0.12`) to their latest stable releases and refresh `Cargo.lock` while keeping `std::mem::size_of::<RbError>() < 128` across targets and locking manifest and lockfile floors in `tests/ci_parity.rs`.

Contract & Behavior:
  1. `Cargo.toml` & `Cargo.lock` per `.phased/interfaces/phase-37.md` §1.2:
     - Update `toml = "0.8"` to `toml = "1.2"` and `ron = "0.8"` to `ron = "0.12"` in `Cargo.toml` `[dependencies]`.
     - Run `cargo update` to refresh `Cargo.lock` so every `toml` entry resolves to `>= 1.2.0` (accepting SemVer `+spec-*` build metadata) and every `ron` entry resolves to `>= 0.12.0`, while keeping `rocket-bench` at `"0.1.1"`, `serde`/`serde_core`/`serde_derive >= 1.0.230`, `serde_json >= 1.0.157`, `ratatui` `0.30.*`, `crossterm` `0.29.*`, `paste` absent, and `lru >= 0.18.2`.
     - Verify `cargo test --workspace --locked` and `cargo doc --no-deps --workspace --locked` pass cleanly.
  2. `src/error.rs` & `src/theme.rs` per `.phased/interfaces/phase-37.md` §1.1:
     - Box `RbError::RonParse`'s `source` field as `Box<ron::error::SpannedError>` (matching `RbError::TomlParse`) and preserve `Display` and `Error::source()`.
     - Update `default_theme` and `load_theme_file` in `src/theme.rs` to construct `RbError::RonParse` with `source: Box::new(source)`.
  3. `tests/ci_parity.rs` per `.phased/interfaces/phase-37.md` §1.2:
     - Extend `ci_parity_cargo_lock_excludes_flagged_rustsec_crates` to track `saw_toml` and `saw_ron`, asserting every `"toml"` package satisfies `is_semver_at_least(version, (1, 2, 0))` and every `"ron"` package satisfies `is_semver_at_least(version, (0, 12, 0))`.
     - Add `is_manifest_semver_at_least(spec: &str, min_stable: (u64, u64, u64)) -> bool` (supporting optional leading `^`/`>=`, 2-part `MAJOR.MINOR` normalized to patch `0`, and 3-part `MAJOR.MINOR.PATCH`) and test it alongside `Cargo.toml`'s `toml >= (1, 2, 0)` and `ron >= (0, 12, 0)` requirements in `ci_parity_cargo_toml_requires_modern_toml_and_ron`.

Must still work:
  - All TOML and RON serialization/deserialization paths across `src/storage.rs`, `src/export.rs`, `src/adapter.rs`, `src/model.rs`, `src/theme.rs`, `tests/e2e.rs`, and `tests/regression.rs`; existing `RbError` size check (`< 128` bytes); and all existing `tests/ci_parity.rs` checks (including `serde`/`serde_json`/`ratatui`/`crossterm`/`lru`/`paste` guards and `Cargo.toml` metadata checks).

Drops: none

Tests:
  - `ron_parse_error_preserves_display_and_source` (`src/error.rs`): parse invalid RON input via `ron::from_str` -> wrapped `RbError::RonParse { path, source: Box::new(err) }` formats `"RON parse error in sample.ron:"` and returns `Error::source().is_some()`.
  - `rb_error_size_is_below_clippy_large_err_threshold` (`src/error.rs`): asserts `std::mem::size_of::<RbError>() < 128`.
  - `ci_parity_cargo_lock_excludes_flagged_rustsec_crates` (`tests/ci_parity.rs`): reads `Cargo.lock` -> verifies `toml >= 1.2.0` (with `+spec-*` build metadata), `ron >= 0.12.0`, and all prior RustSec/yanked-crate floors.
  - `ci_parity_cargo_toml_requires_modern_toml_and_ron` (`tests/ci_parity.rs`): verifies `Cargo.toml` requires `toml >= (1, 2, 0)` and `ron >= (0, 12, 0)`, and exercises `is_manifest_semver_at_least` with 2-part (`"1.2"`, `"^0.12"`), 3-part (`">= 1.2.3"`), too-low (`"0.8"`, `"1.1"`), and pre-release (`"1.2.0-rc.1"`) specs.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo test --workspace --locked && grep -qE '^toml[[:space:]]*=[[:space:]]*"1\.2"' Cargo.toml && grep -qE '^ron[[:space:]]*=[[:space:]]*"0\.12"' Cargo.toml && grep -qE 'source:[[:space:]]*Box<ron::error::SpannedError>' src/error.rs && grep -qE 'fn ron_parse_error_preserves_display_and_source\b' src/error.rs && grep -qE 'fn ci_parity_cargo_toml_requires_modern_toml_and_ron\b' tests/ci_parity.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 37B: Align External Editor Resolution (`$VISUAL` -> `$EDITOR` -> `nano`) & Remove Banned Editor Test Reference

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 37B: Update TUI external editor resolution in `src/tui/terminal.rs` to `$VISUAL` -> `$EDITOR` -> `nano`, update status text in `src/tui/app/actions.rs` and comment in `src/tui/app/mod.rs`, and remove the banned `nvim` test reference per `editor-policy.md`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/terminal.rs
  - src/tui/app/actions.rs
  - src/tui/app/mod.rs
READ_ONLY_REFS:
  - .phased/interfaces/phase-37.md (§2.1, §2.2, §4.3)
  - src/tui/terminal.rs:99-226,624-696 (parse_editor_command, suspend_for_editor, editor parsing tests)
  - src/tui/app/actions.rs:1028-1039 (KeyCode::Char('v') handler)
  - src/tui/app/mod.rs:435-476,633-648 (v-key editor queueing tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including Cargo.toml, README.md, docs/*, .rocket/*, tests/*, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not introduce `unsafe` code (including unsafe process env mutations); do not address parked backlog item `BUG-0090` (missing `nano` executable fallback); do not reference `vi`, `vim`, or `nvim` anywhere in code, comments, or tests.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Resolve the TUI external Markdown editor in strict `$VISUAL` -> `$EDITOR` -> `nano` precedence with quote/escape-aware argument splitting, update TUI status messages to match, and eliminate the banned `nvim` test string from `src/tui/terminal.rs`.

Contract & Behavior:
  1. `src/tui/terminal.rs` per `.phased/interfaces/phase-37.md` §2.1 & §2.2:
     - Add module-private pure helper `fn resolve_editor_command(visual: Option<&str>, editor: Option<&str>) -> (String, Vec<String>)` implementing `$VISUAL` -> `$EDITOR` -> `nano` resolution where empty, whitespace-only, empty-quoted, or unclosed-quote values fall through to the next candidate in order.
     - Keep `parse_editor_command(editor_value: Option<&str>) -> (String, Vec<String>)` delegating to `resolve_editor_command(None, editor_value)`.
     - Update `suspend_for_editor` to read `std::env::var("VISUAL").ok()` and `std::env::var("EDITOR").ok()` and pass both to `resolve_editor_command`, preserving existing terminal teardown/restore and error handling.
     - Replace the `"  nvim   -u  NONE  "` test case in `parse_editor_command_splits_args_and_falls_back_to_nano` with an approved editor fixture (`"  micro   -softwrap  true  "` -> `("micro", vec!["-softwrap", "true"])`).
  2. `src/tui/app/actions.rs` & `src/tui/app/mod.rs` per `.phased/interfaces/phase-37.md` §2.2:
     - Update the `KeyCode::Char('v')` status messages in `src/tui/app/actions.rs` to `format!("Opening {name} in external editor...")` and `"No component selected to open in external editor".to_string()`.
     - Update the `$EDITOR`-only test comment at `src/tui/app/mod.rs:639` to reference the external editor (`$VISUAL`/`$EDITOR`).

Must still work:
  - Quoted editor paths with spaces, escaped quotes/backslashes, `process_pending_editor_with` autosave/reload/symlink-guard flow, `app_v_key_queues_editor_and_reloads_markdown_from_disk`, and `tests/regression.rs` editor reload tests.

Drops: none

Tests:
  - `resolve_editor_command_prefers_visual_then_editor_then_nano` (`src/tui/terminal.rs`): tests `(Some("micro -softwrap true"), Some("nano -w"))` -> `micro`; `(Some(""), Some("scriptui"))` and `(Some("   \t "), Some("nano -w"))` and `(Some("\"/unclosed"), Some("micro"))` -> `$EDITOR` value; `(Some("  "), Some(""))` and `(None, None)` -> `("nano", vec![])`; and quoted paths with spaces in `$VISUAL`.
  - `parse_editor_command_splits_args_and_falls_back_to_nano` (`src/tui/terminal.rs`): verifies `"code --wait"`, `"  micro   -softwrap  true  "`, `None`, `Some("")`, and `Some("   \t\n ")` with zero `vi`/`vim`/`nvim` literals.
  - `app_v_key_queues_editor_and_reloads_markdown_from_disk` (`src/tui/app/mod.rs`): verifies `v` queues `pending_editor_component`, sets `"Opening ... in external editor..."` status message, and reloads Markdown from disk.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn resolve_editor_command\b' src/tui/terminal.rs && grep -qE 'std::env::var\("VISUAL"\)' src/tui/terminal.rs && grep -qE 'fn resolve_editor_command_prefers_visual_then_editor_then_nano\b' src/tui/terminal.rs && ! grep -qiE '\b(n?vim|vi)\b' src/tui/terminal.rs src/tui/app/actions.rs src/tui/app/mod.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 37C: Automate `CHANGELOG.md` Release Notes in `release.yml`, Switch `ci.yml` to `main`, & Lock Parity Tests

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 37C: Automate POSIX `awk` `CHANGELOG.md` release-body extraction into `body_path` in `.github/workflows/release.yml`, switch `.github/workflows/ci.yml` push triggers to `main`, and add structural + live extractor parity tests in `tests/ci_parity.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/release.yml
  - .github/workflows/ci.yml
  - tests/ci_parity.rs
READ_ONLY_REFS:
  - .phased/interfaces/phase-37.md (§3.1, §3.2, §3.3, §4.3)
  - .github/workflows/ci.yml:1-124 (triggers, permissions, jobs, pinned SHAs)
  - .github/workflows/release.yml:1-115 (build matrix, publish job, pinned SHAs)
  - CHANGELOG.md:1-43 (Keep a Changelog headings and bottom compare links)
  - tests/ci_parity.rs:14-364,2075-2299 (SHA/permissions/release/schedule helpers and tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including Cargo.toml, Cargo.lock, CHANGELOG.md, README.md, src/*, docs/*, scripts/*, .rocket/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not weaken any existing SHA-pinning, `permissions: contents: read`, OS matrix, schedule cron, or `assert_release_workflow_invariants` synthetic tests; do not introduce Python or GNU-only `gawk` syntax.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Ensure tagged GitHub Releases automatically publish the matching `CHANGELOG.md` section via `softprops/action-gh-release` `body_path` (failing fast if missing or empty), switch CI push triggers to `main`, and verify both workflow structure and live POSIX `awk` extraction in `tests/ci_parity.rs`.

Contract & Behavior:
  1. `.github/workflows/ci.yml` per `.phased/interfaces/phase-37.md` §3.1:
     - Under `on.push.branches`, remove `- master` so only `- main` remains.
     - Preserve `on.pull_request:`, `on.workflow_dispatch:`, `on.schedule: - cron: "37 11 * * 1"`, top-level `permissions: contents: read`, all 3 jobs, and all 40-char pinned SHAs.
  2. `.github/workflows/release.yml` per `.phased/interfaces/phase-37.md` §3.2:
     - In `publish:`, add `actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2` before `Download build artifacts` so `CHANGELOG.md` is checked out on the `publish` runner.
     - Add a `shell: bash` step named `Extract release notes from CHANGELOG.md` before `Publish GitHub Release` that strips leading `v` from `GITHUB_REF_NAME`, uses strictly POSIX `awk` (CRLF-safe via `sub(/\r$/, "")`, literal `substr`/`index` prefix match on `## [<VERSION>]` with no unescaped regex interpolation so `.` matches literally and `0.1.0` ignores `0.1.0-rc.1`, stopping before the next `## [` heading or `^\[[^]]+\]:` link-reference definition, trimming leading/trailing blank lines), writes `${RUNNER_TEMP}/release-notes.md`, and exits non-zero if `CHANGELOG.md` is missing, the heading is absent, or the extracted body has no non-whitespace content.
     - Pass `body_path: ${{ runner.temp }}/release-notes.md` alongside `files: dist/*` to `softprops/action-gh-release@da05d552573ad5aba039eaac05058a918a7bf631 # v2.2.2` (without `generate_release_notes: true`).
  3. `tests/ci_parity.rs` per `.phased/interfaces/phase-37.md` §3.3:
     - Add `assert_ci_default_branch_is_main` (wired into `ci_parity_workflows_pin_shas_and_define_required_jobs`) plus synthetic tests rejecting `master` or missing `main`.
     - Add `assert_release_notes_workflow_invariants` (wired into `ci_parity_workflows_pin_shas_and_define_required_jobs` and `ci_parity_release_workflow_check_handles_crlf_line_endings`) plus synthetic negative tests (missing `actions/checkout` in `publish`, missing `body_path`, `generate_release_notes: true`, wrong step order).
     - Add `#[cfg(unix)]` test `ci_parity_release_changelog_extractor_matches_tags_and_rejects_missing` that parses and runs the real `Extract release notes from CHANGELOG.md` `run:` block via `bash` against the repository's `CHANGELOG.md` (`v<CARGO_PKG_VERSION>`, `v0.1.1`, `v0.1.0`) and synthetic fixtures (CRLF, `v0.1.0` vs `## [0.1.0-rc.1]`, missing version, empty section, bottom `[0.1.1]:` link exclusion).

Must still work:
  - Existing `assert_release_workflow_invariants` and its synthetic negative tests (`tests/ci_parity.rs:281-364`), `assert_all_uses_pinned_to_40_char_sha`, `assert_top_level_permissions_contents_read`, `assert_security_audit_workflow_invariants`, `assert_ci_schedule_cron_avoids_top_of_hour`, and `ci_parity_workflows_pin_verified_cache_and_download_artifact_shas`.

Drops: none

Tests:
  - `ci_parity_ci_default_branch_check_enforces_main_only` (`tests/ci_parity.rs`): verifies `assert_ci_default_branch_is_main` accepts `main`-only LF/CRLF `ci.yml` and panics when `master` is present or `main` is missing.
  - `ci_parity_release_notes_workflow_check_enforces_checkout_extract_and_body_path` (`tests/ci_parity.rs`): verifies `assert_release_notes_workflow_invariants` accepts real `release.yml` (LF + CRLF) and panics when `actions/checkout` is absent from `publish`, `body_path` is missing, `generate_release_notes` is set, or extract runs after publish.
  - `ci_parity_release_changelog_extractor_matches_tags_and_rejects_missing` (`tests/ci_parity.rs`, `#[cfg(unix)]`): executes the parsed `release.yml` extractor script via `bash` -> succeeds with non-empty body and no trailing `[x.y.z]:` links for `v<CARGO_PKG_VERSION>`, `v0.1.1`, `v0.1.0`, CRLF, and `v0.1.0` alongside `0.1.0-rc.1`; exits non-zero for missing tag `v9.9.9` and empty section `v0.0.1`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'body_path:[[:space:]]*\$\{\{[[:space:]]*runner\.temp[[:space:]]*\}\}/release-notes\.md' .github/workflows/release.yml && grep -qE 'fn assert_ci_default_branch_is_main\b' tests/ci_parity.rs && grep -qE 'fn assert_release_notes_workflow_invariants\b' tests/ci_parity.rs && grep -qE 'fn ci_parity_release_changelog_extractor_matches_tags_and_rejects_missing\b' tests/ci_parity.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 37D: Refactor `README.md` into Categorized `docs/` Guides, Tighten `Cargo.toml` Description & Update `.rocket/components/docs.toml`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 37D: Refactor `README.md` into a concise entry point with categorized `docs/` guides (`cli`, `tui`, `workspace-and-themes`, `adapters`), explicit operational steps and `$PATH` setup, `main` branch refs, factual `Cargo.toml` description, and updated `.rocket/components/docs.{toml,md}`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - README.md
  - docs/cli.md (NEW)
  - docs/tui.md (NEW)
  - docs/workspace-and-themes.md (NEW)
  - docs/adapters.md (NEW)
  - Cargo.toml
  - .rocket/components/docs.toml
  - .rocket/components/docs.md
READ_ONLY_REFS:
  - .phased/interfaces/phase-37.md (§4.1, §4.3)
  - README.md:1-369 (current content to categorize and tighten)
  - Cargo.toml:1-23 ([package] description, version 0.1.1, exclude)
  - .rocket/components/docs.toml:1-36 (docs component manifest)
  - .rocket/components/docs.md:1-10 (docs component markdown)
  - src/cli.rs:15-213 (exact CLI flags and subcommands)
  - src/tui/app/actions.rs:848-1091 (exact TUI keybinds)
  - src/tui/terminal.rs:99-226 ($VISUAL -> $EDITOR -> nano quote/escape-aware parsing)
  - src/model.rs:87-161 (exact Component/ProjectConfig #[serde(default)] schema)
  - src/theme.rs:15-63,105-186 (theme palette, search dirs, validation)
  - src/adapter.rs:15-103,454-517 (adapters.toml schema, timeout/cap, push/pull JSON)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including docs/codebase-audit-report.md, Rocket Factory.md, src/*, tests/*, CHANGELOG.md, Cargo.lock, .github/workflows/*, scripts/*, .rocket/project.toml, other .rocket/components/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not bump `[package] version` in `Cargo.toml` (`"0.1.1"`, reserved for `STEP 37E`) or change `[dependencies]` or `exclude` (must retain `"docs/**"`). Do not bump `v0.1.1` references in `README.md` (reserved for `STEP 37E`). Do not reference `vi`, `vim`, or `nvim` in any doc.

[PRE_GATE]
grep -qE '^toml[[:space:]]*=[[:space:]]*"1\.2"' Cargo.toml && grep -qE '^ron[[:space:]]*=[[:space:]]*"0\.12"' Cargo.toml && grep -qE 'fn resolve_editor_command\b' src/tui/terminal.rs && grep -qE 'body_path:' .github/workflows/release.yml

[MUTATION_SPEC]
Goal: Bring `README.md`, `docs/`, `Cargo.toml` description, and `.rocket/components/docs.{toml,md}` into compliance with `documentation-policy.md` and `editor-policy.md` while keeping `.rocket/` hierarchy and `cargo package` clean.

Contract & Behavior:
  1. `Cargo.toml` per `.phased/interfaces/phase-37.md` §4.1:
     - Update `[package] description` to `"Terminal UI and CLI workbench for planning application architectures in .rocket/ workspaces"`, keeping `version = "0.1.1"`, `readme = "README.md"`, `exclude` (including `"docs/**"`), `rust-version = "1.88"`, `[lints.rust]`, and all `[dependencies]` unchanged.
  2. `README.md` per `.phased/interfaces/phase-37.md` §4.1:
     - Keep `README.md` concise and factual (no marketing/gimmick copy; do not present default color palette as a headline feature).
     - Add a Git-browsable `## Documentation` index linking relative repository paths: `[CLI Reference](docs/cli.md)`, `[TUI Guide](docs/tui.md)`, `[Workspace Layout & Themes](docs/workspace-and-themes.md)`, `[External Adapters](docs/adapters.md)`, and `[Changelog](CHANGELOG.md)`.
     - Ensure every install, quick-start, verification, testing, and release-archive verification procedure states an explicit starting directory/context, states the expected end state and context transition between steps, uses strictly **one execution unit per fenced code block** (separate `git clone`, `cd` + `cargo install`, each `cargo` check command, `sha256sum -c`, and `tar -xzf`), includes concrete `$PATH` setup instructions for `~/.cargo/bin` (POSIX shell export/profile and Windows PowerShell), uses `main` (zero `master` references), notes that tagged releases publish notes from `CHANGELOG.md`, and preserves `v0.1.1` tags until `STEP 37E`.
  3. Categorized guides `(NEW)` per `.phased/interfaces/phase-37.md` §4.1:
     - `docs/cli.md`: accurate global flags, all subcommands (`init`, `audit`, `export`, `push`, `pull`, `component add|edit|remove`, `connect add|remove`), and environment variables (`RKTB_POLL_INTERVAL_SECS`, `VISUAL`, `EDITOR` with quote/escape-aware parsing and `nano` default).
     - `docs/tui.md`: 3-pane layout, navigation, focus-aware `+/-` scaling, CRUD/connect modals, `v` Markdown editing (`$VISUAL` -> `$EDITOR` -> `nano`), `s` Settings, `t` Theme switcher, `Ctrl+L`/`F5` refresh, sync/push keys, and `?` help.
     - `docs/workspace-and-themes.md`: `.rocket/` layout, accurate TOML schema matching `src/model.rs` (`id` required, remaining fields defaulted via `#[serde(default)]`, dual `parent_id` + `kind = "contains"` sub-component invariant, unique `[position]`), and RON theme directories/schema (palette described factually alongside customization).
     - `docs/adapters.md`: `adapters.toml` path/schema, `30s` timeout and `4 MiB` output cap (`src/adapter.rs:15-16`), `push`/`pull` stdin/stdout JSON schemas, valid task statuses, and reconciliation rules.
  4. `.rocket/components/docs.toml` & `.rocket/components/docs.md` per `.phased/interfaces/phase-37.md` §4.1:
     - Preserve the `rocket-bench` sub-component hierarchy invariant (`docs` remains a standalone top-level component with no `parent_id`, no `contains` edge, unique `[position] col = 2, row = 2`, and existing `[[features]]` retained; existing parent/child sub-components untouched).
     - Register `"docs/cli.md"`, `"docs/tui.md"`, `"docs/workspace-and-themes.md"`, `"docs/adapters.md"`, and `"CHANGELOG.md"` in `.rocket/components/docs.toml` `files` and update `description` and `.rocket/components/docs.md` factually.

Must still work:
  - `ci_parity_cargo_metadata_and_release_docs_present`, `ci_parity_cargo_lock_excludes_flagged_rustsec_crates`, `ci_parity_cargo_toml_requires_patched_serde_and_serde_json`, `ci_parity_cargo_toml_requires_modern_toml_and_ron`, `cargo doc --no-deps --workspace --locked`, `cargo package --locked --allow-dirty`, and `rktb --path . audit --strict --fail-on-warnings` (`No audit findings.`, zero `[ERROR]` including `HierarchyDrift` and zero `[WARN]`).

Drops: none

Tests:
  - `ci_parity_cargo_metadata_and_release_docs_present` (`tests/ci_parity.rs`): verifies `Cargo.toml` metadata, `exclude` (including `docs/**`), and non-empty `README.md`/`LICENSE`.
  - `rktb --path . audit --strict --fail-on-warnings` (via `cargo run --quiet --locked -- --path . audit --strict --fail-on-warnings` + `test -f` checks in `POST_GATE`): verifies `.rocket/components/docs.toml` parses cleanly with zero `[ERROR]` (including `HierarchyDrift`) and zero `[WARN]` findings, and all 4 new `docs/*.md` files exist on disk.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo doc --no-deps --workspace --locked && cargo package --locked --allow-dirty && cargo run --quiet --locked -- --path . audit --strict --fail-on-warnings && test -f docs/cli.md && test -f docs/tui.md && test -f docs/workspace-and-themes.md && test -f docs/adapters.md && grep -qF '(docs/cli.md)' README.md && grep -qF '(docs/tui.md)' README.md && grep -qF '(docs/workspace-and-themes.md)' README.md && grep -qF '(docs/adapters.md)' README.md && grep -qF '(CHANGELOG.md)' README.md && grep -qF '"docs/adapters.md"' .rocket/components/docs.toml && grep -qF 'planning application architectures in .rocket/ workspaces' Cargo.toml && ! grep -qiE '\bmaster\b' README.md docs/cli.md docs/tui.md docs/workspace-and-themes.md docs/adapters.md && ! grep -qiE '\b(n?vim|vi)\b' README.md docs/cli.md docs/tui.md docs/workspace-and-themes.md docs/adapters.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 37E: Bump Crate Version & Release Docs to `0.1.2`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 37E: Bump `rocket-bench` version to `0.1.2` in `Cargo.toml` and `Cargo.lock`, prepend the `## [0.1.2] - 2026-12-28` section to `CHANGELOG.md`, and update `README.md` release tags from `v0.1.1` to `v0.1.2`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - Cargo.lock
  - CHANGELOG.md
  - README.md
READ_ONLY_REFS:
  - .phased/interfaces/phase-37.md (§3.3, §4.2, §4.3)
  - Cargo.toml:1-51 ([package] version and dependencies)
  - CHANGELOG.md:1-43 (Keep a Changelog format and compare links)
  - README.md:1-160 (Installation and Releases v0.1.1 references)
  - tests/e2e.rs:1485-1522 (e2e_binary_cli_subprocess_lifecycle_and_errors --version assertion)
  - tests/regression.rs:334-362 (regression_cli_auto_pull_defaults_false_and_version_flag_succeeds)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/*, tests/*, docs/*, .github/workflows/*, .rocket/*, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not alter `[package] description`, `[dependencies]` floors (`serde >= 1.0.230`, `serde_json >= 1.0.157`, `toml = "1.2"`, `ron = "0.12"`), `exclude`, resolved dependency versions in `Cargo.lock`, or existing `## [0.1.1]` / `## [0.1.0]` sections in `CHANGELOG.md`.

[PRE_GATE]
grep -qE '^toml[[:space:]]*=[[:space:]]*"1\.2"' Cargo.toml && grep -qE '^ron[[:space:]]*=[[:space:]]*"0\.12"' Cargo.toml && grep -qE 'fn resolve_editor_command\b' src/tui/terminal.rs && grep -qE 'body_path:' .github/workflows/release.yml && test -f docs/cli.md && test -f docs/tui.md && test -f docs/workspace-and-themes.md && test -f docs/adapters.md

[MUTATION_SPEC]
Goal: Cut patch release `0.1.2` across manifest, lockfile, changelog, and README so `rktb --version` outputs `0.1.2`, `release.yml`'s `CHANGELOG.md` extractor validates `v0.1.2` cleanly, and `cargo test --workspace --locked` and `cargo package --locked` pass.

Contract & Behavior:
  1. `Cargo.toml` & `Cargo.lock` per `.phased/interfaces/phase-37.md` §4.2:
     - Bump `[package] version` in `Cargo.toml` from `"0.1.1"` to `"0.1.2"`, preserving all other fields and dependencies.
     - Update only the `rocket-bench` `[[package]]` entry in `Cargo.lock` to `"0.1.2"` (e.g., via `cargo update -w` or `cargo check --workspace`) with zero unrelated dependency churn, verifying `cargo test --workspace --locked` and `cargo package --locked --allow-dirty` pass.
  2. `CHANGELOG.md` per `.phased/interfaces/phase-37.md` §4.2:
     - Prepend `## [0.1.2] - 2026-12-28` above `## [0.1.1] - 2026-12-14` following Keep a Changelog format (`### Added` / `### Changed` / `### Fixed` summarizing `toml 1.2` + `ron 0.12` + `RbError::RonParse` boxing + lockfile refresh, `$VISUAL` -> `$EDITOR` -> `nano` editor resolution, automated `CHANGELOG.md` release-body extraction in `.github/workflows/release.yml` + `main` branch cutover in `.github/workflows/ci.yml`, and categorized `docs/` guides + operational README refactor).
     - Prepend `[0.1.2]: https://github.com/TheInfoMoose/Rocket-Bench/compare/v0.1.1...v0.1.2` above `[0.1.1]: ...` at the bottom of `CHANGELOG.md`, leaving `## [0.1.1]` and `## [0.1.0]` intact.
  3. `README.md` per `.phased/interfaces/phase-37.md` §4.2:
     - Update every `v0.1.1` tag reference (install command, current release, archive verification) to `v0.1.2` with zero remaining `v0.1.1` references.

Must still work:
  - `rktb --version` prints `rktb 0.1.2`; `ci_parity_release_changelog_extractor_matches_tags_and_rejects_missing` dynamically extracts `v0.1.2` (`v<CARGO_PKG_VERSION>`) alongside `v0.1.1` and `v0.1.0` from `CHANGELOG.md`; all existing `tests/e2e.rs`, `tests/regression.rs`, and `tests/ci_parity.rs` tests, `cargo doc --no-deps --workspace --locked`, and `cargo package --locked --allow-dirty` pass cleanly.

Drops: none

Tests:
  - `e2e_binary_cli_subprocess_lifecycle_and_errors` (`tests/e2e.rs`) and `regression_cli_auto_pull_defaults_false_and_version_flag_succeeds` (`tests/regression.rs`): run compiled `rktb --version` -> stdout contains `rktb` and `0.1.2`.
  - `ci_parity_release_changelog_extractor_matches_tags_and_rejects_missing` (`tests/ci_parity.rs`): extracts `v0.1.2` from `CHANGELOG.md` using `.github/workflows/release.yml`'s POSIX `awk` step -> exits 0 with non-empty release body and zero trailing compare links.
  - `ci_parity_cargo_metadata_and_release_docs_present`, `ci_parity_cargo_lock_excludes_flagged_rustsec_crates`, `ci_parity_cargo_toml_requires_patched_serde_and_serde_json`, and `ci_parity_cargo_toml_requires_modern_toml_and_ron` (`tests/ci_parity.rs`): pass under `cargo test --workspace --locked`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo test --workspace --locked && cargo package --locked --allow-dirty && grep -qE '^version[[:space:]]*=[[:space:]]*"0\.1\.2"' Cargo.toml && grep -qF '## [0.1.2]' CHANGELOG.md && grep -qF 'v0.1.2' README.md && ! grep -qF 'v0.1.1' README.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 38 Step Blocks

### STEP 38A: Harden CLI Component CRUD (OOB Grid Auto-Expansion, Dangling `Contains` Pruning & Rollback Error Propagation)

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0096`, `BUG-0097`, `BUG-0098`

```text
[STEP_ID]
STEP 38A: Fix `resolve_add_grid_pos` out-of-bounds auto-expansion collision (`BUG-0096`), prune pre-existing dangling `Contains` edges in `ComponentCommand::Add` (`BUG-0098`), and propagate rollback failures in `ComponentCommand::{Add, Edit, Remove}` (`BUG-0097`) in `src/cli.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/cli.rs
READ_ONLY_REFS:
  - .phased/interfaces/phase-38.md (§1, §1.1, §1.2, §1.3, §5.1)
  - src/cli.rs:391-589 (resolve_add_grid_pos, ComponentCommand::Add)
  - src/cli.rs:670-802 (ComponentCommand::Edit, ComponentCommand::Remove)
  - src/cli.rs:865-968 (execute_connect_command Contains pruning & rollback RbError::Io pattern)
  - src/tui/app/actions.rs:730-759 (multi-file rollback error aggregation pattern)
  - src/error.rs:4-68 (RbError variants & < 128 byte size assertion)
  - src/audit.rs:160-278 (InvalidGrid, HierarchyDrift error rules)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/error.rs, src/storage.rs, src/audit.rs, src/tui/*, docs/*, scripts/*, .rocket/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not change existing CLI flag names, stdout success messages, or public `Cli` / `Command` / `ComponentCommand` signatures.
  - Do not add `#[allow(...)]` suppressions or ignore rollback `Result`s with `let _ = ...` in `ComponentCommand::{Add, Edit, Remove}`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Guarantee `rktb component add` never places a new component onto a cell occupied by a pre-existing out-of-bounds component or leaves stale `Contains` edges that trigger `HierarchyDrift`, and ensure `rktb component add|edit|remove` report rollback failures inside `RbError::Io` rather than silently discarding them.

Contract & Behavior:
  1. `resolve_add_grid_pos` (`src/cli.rs`) per `.phased/interfaces/phase-38.md` §1.1:
     - When `explicit_pos` is `None` and all in-bounds cells are occupied, iteratively increment `grid.rows` (`checked_add(1)` returning `RbError::Validation("grid row limit reached".into())` on overflow) until an unoccupied cell is found in the newly expanded row:
       - With `parent_pos == Some(p_pos)`: choose the unoccupied column in `old_rows` minimizing `(c.abs_diff(p_pos.col), c)` (preserving `p_pos.col.min(grid.cols - 1)` when free), continuing to the next row if every column in `old_rows` is occupied.
       - With `parent_pos == None`: choose the first unoccupied column `0..grid.cols` in `old_rows`, continuing to the next row if every column in `old_rows` is occupied.
     - Preserve exact explicit-position collision rejection and in-bounds placement ordering.
  2. `ComponentCommand::Add` (`src/cli.rs`) per `.phased/interfaces/phase-38.md` §1.2:
     - Prune pre-existing `EdgeKind::Contains` edges in `candidate_config.connections` targeting `id` from other parents when `parent == Some(pid)` (and deduplicate any pre-existing duplicate `(pid -> id, Contains)` edges so exactly one remains), or prune all pre-existing `EdgeKind::Contains` edges targeting `id` when `parent == None`.
     - Preserve all non-`Contains` connections intact; ensure `config_changed` persists the pruned `candidate_config`.
  3. `ComponentCommand::{Add, Edit, Remove}` (`src/cli.rs`) per `.phased/interfaces/phase-38.md` §1.3:
     - Remove all `let _ = ...` rollback discards across `Add`, `Edit`, and `Remove`, returning `RbError::Io` with the exact paths and `"(rollback failed: ...)"` message formats specified in §1.3 (aggregating multiple `Remove` rollback failures with `"; "`), while returning the original primary error when rollback succeeds.
     - Extract private closure-injected persistence helpers so both rollback-succeeds and rollback-fails branches are unit-tested portably on Linux, macOS, and Windows.

Must still work:
  - All existing CLI `component` and `connect` unit tests in `src/cli.rs:1692-2824`, E2E tests in `tests/e2e.rs`, and `tests/regression.rs` pass unchanged.
  - `audit_project` reports zero `InvalidGrid` and zero `HierarchyDrift` errors after `component add` under out-of-bounds occupancy or pre-existing dangling `Contains` edges.

Drops: none

Tests:
  - `cli_component_add_auto_expand_skips_oob_occupied_cells`: fill a `2x1` grid (`(0,0)`, `(1,0)`) and place pre-existing out-of-bounds components occupying `(0,1)` and `(1,1)` (plus `(0,2)` for parented/unparented variants) -> `resolve_add_grid_pos` and `execute_command(ComponentCommand::Add)` expand past fully occupied OOB rows, pick an unoccupied cell with `!occupied.contains(&pos)`, and handle `grid.rows == u16::MAX` with `RbError::Validation("grid row limit reached")`.
  - `cli_component_add_prunes_dangling_contains_edges`: seed `.rocket/project.toml` with dangling `Contains` edges targeting `"new_child"` (plus a non-`Contains` edge targeting `"new_child"`) -> `ComponentCommand::Add` without `--parent` strips all dangling `Contains` edges and keeps the non-`Contains` edge; `ComponentCommand::Add` with `--parent parent_b` strips stale `(parent_a -> new_child, Contains)` and duplicate `(parent_b -> new_child, Contains)` leaving exactly one `(parent_b -> new_child, Contains)` and zero `HierarchyDrift` findings in `audit_project`.
  - `cli_component_crud_propagates_rollback_failures`: exercise the private persistence helpers for `Add`, `Edit`, and all 3 `Remove` failure points (child detach failure, config save failure, delete component failure) with both succeeding rollback (returns original error) and failing rollback (returns `RbError::Io` containing both primary error and `"(rollback failed: ...)"`, including `"; "`-joined multi-rollback aggregation on `Remove`).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn cli_component_add_auto_expand_skips_oob_occupied_cells\b' src/cli.rs && grep -qE 'fn cli_component_add_prunes_dangling_contains_edges\b' src/cli.rs && grep -qE 'fn cli_component_crud_propagates_rollback_failures\b' src/cli.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 38B: Add Approved Default Editor Fallback Chain (`nano` -> `micro` -> `scriptui`) & Missing-Editor Error

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0090`

```text
[STEP_ID]
STEP 38B: Implement the `editor-policy.md`-compliant `nano` -> `micro` -> `scriptui` default fallback chain on `ErrorKind::NotFound` and actionable missing-editor error in `src/tui/terminal.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tui/terminal.rs
READ_ONLY_REFS:
  - .phased/interfaces/phase-38.md (§2, §2.1, §2.2, §5.1)
  - src/tui/terminal.rs:64-83 (restore_terminal)
  - src/tui/terminal.rs:99-238 (try_parse_editor_command, resolve_editor_command, parse_editor_command, suspend_for_editor)
  - src/tui/terminal.rs:239-289 (process_pending_editor_with)
  - src/tui/terminal.rs:635-753 (existing editor parsing & resolution tests)
  - src/error.rs:4-15 (RbError::Io)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including src/tui/app/*, src/tui/mod.rs, docs/*, tests/*, scripts/*, .rocket/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Strictly zero references to `vi`, `vim`, or `nvim` (in code, comments, strings, or tests) per permanent `editor-policy.md`.
  - No `unsafe` code (`Cargo.toml` sets `unsafe_code = "forbid"`) and no process-global `std::env::set_var` mutation in tests.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Ensure pressing `v` in the TUI when neither `$VISUAL` nor `$EDITOR` is validly set falls back across approved editors (`nano` -> `micro` -> `scriptui`) on `ErrorKind::NotFound` and returns an actionable error if none are installed, while never silently overriding an explicitly configured `$VISUAL`/`$EDITOR` binary.

Contract & Behavior:
  1. Constants & selection helpers (`src/tui/terminal.rs`) per `.phased/interfaces/phase-38.md` §2.1–§2.2:
     - Define `const DEFAULT_EDITOR_CANDIDATES: [&str; 3] = ["nano", "micro", "scriptui"];`.
     - Add private `EditorSelection` (`Configured { program, args }` vs `DefaultFallback`), `EditorExit` (`Success` vs `NonZero(String)`), and `select_editor(visual: Option<&str>, editor: Option<&str>) -> EditorSelection` using `try_parse_editor_command` in order `$VISUAL` -> `$EDITOR`.
     - Mark `resolve_editor_command(visual, editor) -> (String, Vec<String>)` with `#[cfg(test)]` (delegating to `select_editor`, avoiding `dead_code` under `-D warnings`) alongside `#[cfg(test)] fn parse_editor_command(...)`, preserving all existing test return values (`("nano".to_string(), Vec::new())` on default fallback).
  2. Portable execution helper & `suspend_for_editor` (`src/tui/terminal.rs`) per `.phased/interfaces/phase-38.md` §2.2:
     - Add `run_editor_with<F>(visual: Option<&str>, editor: Option<&str>, file_path: &Path, spawn: F) -> RbResult<()>` implementing exact §2.2 rules:
       - `Configured`: invokes `spawn` once; never falls back on `ErrorKind::NotFound`; formats non-zero exits as `"editor '{program}' exited with status {status}"`.
       - `DefaultFallback`: tries `"nano"`, then `"micro"`, then `"scriptui"` with empty args; advances ONLY on `io::ErrorKind::NotFound`; stops immediately on `Ok(EditorExit::Success)`, `Ok(EditorExit::NonZero(_))`, or any non-`NotFound` `io::Error` (e.g., `PermissionDenied`); if all 3 return `NotFound`, returns `RbError::Io` with `ErrorKind::NotFound` and message `"no default editor found (tried nano, micro, scriptui); install nano or set $VISUAL/$EDITOR"`.
     - Wire `suspend_for_editor` to call `run_editor_with` after `restore_terminal(terminal)?` and ALWAYS run `enable_raw_mode` + `EnterAlternateScreen` + `terminal.clear()` before returning `Err` from `run_editor_with`.

Must still work:
  - `resolve_editor_command_prefers_visual_then_editor_then_nano`, `parse_editor_command_*`, `process_pending_editor_*`, and `regression_tui_editor_handoff_sets_pending_and_reloads_updated_markdown` continue to pass unchanged.
  - Terminal raw-mode/alternate-screen restoration in `suspend_for_editor` remains unconditional on spawn failure and non-zero exit.

Drops: none

Tests:
  - `run_editor_with_falls_back_through_approved_defaults_on_not_found`: with `(None, None)` and invalid/blank `VISUAL`/`EDITOR`, inject `NotFound` for `nano` -> invokes `micro` and succeeds; inject `NotFound` for `nano` and `micro` -> invokes `scriptui` and succeeds; inject `NotFound` for all 3 -> returns `RbError::Io` with `ErrorKind::NotFound` and message containing `"no default editor found (tried nano, micro, scriptui)"`; inject `PermissionDenied` on `nano` or `NonZero` exit on `nano` -> stops immediately without trying `micro` or `scriptui`.
  - `run_editor_with_does_not_fallback_for_explicit_visual_or_editor`: with `VISUAL="my-editor --wait"` (and separately `EDITOR="custom-ed"`), inject `NotFound` -> invokes ONLY the configured program once (never tries `nano`, `micro`, or `scriptui`) and returns the `NotFound` `RbError::Io`; inject `NonZero("exit status: 1")` -> returns `RbError::Io` naming the configured program.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'DEFAULT_EDITOR_CANDIDATES' src/tui/terminal.rs && grep -qE 'fn run_editor_with_falls_back_through_approved_defaults_on_not_found\b' src/tui/terminal.rs && grep -qE 'fn run_editor_with_does_not_fallback_for_explicit_visual_or_editor\b' src/tui/terminal.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 38C: Fix CLI/Adapter/TUI Documentation Precision & Add `clap` Exit-Code-2 E2E Coverage

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0099`, `BUG-0100`, `BUG-0090`

```text
[STEP_ID]
STEP 38C: Document CLI exit code `2` and updated `EDITOR` fallback in `docs/cli.md` (`BUG-0099`), multi-adapter merge/dedup and unique-title linking in `docs/adapters.md` (`BUG-0100`), the `nano` -> `micro` -> `scriptui` fallback chain in `docs/tui.md` (`BUG-0090`), and verify `clap` exit code `2` vs runtime exit code `1` in `tests/e2e.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - docs/cli.md
  - docs/adapters.md
  - docs/tui.md
  - tests/e2e.rs
READ_ONLY_REFS:
  - .phased/interfaces/phase-38.md (§2.2, §3, §3.1, §3.2, §3.3, §3.4)
  - docs/cli.md:125-145 (Exit Codes & Environment Variables tables)
  - docs/adapters.md:110-118 (Task Statuses & Reconciliation Rules)
  - docs/tui.md:81-91 (External Markdown Editing)
  - src/main.rs:6-29 (Cli::parse exit 2 vs execute_command exit 1)
  - src/adapter.rs:160-234 (reconcile_status_batch multi-adapter dedup & unique-title linking)
  - src/tui/terminal.rs:189-245 (DEFAULT_EDITOR_CANDIDATES & run_editor_with)
  - tests/e2e.rs:1889-1980 (e2e_cli_binary_error_and_invalid_flag_exit_codes)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including README.md, CHANGELOG.md, docs/codebase-audit-report.md, docs/workspace-and-themes.md, src/*, tests/ci_parity.rs, .rocket/*, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Strictly zero references to `vi`, `vim`, or `nvim` in docs or tests per permanent `editor-policy.md`.
  - Use only reserved placeholder domains/users (`example.com`, `testuser`) in tests/examples.

[PRE_GATE]
grep -qE 'DEFAULT_EDITOR_CANDIDATES' src/tui/terminal.rs

[MUTATION_SPEC]
Goal: Align `docs/cli.md`, `docs/adapters.md`, and `docs/tui.md` with exact runtime behavior for CLI exit codes, adapter reconciliation, and default editor fallback, and prove `rktb`'s exit code `2` vs `1` contract via binary E2E tests.

Contract & Behavior:
  1. `docs/cli.md` per `.phased/interfaces/phase-38.md` §3.1:
     - Update `## Exit Codes` table to list `0`, `1` (runtime errors including post-parse `RbError::InvalidArgument`, I/O/validation/adapter errors, or failed `audit --strict`/`--fail-on-warnings`), and `2` (`clap` CLI argument parse errors: unknown flag, missing required option/subcommand, or invalid flag value syntax).
     - Update the `EDITOR` row in `## Environment Variables` to state that when neither `VISUAL` nor `EDITOR` resolves to a valid command, Rocket Bench tries `nano`, then `micro`, then `scriptui` in order on `NotFound` (reporting an actionable error if none are installed; explicitly configured `VISUAL`/`EDITOR` commands never fall back).
  2. `docs/adapters.md` per `.phased/interfaces/phase-38.md` §3.2:
     - Update `## Task Statuses & Reconciliation Rules` to state that responses across all active adapters are merged per component ID (ignoring unknown component IDs) and deduplicated by `external_id` (later entries overwrite earlier ones), only components returned by at least one adapter have `external_tasks` replaced (omitted components keep existing tasks), and unlinked features (without `external_id`) link by exact `title` only when the title match is unique (ambiguous duplicate task titles are skipped).
  3. `docs/tui.md` per `.phased/interfaces/phase-38.md` §3.3:
     - Update `## External Markdown Editing (\`v\`)` item 3 to document the `nano` -> `micro` -> `scriptui` fallback chain on `NotFound` (default fallback only; explicitly configured commands never fall back) and the actionable status-bar error if none are installed.
  4. `tests/e2e.rs` per `.phased/interfaces/phase-38.md` §3.4:
     - Tighten `e2e_cli_binary_error_and_invalid_flag_exit_codes` to assert `output.status.code() == Some(1)` for runtime error cases.
     - Add test `e2e_cli_clap_parse_errors_exit_with_code_2` invoking `CARGO_BIN_EXE_rktb` with `clap` parse errors (unknown flag `--no-such-flag`, invalid enum value `export --format invalid`, missing required option `component add --name "Missing Id"`) and asserting `output.status.code() == Some(2)` with non-empty stderr mentioning `"error:"` or `"Usage:"`.

Must still work:
  - All existing tests in `tests/e2e.rs`, `tests/ci_parity.rs`, and `tests/regression.rs` pass unchanged.
  - All links and headings across `docs/cli.md`, `docs/adapters.md`, and `docs/tui.md` remain valid and consistent with `README.md`.

Drops: none

Tests:
  - `e2e_cli_binary_error_and_invalid_flag_exit_codes`: runs compiled `rktb` binary on all 7 runtime error cases -> each exits specifically with `Some(1)` and writes `"error:"` to stderr.
  - `e2e_cli_clap_parse_errors_exit_with_code_2`: runs compiled `rktb` binary on `--no-such-flag`, `export --format invalid`, and `component add --name "Missing Id"` -> each exits specifically with `Some(2)` and writes `clap` error/usage diagnostics to stderr.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qF '| `2` |' docs/cli.md && grep -qF 'micro' docs/cli.md && grep -qF 'scriptui' docs/tui.md && grep -qiF 'deduplicated' docs/adapters.md && grep -qiF 'ambiguous' docs/adapters.md && grep -qE 'fn e2e_cli_clap_parse_errors_exit_with_code_2\b' tests/e2e.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 38D: Update `CHANGELOG.md` (`0.1.2`) Release Notes & Add Banned-Editor Guard in `tests/ci_parity.rs`

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0090`, `BUG-0096`, `BUG-0097`, `BUG-0098`, `BUG-0099`, `BUG-0100`

```text
[STEP_ID]
STEP 38D: Roll Phase 38 fixes into the unreleased `## [0.1.2]` section of `CHANGELOG.md` and add a cross-platform `editor-policy.md` banned-editor parity test in `tests/ci_parity.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - CHANGELOG.md
  - tests/ci_parity.rs
READ_ONLY_REFS:
  - .phased/interfaces/phase-38.md (§4, §4.1, §4.2, §5.1)
  - CHANGELOG.md:1-62 (existing 0.1.2, 0.1.1, 0.1.0 sections and compare links)
  - Cargo.toml:1-24 (version 0.1.2 metadata)
  - .github/workflows/release.yml:115-206 (POSIX awk release-notes extractor)
  - tests/ci_parity.rs:2950-3081 (ci_parity_release_changelog_extractor_matches_tags_and_rejects_missing)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES, including Cargo.toml, Cargo.lock, README.md, src/*, docs/*, .github/*, .rocket/*, scripts/*, and STEPPED_IMPLEMENTATION_PLAN.md.
  - Do not bump the crate version past `0.1.2` or alter existing `## [0.1.1]` / `## [0.1.0]` sections or compare links in `CHANGELOG.md`.
  - Do not place raw banned editor word literals in `tests/ci_parity.rs`; build banned test tokens via `concat!` so source scans stay clean.

[PRE_GATE]
grep -qE 'fn cli_component_crud_propagates_rollback_failures\b' src/cli.rs && grep -qE 'DEFAULT_EDITOR_CANDIDATES' src/tui/terminal.rs && grep -qE 'fn e2e_cli_clap_parse_errors_exit_with_code_2\b' tests/e2e.rs

[MUTATION_SPEC]
Goal: Make the unreleased `## [0.1.2]` `CHANGELOG.md` section accurately describe all Phase 37 + Phase 38 changes for `.github/workflows/release.yml` release-notes extraction, and lock in an automated CI parity test preventing banned editor regressions across `src/`, workflows, and user-facing docs.

Contract & Behavior:
  1. `CHANGELOG.md` per `.phased/interfaces/phase-38.md` §4.1:
     - Update the `## [0.1.2]` heading date to `2026-12-29` (`## [0.1.2] - 2026-12-29`), retaining all Phase 37 entries.
     - Update the external Markdown editor bullet under `### Changed` to reflect the `$VISUAL` -> `$EDITOR` -> `nano` -> `micro` -> `scriptui` default fallback chain on `NotFound` and actionable missing-editor error.
     - Add `### Fixed` bullets covering CLI `component add` OOB grid auto-expansion + dangling `Contains` edge pruning, CLI `component add`/`edit`/`remove` rollback error propagation via `RbError::Io`, and documentation accuracy for CLI exit code `2` (`docs/cli.md`) and multi-adapter `external_id` merge/dedup + unique-title feature linking (`docs/adapters.md`).
     - Keep `[0.1.2]: https://github.com/TheInfoMoose/Rocket-Bench/compare/v0.1.1...v0.1.2` and POSIX `awk` extractor compatibility intact.
  2. `tests/ci_parity.rs` per `.phased/interfaces/phase-38.md` §4.2:
     - Add test `ci_parity_no_banned_editor_references_in_src_workflows_or_user_docs` that recursively collects all `.rs` files under `src/`, `README.md`, `CHANGELOG.md`, `.github/workflows/*.yml`, and all `docs/*.md` files except historical `docs/codebase-audit-report.md`, and fails if any file contains a standalone case-insensitive word token matching any of the 3 banned editor names (constructed with `concat!`).
     - Include an inline self-check in that test confirming the word-boundary scanner detects standalone banned tokens (e.g., inside quotes or whitespace) while ignoring ordinary English/Rust words containing those substrings (`via`, `view`, `visible`, `environment`, `provide`).

Must still work:
  - `ci_parity_release_changelog_extractor_matches_tags_and_rejects_missing` extracts `v0.1.2`, `v0.1.1`, and `v0.1.0` cleanly via `.github/workflows/release.yml`'s POSIX `awk` script.
  - `cargo test --workspace --locked`, `cargo doc --no-deps --workspace --locked`, `cargo package --locked --allow-dirty`, and `rktb --path . audit --strict --fail-on-warnings` all exit `0`.

Drops: none

Tests:
  - `ci_parity_no_banned_editor_references_in_src_workflows_or_user_docs`: verifies word-boundary scanner positive/negative cases and scans all `src/**/*.rs`, `README.md`, `CHANGELOG.md`, `.github/workflows/*.yml`, and user-facing `docs/*.md` (excluding `docs/codebase-audit-report.md`) -> exits with zero banned-editor violations.
  - `ci_parity_release_changelog_extractor_matches_tags_and_rejects_missing`: executes `.github/workflows/release.yml`'s extractor against updated `CHANGELOG.md` for `v0.1.2`, `v0.1.1`, and `v0.1.0` -> exits `0` with non-empty trimmed bodies and zero compare-link leakage.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo test --workspace --locked && cargo doc --no-deps --workspace --locked && cargo package --locked --allow-dirty && cargo run --quiet --locked -- --path . audit --strict --fail-on-warnings && grep -qF '## [0.1.2] - 2026-12-29' CHANGELOG.md && grep -qF 'scriptui' CHANGELOG.md && grep -qE 'fn ci_parity_no_banned_editor_references_in_src_workflows_or_user_docs\b' tests/ci_parity.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```
