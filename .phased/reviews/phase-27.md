# Phase 27 review

Range: `4a3186346e8dbc97822281fb62ef58113ba55386..06a3b3fc325b3df4723c68316f484128bec3eb06`

## Independent pass

Changed non-tracker files reviewed in full:
- `.github/workflows/ci.yml`
- `tests/ci_parity.rs`

Verification run:
- `cargo fmt --all -- --check`: pass
- `cargo clippy --workspace --all-targets -- -D warnings`: pass
- `cargo test --workspace`: pass (187 unit, 13 `ci_parity`, 19 `e2e`, 11 `regression`)
- Checked `cargo-audit` `0.23.0` release on crates.io, `cargo install --version <MAJOR.MINOR.PATCH>` exact-version semantics in Cargo docs, and `actions/cache@d4323d4df104b026c6a166049fb557cb5d0bedfc` (`v4.2.0`).

### Findings

1. **`tests/ci_parity.rs:911-931` (vs base `tests/ci_parity.rs:771-774`) — `regression` (`test defect`)**
   - **Trigger:** Add job-level `permissions:\n  checks: write` (or `permissions: write-all`) to a sibling job in `.github/workflows/ci.yml` such as `jobs.check` or `jobs.linux-git-build`.
   - **Effect:** At `<base>`, `ci_parity_security_audit_uses_cargo_audit_without_audit_check_action` asserted `!ci_content.contains("checks: write")` across the entire `ci.yml` file. In `HEAD`, that check was replaced by a job-level `permissions:` check gated behind `if !in_security_job { continue; }` (lines 911-927). Adding `checks: write` or `permissions: write-all` to any job other than `security-and-scripts` now silently passes all parity tests.

2. **`tests/ci_parity.rs:945-986, 1055-1060` — `test defect`**
   - **Trigger:** In `security-and-scripts`, omit `id: cache-cargo-audit` from the `actions/cache` step or misspell the step ID referenced by the install guard (`if: steps.wrong-id.outputs.cache-hit != 'true'`), or prefix the expression with a broken condition (`if: false && steps.cache-cargo-audit.outputs.cache-hit != 'true'`).
   - **Effect:** `assert_security_audit_workflow_invariants` never records the `actions/cache` step's `id:` and only tests `if_rest.contains("cache-hit != 'true'")` (line 982). A missing or mismatched step ID causes `steps.<id>.outputs.cache-hit` to evaluate to `""` in GitHub Actions so `cargo install` silently runs on every CI execution, yet the parity check still passes.

3. **`tests/ci_parity.rs:988-1023, 1080-1084` — `test defect`**
   - **Trigger:**
     - (a) Put `cargo audit --deny warnings` inside the same `if: steps.cache-cargo-audit.outputs.cache-hit != 'true'` multi-line `run: |` step as `cargo install cargo-audit`, or put `if: ... cache-hit != 'true'` on the `Security audit` step itself.
     - (b) Put `cargo audit --deny warnings` in a non-`run:` YAML line such as `- name: Run cargo audit --deny warnings` with `run: true` (or inside `run: echo cargo audit --deny warnings`).
   - **Effect:** Because line 991 falls back via `.unwrap_or(trimmed)` without tracking whether the parser is inside a `run:` command/block scalar, non-`run:` fields like `name:` satisfy `cmd.contains(...)`. Furthermore, lines 1021 and 1081 only require `audit_pos > install_pos` and never verify that the `cargo audit --deny warnings` step is unguarded (`current_step_cache_hit_guard.is_none()`), so a broken workflow that skips `cargo audit` on every cache hit passes the test.

4. **`tests/ci_parity.rs:957-976` — `test defect`**
   - **Trigger:** Define two `actions/cache` steps in `security-and-scripts`: one caching `path: ~/.cargo/bin/cargo-audit` with an unversioned/wrong `key:` and a second caching an unrelated `path:` with a `key:` containing `0.23.0`.
   - **Effect:** `cache_uses_line` keeps the first `actions/cache` step (`if cache_uses_line.is_none()`), while `cache_path_line` and `cache_key` overwrite independently across separate `in_cache_step` blocks rather than requiring a single `actions/cache` step to carry both the binary path and the versioned key.

5. **`tests/ci_parity.rs:260-262` — `test defect` (minor)**
   - **Trigger:** Any `ci_parity_security_audit_rejects_*` test case fails to panic.
   - **Effect:** The shared `assert_panics_with` helper still hardcodes `.expect_err("expected panic from assert_release_workflow_invariants")`, misreporting the helper name on failure.

### What was traced with no findings
- `.github/workflows/ci.yml`: verified `security-and-scripts` step order, pinned `actions/cache@d4323d4df104b026c6a166049fb557cb5d0bedfc` (`v4.2.0`), `id: cache-cargo-audit` matching `if: steps.cache-cargo-audit.outputs.cache-hit != 'true'`, `path: ~/.cargo/bin/cargo-audit`, exact `key` version `0.23.0` matching `cargo install cargo-audit --version 0.23.0 --locked`, and `cargo audit --deny warnings` remaining unguarded in its own step. No sensitive data introduced.
- `tests/ci_parity.rs:668-773, 819-824`: traced `is_semver_at_least` across stable, pre-release, build metadata (`+exp-2026`, `-rc.1+build.5`), and malformed inputs; `Cargo.lock` currently pins `lru` at `0.18.5`.

### Not checked
- Live GitHub Actions runner execution of `.github/workflows/ci.yml` (`actions/cache` save/restore on `ubuntu-latest`, `cargo install cargo-audit --version 0.23.0 --locked` build/install from crates.io, and live `cargo audit --deny warnings` against the RustSec advisory database).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step compliance
- **STEP 27A (`TASK-0155`, commit `357265d`, Advances: `BUG-0074`, `BUG-0076`):**
  - Scope lock respected (`.github/workflows/ci.yml`, `tests/ci_parity.rs`).
  - All `Contract & Behavior` items for `.github/workflows/ci.yml` met verbatim (`actions/cache@d4323d4df104b026c6a166049fb557cb5d0bedfc # v4.2.0`, `id: cache-cargo-audit`, `path: ~/.cargo/bin/cargo-audit`, `key: ${{ runner.os }}-${{ runner.arch }}-cargo-audit-0.23.0`, `if: steps.cache-cargo-audit.outputs.cache-hit != 'true'`, `cargo install cargo-audit --version 0.23.0 --locked`, `Swatinem/rust-cache` dropped from `security-and-scripts`).
  - All `Contract & Behavior` items for `tests/ci_parity.rs` met as specified, **except** replacing the whole-file `!ci_content.contains("checks: write")` assertion with a `security-and-scripts:`-only `permissions:` check dropped coverage for `checks: write` on sibling jobs (`check`, `linux-git-build`).
  - Validator let through the test-helper false-pass gaps in `assert_security_audit_workflow_invariants` (findings #2–#4) and the ungeneralized `assert_panics_with` message (finding #5).
- **STEP 27B (`TASK-0156`, commit `6172941`, Advances: `BUG-0075`):**
  - Scope lock respected (`tests/ci_parity.rs`).
  - All `Contract & Behavior`, `Must still work`, and `Tests` requirements met cleanly.
- **Unrequested changes / Deferrals / Amendments:** None. Both steps passed in 1 round with zero deferrals or amendments.

### Origin of independent findings
1. Finding #1 (`tests/ci_parity.rs:911-931`, sibling-job `permissions:` / `checks: write` coverage regression) — **origin: `plan`** (`STEP 27A` Contract 2(d) scoped job-level `permissions:` rejection only to `security-and-scripts:` without preserving whole-workflow rejection across sibling jobs). Filed as `BUG-0077` (`low`, `pending`).
2. Finding #2 (`tests/ci_parity.rs:945-986, 1055-1060`, cache step `id:` not correlated with `if:` guard) — **origin: `coder`** (also under-specified in `plan` Contract 2(f)). Filed in `BUG-0078` (`low`, `pending`).
3. Finding #3 (`tests/ci_parity.rs:988-1023, 1080-1084`, `.unwrap_or(trimmed)` non-`run:` line matching and unverified unguarded `cargo audit` step) — **origin: `coder`**. Filed in `BUG-0078` (`low`, `pending`).
4. Finding #4 (`tests/ci_parity.rs:957-976`, multiple `actions/cache` steps can mix `path:` and `key:` across steps) — **origin: `coder`**. Filed in `BUG-0078` (`low`, `pending`).
5. Finding #5 (`tests/ci_parity.rs:260-262`, stale `assert_panics_with` panic message naming `assert_release_workflow_invariants`) — **origin: `pre-existing`** (reused by `STEP 27A` coder). Noted in `BUG-0078` (`low`, `pending`).

### `Advances:` items ready to close (pending user `approved`)
- `BUG-0074` (`medium`): `.github/workflows/ci.yml` pins `cargo-audit` `0.23.0` and caches `~/.cargo/bin/cargo-audit` via SHA-pinned `actions/cache`.
- `BUG-0075` (`low`): `is_semver_at_least` enforces SemVer 2.0.0 pre-release precedence for `lru >= 0.18.2` with unit tests.
- `BUG-0076` (`low`): raw substring security-audit checks replaced with job-, comment-, and order-scoped structural checks (remaining helper edge gaps tracked in `BUG-0077`, `BUG-0078`).

## Handoff

- **Verdict:** PASS WITH FOLLOW-UPS (CI workflow and SemVer fix are clean; 2 low-severity test-parity follow-ups in `tests/ci_parity.rs`).
- **Pending items by priority:**
  - `low`: `BUG-0077` — restore job-level `permissions:` / `checks: write` rejection across all `ci.yml` jobs (not just `security-and-scripts`).
  - `low`: `BUG-0078` — harden `assert_security_audit_workflow_invariants` (correlate cache `id:` with `if:` guard, bind `path:`/`key:` to one cache step, restrict command matching to `run:` lines/blocks, assert `cargo audit` step is unguarded, generalize `assert_panics_with`).
- **Deferred steps to re-split:** None.
- **Ready to close on approval:** `BUG-0074`, `BUG-0075`, `BUG-0076`.
- **User decisions:**
  1. Confirm closing `BUG-0074`, `BUG-0075`, `BUG-0076`.
  2. Push Phase 27 to `TheInfoMoose/Rocket-Bench` for live GitHub Actions `CI` + `Release` verification now (recommended — `ci.yml` itself has no defects), or schedule a tiny polish phase for `BUG-0077` + `BUG-0078` first.
