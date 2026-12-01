# Phase 25 review

Range: `f83548e..d9389c3`

## Independent pass

No defects found.

### What was traced
- `scripts/phased-step.sh` (`fingerprint()`, lines 236-249):
  - Switched from line-oriented `git -c core.quotePath=false status --porcelain=v1` + `awk` to NUL-delimited `git status --porcelain=v1 -z --no-renames --untracked-files=all` with `while IFS= read -r -d '' entry` and `p="${entry:3}"`.
  - Verified directly that porcelain v1 without `-z` quotes paths containing spaces (`?? ".agents/my note.txt"`), causing `[[ -f "$p" ]]` to fail and emit `DELETED`, whereas `-z` emits unquoted `XY <path>\0`.
  - Verified that `--no-renames` with `-z` splits `git mv` on paths with spaces into separate `D  <old>\0` and `A  <new>\0` records rather than paired rename records.
  - Audited all callers of `fingerprint()` (`code_stamp`, `changed_since_snapshot`, `start`) and searched the repo for `porcelain` siblings (none found). Confirmed `${line%%  *}` and `${line#*  }` in `changed_since_snapshot()` preserve filenames containing single or consecutive spaces.
- `tests/ci_parity.rs` (`assert_release_workflow_invariants`, lines 143-156; `assert_panics_with`, lines 260-274; negative workflow tests, lines 276-359; `ci_parity_phased_step_fingerprint_handles_paths_with_spaces`, lines 539-666):
  - Confirmed `is_job_key` checks exactly 4 leading spaces followed by non-ASCII-whitespace, matching `.github/workflows/release.yml` job-level keys and rejecting 6+/8-space step-level `if:`/`needs:` keys.
  - Confirmed `assert_panics_with` tightens previously loose `catch_unwind().is_err()` checks to assert the exact failure message substring for reordered `publish:`, missing `publish:`, missing `needs: build`, and step-level `if:` gate.
  - Confirmed `ci_parity_phased_step_fingerprint_handles_paths_with_spaces` runs real `scripts/phased-step.sh start` and `check --no-gate` in a temp git repo, verifies an unquoted 64-char hex SHA-256 entry for `.agents/my note.txt`, verifies clean pass after `.gitignore` ignores `.agents/`, and verifies failure naming `.agents/my note.txt` when modified.
  - Checked for sensitive data: only reserved placeholders (`testuser`, `testuser@example.com`).
- Verification gates run on Linux:
  - `bash -n scripts/phased-step.sh`: exit 0
  - `cargo fmt --all -- --check`: exit 0
  - `cargo clippy --workspace --all-targets -- -D warnings`: exit 0
  - `cargo test --workspace`: exit 0 (185 unit + 7 `ci_parity` + 19 `e2e` + 11 `regression` = 222 passed, 0 failed)

### What was not checked
- macOS and Windows CI execution (`macos-latest`, `windows-latest`), including compilation of `tests/ci_parity.rs` under `#[cfg(not(target_os = "linux"))]` (verified statically that `Command` import is `#[cfg(unix)]` and still used in `ci_parity_release_archive_packaging_and_sha256_verification` on macOS).
- Filenames containing literal newline characters in `scripts/phased-step.sh` (pre-existing limitation of the line-oriented `${SNAP}/tree` format).
- UI layout (no UI files changed in this range).

<!-- SEALED: Independent pass locked -->

## Contract pass

- **STEP 25A** (`5673670`, `TASK-0148` closed; advances `BUG-0069`, `BUG-0070`): All `Contract & Behavior`, `Must still work`, and `Tests` items met within scope lock (`tests/ci_parity.rs`). `assert_release_workflow_invariants` enforces 4-space job-level indentation (`is_job_key`), and `assert_panics_with` verifies exact diagnostic panic messages for reordered `publish:`, missing `publish:`, missing `needs: build`, and step-level indented `if:`.
- **STEP 25B** (`08822ac`, `TASK-0149` closed; advances `BUG-0067`): All `Contract & Behavior`, `Must still work`, and `Tests` items met within scope lock (`scripts/phased-step.sh`, `tests/ci_parity.rs`). Note: the plan text referenced `.git/phased/snap/1A/tree`, while the script writes `.git/phased/steps/1A/tree` (`SNAP="${STATE}/steps/${STEP_ID}"`); the test correctly reads `.git/phased/steps/1A/tree`. `shellcheck` is not installed locally so `shellcheck -S error` was not run (`bash -n` exited 0).
- **Deferrals / Amendments:** None (0 deferrals, 0 amendments).
- **Unrequested changes / deviations:** None.
- **Independent findings origin:** None (zero independent findings).
- **New neb items filed:** None.

## Handoff

- **Verdict:** PASS (0 defects, 0 deferrals, 0 amendments).
- **Advances items ready to close (awaiting `approved`):**
  - `BUG-0069` (low, `rocket_factory`) — fixed in `5673670` (`STEP 25A`).
  - `BUG-0070` (low, `rocket_factory`) — fixed in `5673670` (`STEP 25A`).
  - `BUG-0067` (low, `scripts`) — fixed in `08822ac` (`STEP 25B`).
- **Remaining open neb items (all `[USER]` maintenance):**
  - `TASK-0136` (medium, `scripts`): update local `git remote origin` to `TheInfoMoose/Rocket-Bench.git`.
  - `TASK-0137` (low, `scripts`): rename `.tracker/` project and `rocket_factory` domain scopes to `Rocket-Bench`.
- **Deferred steps to re-split:** None.
- **Decisions / follow-ups for user:**
  - Restore `scripts/*` to `**Forbidden paths:**` in `STEPPED_IMPLEMENTATION_PLAN.md` in the next `phase-plan` (or maintenance) pass.
  - Complete `[USER]` actions (`TASK-0136`, `TASK-0137`), push to `TheInfoMoose/Rocket-Bench`, and verify live GitHub Actions `CI` (all 3 OS runners including `windows-latest`) and `Release` (`workflow_dispatch`) runs.
