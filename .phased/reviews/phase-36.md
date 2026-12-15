# Phase 36 review

- **Range:** `867d0807fb4fd6361ed4d9a68313f56b8ee5135f..4ffe60e12cf50cc7a4a90987b449c53afd7fa276`

## Independent pass

### What was traced
- Read full diffs (`867d0807..4ffe60e1`) for all changed non-tracker/non-plan files: `.github/workflows/ci.yml`, `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `README.md`, and `tests/ci_parity.rs`.
- Verified workspace static gates and test suite cleanly pass with `--locked`: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` (209 unit, 24 `ci_parity`, 22 `e2e`, 11 `regression`), `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace --locked`, and `cargo package --list --locked`.
- Verified `rktb --version` outputs `rktb 0.1.1`, MSRV compatibility (`serde` / `serde_core` / `serde_derive` `1.0.230` and `serde_json` `1.0.157` all declare `rust_version = "1.71"` vs crate `rust-version = "1.88"`), zero stale `0.1.0` references in `README.md`, zero loosened/deleted test assertions, and zero sensitive data in changed files.
- Verified `Cargo.lock` contains no duplicate older versions of `serde`, `serde_core`, `serde_derive`, or `serde_json`, and `.github/workflows/ci.yml` keeps all existing jobs, OS matrix entries, pinned action SHAs, and permissions intact while moving the weekly cron to `37 11 * * 1`.

### Findings

1. **`tests/ci_parity.rs:2197,2200,2221` — `assert_ci_schedule_cron_avoids_top_of_hour` YAML/cron parser edge cases** (`test defect`)
   - **Trigger:**
     - (a) A multi-entry `on.schedule` block where a subsequent entry uses multiple spaces after `-` (`-   cron: "0 6 * * 1"`) or a split-line YAML sequence item (`-\n  cron: "0 6 * * 1"`).
     - (b) A malformed minute field with a leading `+` sign (e.g., `"+37 11 * * 1"`), because `fields[0].parse::<u8>()` accepts a leading `+` unlike `is_semver_at_least` (line 699), which enforces ASCII digits only.
     - (c) Valid YAML with sequence items at the same indentation as `schedule:` (`indent == sched_indent`), which line 2197 closes immediately via `indent <= sched_indent`.
   - **Effect:** In (a) and (b), an invalid or top-of-hour schedule entry can pass the parity check silently; in (c), valid zero-extra-indent YAML causes a false failure. Does not affect the current `.github/workflows/ci.yml`, which has a single standard-indented `- cron: "37 11 * * 1"` entry.

### What was not checked
- Live `cargo audit --deny warnings` against the RustSec Advisory DB (`cargo-audit` is not installed locally and the sandbox has no network access to fetch the advisory DB).
- Live GitHub Actions execution across `ubuntu-latest`, `macos-latest`, and `windows-latest` (including observed Monday 11:37 UTC `macos-latest` runner queue latency).
- Full `cargo package --locked` archive build/verify and `v0.1.1` tag/release workflow execution (`git tag --list` currently contains only `v0.1.0`, so `README.md`'s `--tag v0.1.1` command and `CHANGELOG.md`'s `v0.1.0...v0.1.1` compare link depend on pushing tag `v0.1.1` after review).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step compliance (`STEP 36A`–`STEP 36C`)
- **`STEP 36A` (`TASK-0185`, `e2fe2f1`):** Met all contract requirements and scope lock (`Cargo.toml`, `Cargo.lock`, `tests/ci_parity.rs`). Upgraded `serde` / `serde_core` / `serde_derive` from yanked `1.0.229` to `1.0.230` and `serde_json` from `1.0.154` to `1.0.157`, kept `version = "0.1.0"` until `36C`, kept `rust-version = "1.88"` and `unsafe_code = "forbid"`, and added both lockfile and manifest floor assertions in `tests/ci_parity.rs`.
- **`STEP 36B` (`TASK-0186`, `87386ad`):** Met all contract requirements and scope lock (`.github/workflows/ci.yml`, `tests/ci_parity.rs`). Updated `on.schedule` cron from `"0 6 * * 1"` to `"37 11 * * 1"` while preserving `[ubuntu-latest, macos-latest, windows-latest]`, `fail-fast: false`, `permissions: contents: read`, and all pinned SHAs; wired `assert_ci_schedule_cron_avoids_top_of_hour` into `ci_parity_workflows_pin_shas_and_define_required_jobs` with synthetic negative/CRLF tests.
- **`STEP 36C` (`TASK-0187`, `cc71fd4`):** Met all contract requirements and scope lock (`Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `README.md`). Bumped `rocket-bench` to `0.1.1` across manifest/lockfile without dependency churn, prepended `## [0.1.1] - 2026-12-14` with compare anchor in `CHANGELOG.md` leaving `## [0.1.0]` intact, and updated all `v0.1.0` release references in `README.md` to `v0.1.1`.
- **`[USER] 36D` (operator release gate):** `origin/master` is already at `4ffe60e1`; `git tag --list` currently has only `v0.1.0`, so live CI green confirmation and `git tag -a v0.1.1 -m "Release v0.1.1" && git push origin v0.1.1` remain with the operator.
- **Unmet contracts / unrequested changes / validator misses:** None. Zero Phase 36 deferrals in `.phased/deferred/`. One pre-execution plan amendment (`a9cae60`, 2026-12-14) expanded unstarted `STEP 36A`/`36C` for `RUSTSEC-2026-0659` and yanked `serde` `1.0.229`; zero mid-phase execution amendments.

### Nebulous lifecycle stage check
- `neb stage --json`: `active_phase = "post_production"` (`3/3` items closed: `TASK-0185`, `TASK-0186`, `TASK-0187`; `0` pending in `post_production`).
- Plan header: `**Nebulous stage:** \`post_production\``.
- **Assessment:** Aligned. No lifecycle stage transition is completed or overdue (Phase 36 is a `post_production` security/CI patch release `v0.1.1`; 4 open `.rocket/` umbrella feature anchors `FEAT-0007`–`FEAT-0010` remain in `production` and 8 parked low-severity items `BUG-0082`–`BUG-0085`, `BUG-0090`, `BUG-0096`–`BUG-0098` remain in `backlog`).

### Rocket Bench hierarchy check
- `.rocket/` did not change in Phase 36.
- `cargo run --quiet --locked -- --path /srv/devshare/Rocket-Bench audit --strict` exited `0` with `No audit findings.` (zero `[ERROR]`, zero `[WARN] HierarchyDrift`).

### Independent finding origin assignment
1. **`tests/ci_parity.rs:2197,2200,2221` — `assert_ci_schedule_cron_avoids_top_of_hour` YAML/cron parser edge cases:** Origin = `coder` (contract specified scanning `on:` -> `schedule:` `- cron:` entries and parsing minute as `u8` in `1..=59`; literal `strip_prefix("- cron:")`, `indent <= sched_indent`, and `parse::<u8>()` without an ASCII-digit guard left narrow synthetic parser edge cases).

### Duplicate check (read-only)
- Checked all 302 items via `neb list --json`. Existing `backlog/docs` parser items (`BUG-0082`–`BUG-0085`) target `assert_security_audit_workflow_invariants`, not `assert_ci_schedule_cron_avoids_top_of_hour`. Finding #1 is not a duplicate.

## Finding Triage Cards

### Finding 1: `assert_ci_schedule_cron_avoids_top_of_hour` YAML/cron parser edge cases
- **Class:** `test defect`
- **Origin:** `coder`
- **Location:** `docs` (`tests/ci_parity.rs:2197,2200,2221`)
- **Impact:** `synthetic/test-only` — zero runtime impact and no effect on current `.github/workflows/ci.yml` (single standard-indented `- cron: "37 11 * * 1"` entry). Only reachable via multi-entry schedules with irregular YAML whitespace/split-line items, zero-extra-indent YAML sequences, or a `+`-prefixed minute field (`"+37"`).
- **Fix sketch:** Normalize `-` + whitespace + `cron:` (allowing `indent == sched_indent` for `-` items), require `fields[0].bytes().all(|b| b.is_ascii_digit())` before `parse::<u8>()`, and add 3 synthetic test cases (`tests/ci_parity.rs`, 1 file).
- **Recommended disposition:** `[drop]` — narrow synthetic-only parser nit on a single-entry cron check; does not justify a follow-up phase or extra backlog churn (`[backlog]` under `backlog/docs` is an optional alternative if you want to track it alongside `BUG-0082`–`BUG-0085`).

## Handoff

- **Verdict:** PASS (`STEP 36A`–`STEP 36C` / `TASK-0185`–`TASK-0187` all closed cleanly; zero regressions, zero deferrals, `rktb audit --strict` clean after `rktb pull`).
- **Active Nebulous stage:** `post_production` (no transition executed; `0` pending items in `post_production`; `8` low-severity items remain parked in `backlog`: `BUG-0082`–`BUG-0085`, `BUG-0090`, `BUG-0096`–`BUG-0098`).
- **Filed items (`next-phase`):** None.
- **Filed items (`backlog`):** None.
- **Deferred steps to re-split:** None.
- **User actions / decisions:**
  - Complete `[USER] 36D`: confirm live GitHub Actions `CI` green on `master` (including `Security Audit & Script Checks` and `Check (macos-latest)`), then push patch tag `v0.1.1` (`git tag -a v0.1.1 -m "Release v0.1.1" && git push origin v0.1.1`).
  - Decide whether the next phase stays in `post_production` (maintenance / backlog) or transitions back to `production` for a new minor/major feature cycle.
