# Phase 23 review

Range: `f0b536ade70f45bf06f7c05cc7247c1f951306cf..480c40da55acbbe4929eb30270a3955df8424ecf`

## Independent pass

### Findings

1. **`tests/ci_parity.rs:137-142` (`test defect`)**
   - **Trigger:** Running `cargo test --workspace --locked` on Windows (including the `Check (windows-latest)` job in `.github/workflows/ci.yml`), where Git `core.autocrlf=true` checks out `.github/workflows/release.yml` with CRLF (`\r\n`) line endings because the repository has no `.gitattributes` forcing LF.
   - **Effect:** `release_content.find("\n  build:\n")` and `release_content.find("\n  publish:\n")` fail to match `"\r\n  build:\r\n"` / `"\r\n  publish:\r\n"`, causing `ci_parity_workflows_pin_shas_and_define_required_jobs` to panic (`release.yml missing \`build:\` job`) on Windows CI. (Sibling checks in `tests/ci_parity.rs` use `.lines()` or single-line `.contains(...)`, which are CRLF-safe.)

### Traced and clean
- `tests/ci_parity.rs`: SHA pinning check (`assert_all_uses_pinned_to_40_char_sha`), top-level `permissions: contents: read` check, `Cargo.toml` metadata/exclude assertions, and Unix `tar`/`sha256sum` archive round-trip against `CARGO_BIN_EXE_rktb`.
- `tests/e2e.rs:1620-2297`: All 5 added E2E tests (`e2e_cli_binary_all_subcommands_and_adapter_roundtrip`, `e2e_cli_binary_error_and_invalid_flag_exit_codes`, `e2e_tui_focus_cycling_canvas_navigation_and_detail_scrolling`, `e2e_tui_move_card_mode_persists_and_gaps_filter_toggles_visibility`, `e2e_tui_sync_key_triggers_and_graceful_quit`) exercise real CLI subprocesses or real `App::handle_key` + `render` paths, verify disk persistence and column bounds, and leave all existing tests/assertions intact.
- Sensitive data check: only RFC 5737 (`192.0.2.10`), `testuser@example.com`, and the public repo URL in `Cargo.toml`.
- Verification run locally on Linux: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (185 unit + 3 `ci_parity` + 19 `e2e` + 11 `regression` passed), `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace --locked`, and `cargo package --list --locked`.

### Not checked
- Actual execution of `tests/ci_parity.rs` and `tests/e2e.rs` on `windows-latest` or `macos-latest` runners (traced statically from Linux).
- Live GitHub Actions execution of `.github/workflows/ci.yml` and `.github/workflows/release.yml`.

<!-- SEALED: Independent pass locked -->

## Contract pass

- **STEP 23A (`TASK-0144`, `dfe0d5f`):** Met. `e2e_cli_binary_all_subcommands_and_adapter_roundtrip` and `e2e_cli_binary_error_and_invalid_flag_exit_codes` satisfy all `Contract & Behavior` and `Must still work` items within `ALLOWED_FILES` (`tests/e2e.rs`).
- **STEP 23B (`TASK-0145`, `ab69f71`):** Met. `e2e_tui_focus_cycling_canvas_navigation_and_detail_scrolling`, `e2e_tui_move_card_mode_persists_and_gaps_filter_toggles_visibility`, and `e2e_tui_sync_key_triggers_and_graceful_quit` satisfy all `Contract & Behavior` and `Must still work` items within `ALLOWED_FILES` (`tests/e2e.rs`).
- **STEP 23C (`TASK-0146`, `bd92b9c`):** Met on Linux, but contains **Finding #1 (`BUG-0068`)** on Windows CRLF checkouts within `ALLOWED_FILES` (`tests/ci_parity.rs`).
- **Origin of independent findings:**
  1. `tests/ci_parity.rs:137-142` (`BUG-0068`, high) — origin: `coder`. STEP 23C specified line-by-line parsing of `.github/workflows/release.yml`, but `find("\n  build:\n")` / `find("\n  publish:\n")` hardcode LF and will panic on `windows-latest` CI.
- **Deferrals / Amendments:** None in Phase 23.
- **`Advances:` items:** None declared in Phase 23 step blocks. (`TASK-0136`, `TASK-0137`, and live GitHub Actions runs remain `[USER]` actions; `BUG-0067` remains parked.)

## Handoff

- **Verdict:** Conditional pass — all 3 Phase 23 steps (`STEP 23A`–`23C`) landed cleanly within scope and pass locally on Linux, but `BUG-0068` (high) will fail `Check (windows-latest)` on GitHub Actions until fixed.
- **Filed pending items (by priority):**
  - High: `BUG-0068` (`tests/ci_parity.rs:137-142` — match `build:` / `publish:` job headers via `.lines()` instead of `\n`-hardcoded `.find()` so Windows CRLF checkouts pass).
- **Existing pending items:**
  - Medium: `TASK-0136` (`[USER]` update `git remote origin` to `TheInfoMoose/Rocket-Bench.git`).
  - Low: `TASK-0137` (`[USER]` rename `.tracker/` project/scopes), `BUG-0067` (parked: `phased-step.sh` `fingerprint()` quoting).
- **Deferred steps:** None.
- **Decisions for user:** Fix `BUG-0068` before pushing to trigger live GitHub Actions `CI` (`windows-latest`), or push after a 1-step Phase 24 fix.
