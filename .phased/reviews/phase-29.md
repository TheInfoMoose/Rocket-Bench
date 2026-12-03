# Phase 29 review

Range: `89fc39932b8af2e35a3773eaa3a8d5d672551cfd..87c1d1695deb2f292ddd2adb94effaa01e8d69e4` (`89fc399..87c1d16`)

## Independent pass

Changed code files reviewed in full:
- `tests/ci_parity.rs` (only code file modified in range; verified against `89fc399` and live `.github/workflows/ci.yml`)

Verification executed:
- `cargo fmt --all -- --check` — pass
- `cargo clippy --workspace --all-targets -- -D warnings` — pass
- `cargo test --workspace` — pass (187 unit + 21 `ci_parity` + 19 `e2e` + 11 `regression`)

### Findings

1. **`tests/ci_parity.rs:940-941, 1043-1056, 1295-1304` — Workflow-level and job-level `defaults.run.shell` bypasses custom-shell rejection (`new defect`)**
   - **Trigger:** Define `defaults:\n  run:\n    shell: sh {0}` (or `shell: true {0}`) at the workflow root or under `jobs.security-and-scripts:`.
   - **Effect:** `assert_security_audit_workflow_invariants` skips top-level `defaults:` (`!in_jobs` at line 1003) and job-level `defaults:` (`!in_steps` at line 1071), checking only step-level `shell:` keys on the install and audit steps. GitHub Actions applies `defaults.run.shell` to `run:` steps without a step-level `shell:`, so a custom shell that disables `pipefail`/`-e` or masks exit status bypasses the validator completely.

2. **`tests/ci_parity.rs:944-952, 1130-1137` — Multi-line YAML plain scalar continuation lines under `run:` or `if:` are silently ignored (`old bug`)**
   - **Trigger:** Split a plain scalar onto an indented continuation line, e.g. `run: cargo audit --deny warnings\n  || true`, `run: cargo audit --deny warnings\n  --ignore RUSTSEC-0000-0000`, or `if: steps.cache-cargo-audit.outputs.cache-hit != 'true'\n  && false`.
   - **Effect:** `apply_key` only enters block mode (`run_block_col`) for block-scalar headers (`|`, `>`, etc.), and line 1134 silently ignores all lines where `indent > step_key_col` outside `run_block_col`/`with_block_col`. The validator sees only the first line and passes, whereas YAML 1.2 / GitHub Actions folds the indented continuation into the `run:` command or `if:` condition.

3. **`tests/ci_parity.rs:869-871, 975-979, 1075-1084` — YAML folded block scalars (`>`, `>-`, `>+`) with a leading `#` comment line comment out the entire `cargo audit` command while passing (`old bug`)**
   - **Trigger:** Use a folded block scalar with a comment before the command:
     ```yaml
     - name: Security audit
       run: >
         # Run security audit
         cargo audit --deny warnings
     ```
   - **Effect:** `is_yaml_block_scalar_header` accepts `>`, `>-`, and `>+`, and line 975 strips the `#` line before pushing `cargo audit --deny warnings` as the sole entry in `step.run_lines`. The validator passes, but YAML folds the newline into a space (`# Run security audit cargo audit --deny warnings`), turning the entire command into a bash comment that exits 0 without running `cargo audit`.

4. **`tests/ci_parity.rs:1043-1056` — Job-level `if:` on `security-and-scripts:` is not rejected (`old bug`)**
   - **Trigger:** Add `if: false` (or an event-restricting `if:` guard) at job level under `jobs.security-and-scripts:`.
   - **Effect:** The validator rejects step-level `if:` on the audit step and job-level `continue-on-error:` on `security-and-scripts:`, but does not check job-level `if:`, allowing the entire security audit job to be skipped while passing `assert_security_audit_workflow_invariants`.

5. **`tests/ci_parity.rs:1295-1299, 1928-1981` — Step-level `shell:` rejection on `Install cargo-audit` lacks a negative test (`test defect`)**
   - **Trigger:** Delete the `steps[install_step_idx].shell.is_none()` assertion at lines 1295-1299 and run `cargo test --test ci_parity`.
   - **Effect:** `ci_parity_security_audit_rejects_continue_on_error_or_custom_shell` only tests `shell: sh {0}` on the `Security audit` step (case `(e)`), so removing the `Install cargo-audit` `shell:` guard would not fail any test.

### Not checked
- Live `cargo audit` execution against crates.io advisory DB (offline sandbox) and live GitHub Actions runner execution.
- Non-Linux (`macos-latest`, `windows-latest`) conditional compilation paths (`#[cfg(not(unix))]` in `tests/ci_parity.rs`).
- Unmodified repository code outside `tests/ci_parity.rs` and `.github/workflows/ci.yml` (which was read to verify current workflow parity).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step verification
- **STEP 29A** (`TASK-0159`, `e99320c`, advances `BUG-0079`, `BUG-0081`): **Met.**
  - Scope lock respected (`tests/ci_parity.rs` only).
  - `is_exact_cache_hit_guard` strips `#` comments, unwraps at most one outer YAML quote layer (`\"` -> `"`, `''` -> `'`), trims, then unwraps `${{ ... }}` before exact comparison; nested-quote string literals still return `false`.
  - Column-4 sequence items (`trimmed == "-" || trimmed.starts_with("- ")`) are excluded from `is_job_key`, keep `in_steps == true`, run the `Swatinem/rust-cache` prohibition, infer `step_key_col` after bare `-`, and preserve column-4 job-level `permissions:` rejection.
  - Both required tests (`ci_parity_security_audit_accepts_yaml_quoted_if_guards_and_rejects_nested_string_literals`, `ci_parity_security_audit_parses_column_four_step_sequences`) pass with all required positive/negative cases.
- **STEP 29B** (`TASK-0160`, `dbb0ca3`, advances `BUG-0080`): **Met.**
  - Scope lock respected (`tests/ci_parity.rs` only).
  - Captures step-level `continue-on-error:` and `shell:` on `SecurityStep`; rejects job-level `continue-on-error:` under `security-and-scripts:`.
  - Splits leading command segment on `['|', '&', ';']`, rejects all 10 forbidden shell characters (`|`, `&`, `;`, `<`, `>`, `(`, `)`, `` ` ``, `$`, `\`) on `cargo install cargo-audit` and `cargo audit`, enforces exact `["cargo", "audit", "--deny", "warnings"]` tokens, and asserts `run_lines.len() == 1` plus absence of `continue-on-error:` and `shell:` on both steps (after existing ordering and `if:` checks).
  - Both required tests (`ci_parity_security_audit_rejects_shell_failure_suppression_or_extra_audit_flags`, `ci_parity_security_audit_rejects_continue_on_error_or_custom_shell`) pass with all required cases `(a)`–`(h)` and `(a)`–`(e)`.
- **Must still work / Drops / Deferrals / Amendments:** All existing parity, unit, E2E, and regression tests pass; `Drops: none`; zero deferrals; zero amendments; both validator checkpoints confirmed cleanly.

### Origin assignment for Independent pass findings
1. **`defaults.run.shell` bypass (`new defect`)** — Origin: **`plan`** (STEP 29B specified step-level `shell:` and job-level `continue-on-error:` but omitted workflow/job-level `defaults.run.shell`).
2. **Multi-line YAML plain scalar continuation ignored (`old bug`)** — Origin: **`pre-existing`** (predates Phase 29 in `SecurityStepParser`, exposed against STEP 29B's stricter shell/flag checks).
3. **YAML folded block scalars (`>`, `>-`, `>+`) with leading `#` comment (`old bug`)** — Origin: **`pre-existing`** (predates Phase 29 in `is_yaml_block_scalar_header` + `#`-stripping; STEP 29B Contract item 3 also assumed folded `run: >` lines remain separate `run_lines`).
4. **Job-level `if:` on `security-and-scripts:` not rejected (`old bug`)** — Origin: **`pre-existing`** (predates Phase 29; sibling to STEP 29B's job-level `continue-on-error:` check).
5. **Missing negative test for `shell:` on `Install cargo-audit` (`test defect`)** — Origin: **`plan`** (STEP 29B Tests only specified `shell: sh {0}` on `Security audit`, not `Install cargo-audit`).

No independent findings withdrawn or downgraded.

### Duplicate check (read-only `neb list --json`)
- Open/pending items in `.tracker/`: `BUG-0079`, `BUG-0080`, `BUG-0081` (all 3 are Phase 29 `Advances:` items proposed to close), plus unrelated features `FEAT-0007`–`FEAT-0010`.
- None of Findings 1–5 duplicate an existing open/pending `neb` item.

## Finding Triage Cards

### F1: Workflow-level and job-level `defaults.run.shell` bypasses custom-shell rejection
- **Class:** `new defect`
- **Origin:** `plan`
- **Location:** `.rocket/components/docs.toml` (`docs`, historical neb scope `rocket_bench`) — `tests/ci_parity.rs:940-941, 1043-1056, 1295-1304`
- **Impact:** `synthetic/test-only` — live `.github/workflows/ci.yml` defines no `defaults:` block. Would only allow a future synthetic/modified workflow to override `shell` for `security-and-scripts` steps via `defaults.run.shell`.
- **Fix sketch:** Reject `defaults:` -> `run:` -> `shell:` at workflow root and under `jobs.security-and-scripts:` (or migrate `tests/ci_parity.rs` workflow checks to a proper YAML parser) + 2 negative tests. Blast radius: `tests/ci_parity.rs` (1 file).
- **Recommended disposition:** `[backlog]` — Low-severity `synthetic/test-only` gap; avoids a 4th consecutive CI-test-only sub-phase before live GitHub Actions verification.

### F2: Multi-line YAML plain scalar continuation lines under `run:` or `if:` are silently ignored
- **Class:** `old bug`
- **Origin:** `pre-existing`
- **Location:** `.rocket/components/docs.toml` (`docs`, historical neb scope `rocket_bench`) — `tests/ci_parity.rs:944-952, 1130-1137`
- **Impact:** `synthetic/test-only` — live `.github/workflows/ci.yml` uses single-line `run:`/`if:` scalars in `security-and-scripts:`. Only reachable via crafted multi-line plain scalars (`run: cargo audit --deny warnings\n  || true`).
- **Fix sketch:** Track active step scalar key and append/reject indented continuation lines (`indent > step_key_col`), or replace the hand-rolled line parser with a YAML dev-dependency parser. Blast radius: `tests/ci_parity.rs` (1 file; + `Cargo.toml` if adding a YAML dev-dependency).
- **Recommended disposition:** `[backlog]` — Pre-existing `synthetic/test-only` limitation of the line-based YAML scanner; best addressed together with F1/F3/F4 if migrating to a real YAML parser.

### F3: YAML folded block scalars (`>`, `>-`, `>+`) with leading `#` comment comment out `cargo audit` while passing
- **Class:** `old bug`
- **Origin:** `pre-existing`
- **Location:** `.rocket/components/docs.toml` (`docs`, historical neb scope `rocket_bench`) — `tests/ci_parity.rs:869-871, 975-979, 1075-1084`
- **Impact:** `synthetic/test-only` — live `.github/workflows/ci.yml` does not use folded `run: >` blocks anywhere.
- **Fix sketch:** Reject folded block scalars (`>`, `>-`, `>+`) on security-audit steps (or fold newlines to spaces prior to `#` comment stripping). Blast radius: `tests/ci_parity.rs` (1 file).
- **Recommended disposition:** `[backlog]` — Pre-existing `synthetic/test-only` edge case; bundle with F1/F2/F4 in backlog.

### F4: Job-level `if:` on `security-and-scripts:` is not rejected
- **Class:** `old bug`
- **Origin:** `pre-existing`
- **Location:** `.rocket/components/docs.toml` (`docs`, historical neb scope `rocket_bench`) — `tests/ci_parity.rs:1043-1056`
- **Impact:** `synthetic/test-only` — live `.github/workflows/ci.yml` has no job-level `if:` on `security-and-scripts:`.
- **Fix sketch:** Panic when `in_security_job && is_job_key && trimmed.starts_with("if:")` + 1 negative test. Blast radius: `tests/ci_parity.rs` (1 file).
- **Recommended disposition:** `[backlog]` — Pre-existing `synthetic/test-only` hardening item; low priority compared to live GitHub Actions verification.

### F5: Step-level `shell:` rejection on `Install cargo-audit` lacks a negative test
- **Class:** `test defect`
- **Origin:** `plan`
- **Location:** `.rocket/components/docs.toml` (`docs`, historical neb scope `rocket_bench`) — `tests/ci_parity.rs:1295-1299, 1928-1981`
- **Impact:** `synthetic/test-only` — the assertion (`steps[install_step_idx].shell.is_none()`) is present and identical to the tested `audit_step_idx` guard; only a dedicated negative test case is absent.
- **Fix sketch:** Add case `(f)` in `ci_parity_security_audit_rejects_continue_on_error_or_custom_shell` injecting `shell: sh {0}` on `Install cargo-audit`. Blast radius: `tests/ci_parity.rs` (1 file, ~10 lines).
- **Recommended disposition:** `[drop]` — Trivial test-only symmetry; not worth a separate tracker item.

### Proposed `Advances:` closures (post-approval)
- `BUG-0079` (STEP 29A — outer-YAML-quoted `if:` guards accepted, nested literals rejected)
- `BUG-0081` (STEP 29A — column-4 sequence items under `steps:` parsed properly)
- `BUG-0080` (STEP 29B — shell failure suppression, extra audit flags, multi-line masking, `shell:`, and job/step `continue-on-error:` rejected)

## Handoff

- **Verdict:** PASS (`89fc399..87c1d16`). Both `STEP 29A` (`TASK-0159`) and `STEP 29B` (`TASK-0160`) met all contracts and gates (`cargo fmt`, `clippy -D warnings`, `cargo test --workspace`: 238 tests passing). Zero regressions; live `.github/workflows/ci.yml` is clean.
- **Closed `Advances:` items:** `BUG-0079`, `BUG-0080`, `BUG-0081` (`.rocket/` synced via `rktb pull`).
- **Next-phase (`pre_production`) items filed:** None (0 pending bugs remain in `pre_production`).
- **Backlog (`backlog/docs`) items filed (all `low`, `synthetic/test-only` in `tests/ci_parity.rs`):**
  - `BUG-0082`: workflow- and job-level `defaults.run.shell` bypasses custom-shell check.
  - `BUG-0083`: `SecurityStepParser` ignores multi-line YAML plain scalar continuations under `run:`/`if:`.
  - `BUG-0084`: folded YAML block scalars (`>`, `>-`, `>+`) with leading `#` comment pass despite commenting out `cargo audit`.
  - `BUG-0085`: job-level `if:` on `security-and-scripts:` is not rejected.
- **Deferred steps to re-split:** None.
- **Decisions / User actions:**
  - `[USER]` Push Phases 27–29 to `TheInfoMoose/Rocket-Bench` and verify live GitHub Actions `CI` (all 3 OS runners + `Security Audit & Script Checks` + `Linux Git Build & Install`) and `Release` (`workflow_dispatch`).
  - If `BUG-0082`–`BUG-0085` are scheduled later, consider replacing the hand-rolled YAML line scanner in `tests/ci_parity.rs` with a real YAML dev-dependency parser to resolve `BUG-0082`–`BUG-0084` structurally in one pass.


