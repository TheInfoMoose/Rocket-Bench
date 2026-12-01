# Phase 21 review

Range: `c51560e0425fb83565b816e58f254fce66cdd23a..0b3a42ffb65aa2321638b14dde1af859d08d7b0e`

## Independent pass

Changed code files reviewed in full:
- `.github/workflows/release.yml`
- `scripts/phased-step.sh`

### Findings

No defects found.

### What was traced

- `.github/workflows/release.yml`:
  - Traced job split from single matrix `release` job to `build` (least-privilege `contents: read` inherited from top-level) + `publish` (`needs: build`, `if: startsWith(github.ref, 'refs/tags/v')`, `permissions: contents: write`).
  - Verified `GITHUB_REF_NAME` slash sanitization (`/` -> `-`) parity between Unix (`bash` parameter expansion) and Windows (`pwsh` `-replace`), `dist/` staging, and checksum filename format (`cd dist` subshell on Unix so `.sha256` records bare `${ASSET}`, matching Windows `$hash  $asset` and `<base>`).
  - Verified artifact handoff (`actions/upload-artifact` per matrix target with `if-no-files-found: error` -> `actions/download-artifact` with `pattern: release-*`, `merge-multiple: true`, `path: dist` -> `softprops/action-gh-release` with `files: dist/*`).
  - Validated YAML syntax with `python3 -c "import yaml; yaml.safe_load(...)"`.
- `scripts/phased-step.sh`:
  - Traced `changed_since_snapshot()` against `fingerprint()`, `code_stamp()`, `start`, `defer`, `check`, and `commit`.
  - Verified column-1 vs column-2 `comm -3` parsing (`$'\t'*`, `${line%%  *}`, `${line#*  }`), including filenames with spaces, consecutive spaces, leading spaces, leading dashes, and backslashes.
  - Tested `git check-ignore -q -- "$p"` behavior in a temporary repo for tracked files matching `.gitignore` (not ignored), untracked ignored files (ignored), and files inside ignored directories (ignored).
  - Verified that pre-existing untracked files that become ignored mid-step are skipped only when still present on disk (`-f "$p"`) with unchanged SHA-256 (`!= DELETED` and hash match), while modified or deleted ignored files are still reported.
  - Verified syntax with `bash -n scripts/phased-step.sh`.
- Checked both diffs for sensitive data (none present).

### Not checked

- `shellcheck -S error scripts/phased-step.sh`: `shellcheck` is not installed in this environment.
- Live GitHub Actions execution of `.github/workflows/release.yml` (tag push / `workflow_dispatch`) and online verification of the pinned `actions/upload-artifact` (`v4.6.2`) and `actions/download-artifact` (`v4.1.8`) commit SHAs against upstream GitHub tags (offline sandbox).
- Untracked `docs/` directory in the working tree (not committed in `<base>..HEAD`).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step compliance

- **STEP 21A (`1c47e0b`, `TASK-0134`, `.github/workflows/release.yml`):** PASS.
  - All `Contract & Behavior` and `Must still work` requirements met: `build` matrix (read-only permissions, `dist/` staging, `actions/upload-artifact` pinned to 40-char SHA, `if-no-files-found: error`) → `publish` (`needs: build`, `if: startsWith(github.ref, 'refs/tags/v')`, `contents: write`, `actions/download-artifact` + `softprops/action-gh-release` pinned to 40-char SHAs); `/` -> `-` sanitization on both Unix `bash` and Windows `pwsh`; bare archive basename in `.sha256` files.
  - Scope lock respected; no unrequested changes, deferrals, or amendments.
- **STEP 21B (`ae21070`, `TASK-0135`, `scripts/phased-step.sh`):** PASS.
  - All `Contract & Behavior` and `Must still work` requirements met: `changed_since_snapshot()` skips snapshot-only entries only when `snap_hash != "DELETED"`, `-f "$p"`, `git check-ignore -q -- "$p"`, and current `sha256sum` matches `snap_hash`; modified or deleted ignored files and all fingerprint-only changes remain reported; `fingerprint()` does not pass `--ignored`.
  - Scope lock respected; no deferrals or amendments. Neon filed `BUG-0067` (low, `scripts`) as a pending side finding.

### Finding origins

No independent-pass findings to classify.

### Pending tracker items

- **Ready to close (`Advances:`):**
  - `BUG-0065` (medium, `inbox`) — fixed by `STEP 21A` (`1c47e0b`).
  - `BUG-0066` (low, `inbox`) — fixed by `STEP 21A` (`1c47e0b`).
  - `BUG-0064` (medium, `inbox`) — fixed by `STEP 21B` (`ae21070`).
  - `TASK-0139` (low, `scripts`) — already applied directly to `STEPPED_IMPLEMENTATION_PLAN.md` in `8f69372` (`[TRACKER](plan) project-plan: add Phases 22-23 roadmap`).
- **Remaining pending for future phases:**
  - `TASK-0136` (medium, `scripts`), `TASK-0137` (low, `scripts`), `TASK-0138` (low, `scripts`) — planned for Phase 22 / `[USER]`.
  - `BUG-0067` (low, `scripts`) — side finding filed during `STEP 21B` (`Fix fingerprint() quoting paths with spaces in phased-step.sh`); triage in Phase 22 or later.

## Handoff

- **Verdict:** PASS — Phase 21 (`STEP 21A`, `STEP 21B`) complete with 0 review defects, 0 deferrals, and 0 amendments.
- **Ready to close (awaiting user `approved`):** `BUG-0064` (`ae21070`), `BUG-0065` (`1c47e0b`), `BUG-0066` (`1c47e0b`), `TASK-0139` (`8f69372`).
- **Pending items by priority (for Phase 22 planning):**
  - Medium: `TASK-0136` (repo URLs in `Cargo.toml`/`README.md` + `[USER]` `git remote origin`).
  - Low: `TASK-0138` (rename `rf_demo`/`rf-e2e` test IDs), `TASK-0137` (`[USER]` `.tracker/` rename), `BUG-0067` (low side finding: `fingerprint()` quoting paths with spaces in `scripts/phased-step.sh`).
- **Deferred steps to re-split:** None.
- **Decisions / reminders for next `phase-plan`:**
  - Restore `scripts/*` to `**Forbidden paths:**` in `STEPPED_IMPLEMENTATION_PLAN.md` unless `BUG-0067` is pulled into Phase 22.
  - Decide whether to include `BUG-0067` in Phase 22 or leave parked.
  - Note: untracked `docs/` exists in the working tree; leave untouched or clarify disposition.
