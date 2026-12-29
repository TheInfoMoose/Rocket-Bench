# Phase 37 review

Range: `9b3600aba1d857d5c062ac69772f50e38fd9cf72..40d55f1f9b14eea9ac1774903fb157b55aef63b7`

## Independent pass

### Traced scope
- Inspected full diffs for `Cargo.toml`, `Cargo.lock`, `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `src/error.rs`, `src/theme.rs`, `src/tui/app/actions.rs`, `src/tui/app/mod.rs`, `src/tui/terminal.rs`, `tests/ci_parity.rs`, `CHANGELOG.md`, `README.md`, and `docs/{adapters,cli,tui,workspace-and-themes}.md`.
- Verified `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` (211 unit + 28 `ci_parity` + 22 `e2e` + 11 `regression` = 272 passing), `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace --locked`, `cargo package --list --locked`, and offline `cargo audit --no-fetch --deny warnings` (122 crates, 0 advisories).
- Checked sensitive-data patterns across all changed non-lockfile diffs (0 matches) and sibling references for `$EDITOR`, `$VISUAL`, `vim`/`nvim`, and `master` across `src/`, `tests/`, `.github/`, `docs/`, and `README.md`.

### Findings

1. **`.github/workflows/ci.yml:3-6` and `README.md:28-32, 172` — CI push trigger & install branch cutover to `main` while active branch is still `master`** (`regression`)
   - **Trigger:** Pushing commits to the current local/remote default branch (`master`; `origin/HEAD -> origin/master`, no `main` branch exists yet), or running the documented `cargo install --git https://github.com/TheInfoMoose/Rocket-Bench.git --branch main --locked` command before the repository branch rename is executed.
   - **Effect:** GitHub Actions `CI` (`on.push.branches`) silently skips push runs on `master` (previously both `master` and `main` were listed at base), and the `README.md` `--branch main` install command fails until `master` is renamed to `main` on `origin`. (Similarly, `README.md:22-26, 146, 158-168` reference tag `v0.1.2`, which is not yet tagged; latest tag is `v0.1.1`.)

2. **`docs/cli.md:134-137` — Exit Codes table omits exit code `2` for `clap` CLI argument parse errors** (`new defect`)
   - **Trigger:** Invoking `rktb` with an unknown flag, invalid enum value, or missing required CLI flag (handled by `clap::Parser::parse()` at `src/main.rs:7`).
   - **Effect:** The binary exits with status `2`, contradicting `docs/cli.md:137`, which documents only `0` and `1` and attributes `invalid arguments` to exit code `1` (exit code `1` applies to runtime errors such as `RbError::InvalidArgument`, I/O/validation/adapter failures, and failed `audit --strict`/`--fail-on-warnings`).

3. **`docs/adapters.md:115-117` — Reconciliation rules omit multi-adapter task merge/dedup and unique-title linking constraint** (`new defect`)
   - **Trigger:** Pulling from multiple active adapters that return tasks for the same component, or pulling tasks where two tasks share the same `title` as an unlinked feature (`src/adapter.rs:160-226`).
   - **Effect:** `docs/adapters.md:116-117` states `external_tasks` is replaced with the returned `tasks` and features link on exact `title`, omitting that (a) multi-adapter responses are merged and deduplicated by `external_id` across adapters before replacing `external_tasks`, and (b) title-based feature linking requires a unique exact title match (ambiguous duplicate titles are not linked).

### Not checked
- Online `cargo audit` fetch (sandbox blocks network; ran `--no-fetch` against cached advisory DB).
- Live GitHub Actions runner execution of `.github/workflows/ci.yml` and `.github/workflows/release.yml` (verified locally with `mawk 1.3.4` via `tests/ci_parity.rs`).
- Live interactive TTY execution of `suspend_for_editor` with `$VISUAL`/`$EDITOR` environment variables (verified pure parser/resolver logic via unit tests).
- `.rocket/` component manifests (deferred to Contract pass).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step-by-step contract verification
- **`STEP 37A` (`3622182`, `TASK-0188` closed):** Met. Exact `ALLOWED_FILES` scope; `toml = "1.2"` (`1.2.3+spec-1.1.0`) and `ron = "0.12"` (`0.12.3`) upgraded with `RbError::RonParse` boxed (`size_of::<RbError>() < 128`), `ron_parse_error_preserves_display_and_source`, `saw_toml`/`saw_ron` lockfile assertions, and `is_manifest_semver_at_least` + `ci_parity_cargo_toml_requires_modern_toml_and_ron`.
- **`STEP 37B` (`81bf9c7`, `TASK-0189` closed):** Met. Exact `ALLOWED_FILES` scope; `resolve_editor_command` implements `$VISUAL` -> `$EDITOR` -> `nano` with quote/escape-aware parsing, neutral status text in `src/tui/app/actions.rs`, updated test comment in `src/tui/app/mod.rs`, and zero `vi`/`vim`/`nvim` references in `src/` or `tests/`.
- **`STEP 37C` (`35c53eb`, `TASK-0190` closed):** Met. Exact `ALLOWED_FILES` scope; `.github/workflows/ci.yml` push trigger narrowed to `main`, `.github/workflows/release.yml` adds SHA-pinned `actions/checkout`, POSIX `awk` `CHANGELOG.md` extractor (`sub(/\r$/, "")`, literal `## [<VERSION>]` match, link-ref stop, non-zero on missing/empty), and `body_path: ${{ runner.temp }}/release-notes.md` without `generate_release_notes`; `tests/ci_parity.rs` adds structural + live `bash` extractor parity tests.
- **`STEP 37D` (`7f1800b`, `TASK-0191` closed):** Met with 2 minor documentation precision defects (Findings #2 and #3). Exact `ALLOWED_FILES` scope; `Cargo.toml` description tightened, `README.md` refactored into a concise index with single-unit command blocks and `$PATH` setup, all 4 categorized `docs/*.md` guides created, and `.rocket/components/docs.{toml,md}` updated.
- **`STEP 37E` (`605b4d5`, `TASK-0192` closed):** Met. Exact `ALLOWED_FILES` scope; bumped `rocket-bench` to `0.1.2` in `Cargo.toml` and `Cargo.lock` (zero unrelated dependency churn), prepended `## [0.1.2] - 2026-12-28` and compare link to `CHANGELOG.md`, and updated all `v0.1.1` references in `README.md` to `v0.1.2`.
- **`[USER] 37F` (pending operator gate):** Explains Finding #1 — `master` -> `main` rename (local, GitHub default branch, `.tracker/project.toml`), live CI check on `main`, `v0.1.1`/`v0.1.0` GitHub Release backfills, and `v0.1.2` tag push are intentionally scheduled as host/GitHub operator actions after `STEP 37E`. Finding #1 is retained (never withdrawn because the plan asked for it) with origin `plan`.

### Deferrals, amendments & working tree
- **Deferrals:** None in Phase 37 (`.phased/deferred/` has no `37*` entries).
- **Amendments:** None (`.phased/amendments/` absent).
- **Uncommitted deliverables:** None (`git status --short` clean apart from this review file).

### Nebulous lifecycle stage check
- `neb --root /srv/devshare/Rocket-Bench stage --json`: `active_phase = "post_production"` (`8/8` items completed, `0` pending).
- Matches `STEPPED_IMPLEMENTATION_PLAN.md` (`**Nebulous stage:** post_production`) and `### Future phases` (`Stage transition: None in Phase 37`; next planned transition is `post_production -> production` when opening a `v0.2.0` feature cycle).
- 4 open `.rocket/` umbrella anchors (`FEAT-0007`–`FEAT-0010`) remain in `production`; 8 low-severity items (`BUG-0082`–`BUG-0085`, `BUG-0090`, `BUG-0096`–`BUG-0098`) remain parked in `backlog`. No stage transition proposed; no `Advances:` items to close (`TASK-0188`–`TASK-0192` already closed).

### Rocket Bench hierarchy check
- Executed `cargo run --quiet --locked -- --path . audit --strict --fail-on-warnings` -> exit `0`, stdout: `No audit findings.` (0 `[ERROR]`, 0 `[WARN]`, 0 `HierarchyDrift`).
- `docs` remains a standalone top-level component (`col = 2, row = 2`, no `parent_id`, no `contains` edge) and all 5 `rocket_bench` sub-components retain dual `parent_id` + `contains` parity.

### Origin mapping (Independent pass findings)
- **Finding #1** (`.github/workflows/ci.yml:3-6`, `README.md:28-32, 172`): origin `plan` (cutover scheduled for `[USER] 37F`).
- **Finding #2** (`docs/cli.md:134-137`): origin `coder`.
- **Finding #3** (`docs/adapters.md:115-117`): origin `coder`.

## Finding Triage Cards

### Card 1 — CI push trigger & README branch cutover to `main` ahead of `[USER] 37F` branch rename
- **Class:** `regression`
- **Origin:** `plan`
- **Location:** `docs` — `.github/workflows/ci.yml:3-6`, `README.md:28-32, 172`
- **Impact:** Runtime/CI cutover hazard — pushing commits to `master` before running `[USER] 37F` silently skips GitHub Actions `CI` (`on.push.branches` only lists `main`), and `README.md`'s `--branch main` install fails until `origin` renames `master` -> `main` (similarly `--tag v0.1.2` resolves once `v0.1.2` is tagged).
- **Fix sketch:** Execute `[USER] 37F` (`git branch -m master main && git push -u origin main`, switch GitHub default branch to `main`, delete `origin/master`, update `.tracker/project.toml`, tag `v0.1.2`) **before** pushing new commits to `master`. (Blast radius: 0 code files; operator git/GitHub cutover.)
- **Recommended disposition:** `[drop]` — already gated as `[USER] 37F`; no new `neb` code/doc bug needed as long as `[USER] 37F` executes next.

### Card 2 — `docs/cli.md` Exit Codes table omits exit code `2` for `clap` parse errors
- **Class:** `new defect`
- **Origin:** `coder`
- **Location:** `docs` — `docs/cli.md:134-137`
- **Impact:** Minor documentation inaccuracy — `rktb` exits `2` on CLI syntax/flag parse errors (`clap::Parser::parse()` in `src/main.rs:7`) and `1` on runtime errors (`RbError::InvalidArgument`, I/O/validation/adapter errors, or failed `audit --strict`/`--fail-on-warnings`).
- **Fix sketch:** Add a row for exit code `2` (CLI syntax / argument parsing error from `clap`) to `docs/cli.md` and clarify row `1` covers runtime argument/validation/I/O/adapter/audit errors. (Blast radius: 1 file, `docs/cli.md`.)
- **Recommended disposition:** `[backlog]` (`low` severity under `backlog/docs`) — non-blocking doc precision issue; does not affect runtime behavior or block `v0.1.2`.

### Card 3 — `docs/adapters.md` reconciliation rules omit multi-adapter merge/dedup and unique-title linking rule
- **Class:** `new defect`
- **Origin:** `coder`
- **Location:** `docs` — `docs/adapters.md:115-117`
- **Impact:** Minor documentation omission — adapter runtime behavior (`src/adapter.rs:160-226`) is correct, but `docs/adapters.md` omits that multi-adapter pulls merge/deduplicate tasks by `external_id` across adapters before replacing `external_tasks` and that title-based feature linking requires a unique exact title match.
- **Fix sketch:** Expand bullets 1–2 under `## Task Statuses & Reconciliation Rules` in `docs/adapters.md` to state cross-adapter `external_id` merge/dedup and unique exact `title` matching. (Blast radius: 1 file, `docs/adapters.md`.)
- **Recommended disposition:** `[backlog]` (`low` severity under `backlog/docs`) — pre-existing summary phrasing carried from the old `README.md`; non-blocking for `v0.1.2`.

## Handoff
- **Verdict:** PASS with minor findings (`STEP 37A`–`STEP 37E` met contracts; 272 tests, `fmt`, `clippy -D warnings`, `doc -D warnings`, offline `cargo audit`, and `rktb audit --strict --fail-on-warnings` clean).
- **Active Nebulous stage:** `post_production` (`8/8` completed, `0` pending; no stage transition executed).
- **Next-phase items filed:** None.
- **Backlog items filed (`backlog/docs`, `pending`, `low`):**
  - `BUG-0099`: `docs/cli.md` Exit Codes table omits exit code `2` for `clap` argument parse errors.
  - `BUG-0100`: `docs/adapters.md` omits multi-adapter `external_id` merge/dedup and unique-title linking constraint.
- **Deferred steps to re-split:** None.
- **`.rocket/` sync:** `rktb pull` completed (`8` components updated, `14` tasks synced, `5` features linked); `rktb audit --strict --fail-on-warnings` clean.
- **Operator actions (`[USER] 37F`):** GitHub `master` -> `main` cutover already completed by operator; remaining `[USER] 37F` items are syncing local branch to `main` (if not yet renamed locally), verifying live GitHub Actions `CI` on `main`, backfilling `v0.1.1`/`v0.1.0` GitHub Release notes from `CHANGELOG.md`, and tagging/pushing `v0.1.2`.
