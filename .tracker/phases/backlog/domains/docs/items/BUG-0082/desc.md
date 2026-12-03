## Problem Description
Phase 29 review F1 (synthetic/test-only, origin: plan). tests/ci_parity.rs:940-941,1043-1056,1295-1304 only checks step-level shell: keys; root or job-level defaults.run.shell under security-and-scripts is skipped and can override the shell for install/audit steps. Fix: reject defaults.run.shell at workflow root and under jobs.security-and-scripts (or parse ci.yml with a YAML parser) with negative tests.

## Reproduction Steps
1. Inspect `crates/docs`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/docs`
