# Phase 24 review

Range: `6a40695..25a9155`

## Independent pass

Changed code files in range: `tests/ci_parity.rs` (only code file modified).

### Findings

1. **`tests/ci_parity.rs:143-149`** (`test defect`)
   - **Trigger:** Moving `if: startsWith(github.ref, 'refs/tags/v')` (or `needs: build`) from the `publish:` job level down to a deeper-indented step key or `run:` body inside `publish:`.
   - **Effect:** `assert_release_workflow_invariants` checks `trimmed == ...` anywhere while `in_publish_job` is true without verifying 4-space job-key indentation, so the check would pass even if the `publish` job itself lacked the tag gate (causing it to run on `workflow_dispatch`).

2. **`tests/ci_parity.rs:254-299`** (`test defect`)
   - **Trigger:** Refactoring `assert_release_workflow_invariants` in a way that breaks the missing-`publish:` branch or causes either synthetic CRLF fixture to panic on an unrelated assertion.
   - **Effect:** Despite its name (`ci_parity_release_workflow_check_rejects_missing_or_reordered_publish_job`), the test only exercises reordered `publish:` before `build:` and `publish:` missing `needs: build` (not a missing `publish:` job), and `catch_unwind(...).is_err()` does not assert the panic message.

### What was traced

- Full diff of `tests/ci_parity.rs` against `6a40695` and full file context against `.github/workflows/release.yml`.
- Line-ending (`\n` and `\r\n`) handling in `assert_release_workflow_invariants`, `assert_all_uses_pinned_to_40_char_sha`, `assert_top_level_permissions_contents_read`, and `ci_parity_workflows_pin_shas_and_define_required_jobs`; grepped `tests/` for `\n` literals to check for sibling CRLF-sensitive checks (none found).
- Verified no sensitive data in the diff.
- Ran `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (all 220 tests pass: 185 unit, 5 `ci_parity`, 19 `e2e`, 11 `regression`).

### Not checked

- Execution on Windows (`#[cfg(not(unix))]` branch in `ci_parity_release_archive_packaging_and_sha256_verification`, unchanged in this phase).
- Live GitHub Actions workflow execution of `.github/workflows/release.yml`.

<!-- SEALED: Independent pass locked -->

## Contract pass

- **Step reviewed:** `STEP 24A` (`TASK-0147`, `Advances: BUG-0068`).
- **Scope lock:** Respected (`tests/ci_parity.rs` only; no forbidden paths modified).
- **Contract & Behavior / Must still work / Tests:** All items met. `assert_release_workflow_invariants` replaces `\n`-hardcoded `.find("\n  build:\n")` / `.find("\n  publish:\n")` with `.lines()` parsing, preserves all existing checks, and adds both specified CRLF tests.
- **Deferrals & Amendments:** None.
- **Finding origins:**
  - Finding 1 (`tests/ci_parity.rs:143-149`, filed as `BUG-0069`) — origin: `plan` (contract specified inspecting lines belonging to `publish:` without requiring 4-space job-key indentation).
  - Finding 2 (`tests/ci_parity.rs:254-299`, filed as `BUG-0070`) — origin: `plan` (step `Tests:` named the test `rejects_missing_or_reordered_publish_job` while specifying only reordered `publish:` and missing `needs: build` under `catch_unwind` without panic message assertions).
- **Advances ready to close:** `BUG-0068` (`ci_parity_workflows_pin_shas_and_define_required_jobs fails on Windows CRLF checkouts`, high).

## Handoff

- **Verdict:** PASS (0 regressions, 0 production defects; 2 low-severity test-helper polish items filed).
- **Pending items by priority:**
  - High: none (after closing `BUG-0068`).
  - Medium: `TASK-0136` (`[USER]` rebrand git remote / repo URLs).
  - Low: `BUG-0069` (restrict `publish:` `needs:`/`if:` checks to 4-space job keys), `BUG-0070` (add missing-`publish:` case and panic-message assertions), `BUG-0067` (parked `scripts/phased-step.sh`), `TASK-0137` (`[USER]` neb project/scope rename).
- **Deferred steps to re-split:** None.
- **Ready to close on approval:** `BUG-0068`.
- **Decisions for user:**
  - Confirm closing `BUG-0068` and committing `.phased/reviews/phase-24.md` + `.tracker/`.
  - Push to GitHub to run live `CI` (`windows-latest`) and `Release` workflows; decide whether to fix `BUG-0069`/`BUG-0070` or leave them parked as low-severity test polish.
