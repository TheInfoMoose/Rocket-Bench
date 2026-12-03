# Phase 28 review

Range: `e367a072818a53a080d07210d9b68d7c57cd62fb..15561312ddc0a40409b4e3cfb40787a46f78b35e`

## Independent pass

Changed code files inspected in full: `tests/ci_parity.rs` (only code file modified in range).
Checked against `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `Cargo.toml`, and `e367a07:tests/ci_parity.rs`; ran `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (all green: 187 unit + 17 `ci_parity` + 19 `e2e` + 11 `regression`).

### Findings

1. **`tests/ci_parity.rs:873-883`, `tests/ci_parity.rs:926-927` — YAML-quoted `if:` expressions on the `cargo-audit` install step are rejected (`regression`)**
   - **Trigger:** A valid workflow where the install step quotes its `if:` scalar in YAML, e.g. `if: "${{ steps.cache-cargo-audit.outputs.cache-hit != 'true' }}"` or `if: "steps.cache-cargo-audit.outputs.cache-hit != 'true'"`.
   - **Effect:** `SecurityStepParser::apply_key` stores `if_rest.trim()` without `strip_yaml_quotes` (unlike `id:`, `uses:`, `run:`, `path:`, and `key:`), and `is_exact_cache_hit_guard` does not strip outer YAML quotes before checking `${{ ... }}` or comparing against `steps.<cache_id>.outputs.cache-hit != 'true'`. Valid YAML-quoted guards panic with `must match steps.<cache_id>.outputs.cache-hit != 'true'`. At `e367a07`, `if_rest.contains("cache-hit != 'true'")` accepted quoted `if:` strings.

2. **`tests/ci_parity.rs:1176-1181`, `tests/ci_parity.rs:1227-1231` — Audit step check accepts shell failure-suppression and `continue-on-error: true` (`new defect`)**
   - **Trigger:** An audit step using `run: cargo audit --deny warnings || true` / `run: cargo audit --deny warnings; true`, or setting `continue-on-error: true` on the `Security audit` step.
   - **Effect:** The rewritten `run_lines` matcher checks only `tokens.starts_with(&["cargo", "audit"]) && tokens.windows(2).any(|w| w == ["--deny", "warnings"])`, allowing trailing shell control operators (`||`, `;`, `&&`, `&`) that suppress non-zero exit status, and `SecurityStep` does not parse or reject `continue-on-error:`. A workflow that silently swallows security audit failures still passes `assert_security_audit_workflow_invariants`.

3. **`tests/ci_parity.rs:1013-1035` — Column-4 sequence items under `steps:` reset `in_steps` and drop all job steps (`regression`)**
   - **Trigger:** Valid YAML formatting where sequence entries under `    steps:` align at column 4 (`    - name: Cache cargo-audit`) rather than column 6 (`      - name: Cache cargo-audit`).
   - **Effect:** `is_job_key` matches any 4-space-indented line whose 5th byte is non-whitespace, including `'-'`. Inside `security-and-scripts:`, hitting `    - name: ...` sets `in_steps = false`, so all subsequent 6-space keys of every step are skipped by `if !in_steps { continue; }`. At `e367a07`, `is_job_key` skipped only the `- ` line itself and still parsed the 6-space step keys (`uses:`, `with:`, `if:`, `run:`).

### Traced and clean
- `assert_panics_with` (`tests/ci_parity.rs:260-278`) and `ci_parity_assert_panics_with_uses_generic_failure_message`: cleanly removes the hardcoded `assert_release_workflow_invariants` message and surfaces `expected_substring` when the closure does not panic.
- Sibling job `permissions:` enforcement (`tests/ci_parity.rs:993-1035`) and `ci_parity_security_audit_rejects_sibling_job_permissions`: detects inline and multi-line `permissions:` on all 2-space jobs under `jobs:` (including jobs before and after `security-and-scripts:`) while ignoring comments; does not affect `release.yml` (which uses `assert_release_workflow_invariants`).
- Per-step `actions/cache` correlation (`tests/ci_parity.rs:1114-1146`): ties `uses: actions/cache@<40-sha>`, non-empty `id:`, `with.path == ~/.cargo/bin/cargo-audit`, and versioned `with.key` to the same `SecurityStep`, closing split-cache bypasses in both orders.
- Step-scoped `run:` extraction and ordering (`tests/ci_parity.rs:1052-1105`, `1148-1231`): rejects audit commands in `- name:`, `echo cargo audit ...`, combined guarded `run: |` install+audit steps, and guarded separate audit steps; preserves CRLF handling and all prior assertions.
- Sensitive data scan: no real hosts, IPs, credentials, tokens, or internal paths in `tests/ci_parity.rs` (`testuser@example.com` used as placeholder; repo URL matches `Cargo.toml`).

### Not checked
- Live GitHub Actions runner execution of `.github/workflows/ci.yml` or `.github/workflows/release.yml` (static/unit tests only).
- Non-2-space YAML indentation conventions across `jobs:` (pre-existing parser assumption shared with `assert_release_workflow_invariants`).
- Non-Linux OS execution paths (macOS/Windows CI parity branches).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step verification
- **STEP 28A** (`801d444`, `TASK-0157`, Advances `BUG-0077`): **PASS.**
  - Scope lock honored (`tests/ci_parity.rs` only); zero deferrals or amendments.
  - `assert_security_audit_workflow_invariants` tracks `current_job` on 2-space headers and checks 4-space `permissions:` across all jobs under `jobs:` before filtering to `security-and-scripts:`, ignoring comments.
  - `ci_parity_security_audit_rejects_sibling_job_permissions` covers all four required cases (`jobs.check` inline, `jobs.check` multi-line, `jobs.linux-git-build` multi-line, and commented `# permissions: write-all`).
  - `BUG-0077` is fully satisfied and ready to close upon user approval.
- **STEP 28B** (`32151b3`, `TASK-0158`, Advances `BUG-0078`): **PASS.**
  - Scope lock honored (`tests/ci_parity.rs` only); zero deferrals or amendments.
  - All contract requirements met: discrete `SecurityStep` parsing, cohesive single-step `actions/cache` (`uses:`, `id:`, `with.path`, `with.key`), `steps.<cache_id>.outputs.cache-hit != 'true'` correlation (with optional `${{ ... }}` and `'true'`/`"true"`), `run:`-only command extraction (inline and block scalars), unguarded distinct `cargo audit --deny warnings` step strictly after install, preserved panic substrings, helper-agnostic `assert_panics_with`, and all three required new tests (`ci_parity_security_audit_rejects_broken_cache_id_guard_or_split_cache_steps`, `ci_parity_security_audit_rejects_non_run_or_guarded_audit_step`, `ci_parity_assert_panics_with_uses_generic_failure_message`).
  - `BUG-0078` is fully satisfied (all four enumerated test defects resolved) and ready to close upon user approval.

### Unmet contracts, deviations, deferrals, amendments
- **Unmet contracts / `Must still work`:** none.
- **Unrequested changes:** none.
- **Validator deviations:** validator passed both steps on round 1; did not catch the 3 low-severity YAML/shell edge cases below.
- **Deferrals / Amendments:** none.

### Origin attribution (independent findings)
1. **Finding #1 (`BUG-0079`, `regression`, severity `low`):** origin **`coder`** — `STEP 28B` explicitly specified quote stripping on `id:` (omitting it on `if:`), and the coder applied `strip_yaml_quotes` to `id:`, `uses:`, `run:`, `path:`, and `key:` while leaving `if:` on raw `if_rest.trim()`.
2. **Finding #2 (`BUG-0080`, `new defect`, severity `low`):** origin **`plan`** — `STEP 28B` contract prescribed `tokens.starts_with(&["cargo", "audit"])` + adjacent `["--deny", "warnings"]` and checking only step-level `if:`, without specifying rejection of trailing shell control operators (`|| true`, `; true`) or `continue-on-error: true`.
3. **Finding #3 (`BUG-0081`, `regression`, severity `low`):** origin **`coder`** — `STEP 28A` specified matching 4-space non-whitespace lines as `is_job_key`, and `STEP 28B` added `in_steps = trimmed == "steps:"` inside that branch without excluding sequence items (`- `), dropping all steps in column-4 YAML lists.

## Handoff

- **Verdict:** PASS WITH FOLLOW-UPS (all Phase 28 step contracts, gates, and `BUG-0077`/`BUG-0078` acceptance criteria met; 3 low-severity parser edge cases filed in `tests/ci_parity.rs` — none block pushing to live GitHub Actions).
- **Ready to close (after approval):** `BUG-0077`, `BUG-0078` (`TASK-0157`, `TASK-0158` already closed).
- **Open items by priority:**
  - Critical / High / Medium: none.
  - Low (`pending`):
    - `BUG-0079` — `assert_security_audit_workflow_invariants` rejects YAML-quoted `if:` guard on install step (`tests/ci_parity.rs:873-883,926-927`).
    - `BUG-0080` — `assert_security_audit_workflow_invariants` accepts `cargo audit` failure suppression (`|| true`, `; true`) and `continue-on-error: true` (`tests/ci_parity.rs:1176-1181,1227-1231`).
    - `BUG-0081` — `assert_security_audit_workflow_invariants` drops steps when YAML sequence aligns at column 4 (`tests/ci_parity.rs:1013-1035`).
- **Deferred steps to re-split:** none.
- **Amendments:** none.
- **Decisions for user:**
  1. Confirm closing `BUG-0077` and `BUG-0078`.
  2. Decide whether to push Phases 27–28 to GitHub now for live `CI` + `Release` verification (parking low-severity `BUG-0079`–`BUG-0081`), or address `BUG-0079`–`BUG-0081` first.
