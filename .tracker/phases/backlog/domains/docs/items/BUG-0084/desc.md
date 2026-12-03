## Problem Description
Phase 29 review F3 (synthetic/test-only, origin: pre-existing). tests/ci_parity.rs:869-871,975-979,1075-1084 accepts folded block scalar headers (>, >-, >+) and strips # comment lines before pushing cargo audit --deny warnings. In YAML, folded scalars join lines with spaces, so a leading # line comments out the entire command and exits 0. Fix: reject folded block scalars on install/audit steps or fold newlines before comment stripping.

## Reproduction Steps
1. Inspect `crates/docs`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/docs`
