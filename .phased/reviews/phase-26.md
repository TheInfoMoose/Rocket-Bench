# Phase 26 review

Range: `14d71e1fb9264575ec27583aa0238dc72444361f..9ad5a7e82d207180542731f039043c6f03a6640c`

## Independent pass

Traced all 7 changed code/config files (`.github/workflows/ci.yml`, `Cargo.toml`, `Cargo.lock`, `src/adapter.rs`, `src/error.rs`, `src/storage.rs`, `tests/ci_parity.rs`), verified every `RbError::TomlParse` call and match site, checked `ratatui 0.30.2` / `crossterm 0.29.0` feature resolution and MSRV metadata (`rust-version = "1.88"`), inspected `src/tui/terminal.rs` compatibility, and ran `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` (226 passed), `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace --locked`, `cargo package --locked --offline`, and `bash -n scripts/phased-step.sh scripts/neon-dispatch`. No functional regressions or sensitive data found.

### Findings

1. **`.github/workflows/ci.yml:71-75` — `cargo install cargo-audit --locked` is unpinned and uncached (`new defect`)**
   - **Trigger:** Running the `security-and-scripts` CI job.
   - **Effect:** `cargo install cargo-audit --locked` only locks transitive dependencies of whichever latest `cargo-audit` release crates.io serves; it does not pin `cargo-audit` itself with `--version <exact>`. Every GitHub Action in `.github/workflows/ci.yml` and `release.yml` is pinned to a 40-char commit SHA, so an unpinned crate install introduces an inconsistent supply-chain boundary and allows a future `cargo-audit` release (CLI flag or MSRV change) to break CI unexpectedly. Additionally, `Swatinem/rust-cache` on line 72 does not cache `~/.cargo/bin` or `cargo install`'s temporary build directory (and the job never builds the workspace), so `cargo-audit` is compiled from scratch on every run.

2. **`tests/ci_parity.rs:669-689, 735-741` — `parse_semver_core` ignores SemVer pre-release identifiers (`test defect`)**
   - **Trigger:** `Cargo.lock` resolves `lru` to a pre-release such as `0.18.2-alpha.1`.
   - **Effect:** `parse_semver_core` strips everything after `-` or `+` and compares only `(major, minor, patch) >= (0, 18, 2)`. Under SemVer, `0.18.2-alpha.1 < 0.18.2`, so a pre-release below the patched `0.18.2` release would falsely pass `ci_parity_cargo_lock_excludes_flagged_rustsec_crates`.

3. **`tests/ci_parity.rs:754-778` — `ci_parity_security_audit_uses_cargo_audit_without_audit_check_action` relies on raw whole-file substring checks (`test defect`)**
   - **Trigger:** Commenting out `# cargo audit --deny warnings`, reversing the install/audit step order, moving the commands outside `security-and-scripts`, or granting a job-level permission with different spacing (e.g., `checks:  write` or `permissions: write-all`).
   - **Effect:** The test still passes because it performs raw `ci_content.contains(...)` / `!ci_content.contains(...)` checks without stripping YAML comments, verifying job scoping (`security-and-scripts`), verifying step order, or rejecting job-level `permissions:` blocks (unlike `assert_release_workflow_invariants` at `tests/ci_parity.rs:101-201`). Sibling pre-existing substring checks exist in `ci_parity_workflows_pin_shas_and_define_required_jobs` (`tests/ci_parity.rs:221-237`).

### What was not checked
- Live `cargo audit --deny warnings` against the RustSec advisory database (`cargo-audit` is not installed locally and the environment has no network access).
- `shellcheck -S error scripts/phased-step.sh scripts/neon-dispatch` (`shellcheck` is not installed locally).
- Compilation with exact MSRV `rustc 1.88.0` (verified with `rustc 1.99.1`; `cargo metadata --locked` confirmed no resolved dependency declares `rust-version > 1.88.0`).
- Interactive TTY rendering and macOS/Windows target builds (verified Linux builds and `TestBackend` tests only).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step-by-step audit
- **STEP 26A (`TASK-0151`, commit `3045408`, Advances `BUG-0072`):** Scope exact (`src/error.rs`, `src/storage.rs`, `src/adapter.rs`). All 3 contract items met: `RbError::TomlParse` boxes `toml::de::Error` without lint suppressions, all 3 call sites pass `Box::new(source)`, and both unit tests (`rb_error_size_is_below_clippy_large_err_threshold`, `toml_parse_error_preserves_display_and_source`) are present and passing.
- **STEP 26B (`TASK-0152`, commit `eb9dbbd`, Advances `BUG-0073`, Restaged: 1):** Scope exact (`Cargo.toml`, `Cargo.lock`, `tests/ci_parity.rs`). Initially deferred (`.phased/deferred/26B.md`, `ff6bde0`) when Neon discovered `ratatui-core 0.1.2` unconditionally depends on `lru` (filing scope-lapse `TASK-0154`); restaged in `9aa8c55` to require `paste` absent and every `lru` package `>= 0.18.2`. All contract items met (`ratatui 0.30.2` with `default-features = false, features = ["crossterm"]`, `crossterm 0.29.0`, `paste` absent, `lru 0.18.5`, `rust-version = "1.88"` and `unsafe_code = "forbid"` preserved). Minor plan-header drift: `STEPPED_IMPLEMENTATION_PLAN.md:21,155,200` still refer to removing `lru` from `Cargo.lock` rather than upgrading it to `>= 0.18.2`.
- **STEP 26C (`TASK-0153`, commit `8e52d8f`, Advances `TASK-0150`, `BUG-0071`, Restaged: 1):** Scope exact (`.github/workflows/ci.yml`, `tests/ci_parity.rs`). Initially deferred (`.phased/deferred/26C.md`, `d57b432`) on `PRE_GATE` waiting on `26B`; restaged in `9aa8c55` and completed cleanly. All contract items and authorized `Drops` (removing GitHub Checks API annotations from `rustsec/audit-check@v2.0.0`) met verbatim.

### Independent finding origins & filed items
| # | File | Class | Origin | Filed ID | Severity |
| :-: | :--- | :--- | :--- | :--- | :--- |
| 1 | `.github/workflows/ci.yml:71-75` | `new defect` | `plan` (`STEP 26C` prescribed unpinned `cargo install cargo-audit --locked` + `Swatinem/rust-cache`) | `BUG-0074` | `medium` |
| 2 | `tests/ci_parity.rs:669-689, 735-741` | `test defect` | `coder` (`parse_semver_core` drops `-prerelease` suffix) | `BUG-0075` | `low` |
| 3 | `tests/ci_parity.rs:754-778` | `test defect` | `plan` (`STEP 26C` prescribed raw `contains` assertions; sibling at `tests/ci_parity.rs:221-237`) | `BUG-0076` | `low` |

No independent findings were withdrawn or downgraded.

### Deferrals, amendments, and pending tracker items
- **Amendments:** None (`.phased/amendments/` absent).
- **Deferrals:** `.phased/deferred/26B.md` and `.phased/deferred/26C.md` were both resolved via restage commit `9aa8c55` and closed (`53a8499`, `9ad5a7e`). No unresolved deferrals remain.
- **Pending items ready to close on user approval:**
  - `TASK-0154` (scope-lapse on `STEP 26B` `lru` assertion — resolved by `9aa8c55` and completed in `eb9dbbd`).
  - `TASK-0150` (CI security audit migration to `cargo-audit` — completed in `8e52d8f`).
  - `BUG-0071`, `BUG-0072`, `BUG-0073` (code/CI fixes landed in `3045408`, `eb9dbbd`, `8e52d8f`; live GitHub Actions verification on `windows-latest` and `cargo audit --deny warnings` remains a post-phase `[USER]` action).

## Handoff

- **Verdict:** PASS WITH FOLLOW-UPS (all 3 steps `26A`–`26C` met contract after `26B`/`26C` restage; 0 regressions; 1 medium CI pin/cache defect + 2 low test defects filed).
- **Pending items by priority:**
  - `medium`: `BUG-0074` (pin `cargo-audit --version` and cache binary in `ci.yml` `security-and-scripts`).
  - `low`: `BUG-0075` (`parse_semver_core` pre-release handling in `tests/ci_parity.rs`), `BUG-0076` (job/comment/order-scoped assertions for `security-and-scripts` in `tests/ci_parity.rs`).
- **Deferred steps to re-split:** None (`26B` and `26C` were restaged in `9aa8c55` and completed cleanly; `TASK-0154` ready to close).
- **Ready to close (on user approval):** `TASK-0154`, `TASK-0150`, `BUG-0071`, `BUG-0072`, `BUG-0073` (note: live GitHub Actions `windows-latest` clippy and `cargo audit --deny warnings` still await post-phase push).
- **Decisions for user:**
  1. Close `BUG-0071`, `BUG-0072`, `BUG-0073` now alongside `TASK-0150`/`TASK-0154`, or keep those 3 bugs open until live GitHub Actions CI passes green on push?
  2. Fix `BUG-0074`–`BUG-0076` in a small follow-up phase or park them until after verifying live CI?
