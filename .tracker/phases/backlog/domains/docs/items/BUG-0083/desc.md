## Problem Description
Phase 29 review F2 (synthetic/test-only, origin: pre-existing). tests/ci_parity.rs:944-952,1130-1137 discards indented continuation lines (indent > step_key_col) outside run_block_col/with_block_col, so multi-line plain scalars like 'run: cargo audit --deny warnings\n  || true' or 'if: ... != '\''true'\''\n  && false' pass validation. Fix: track active scalar key and append/reject continuations, or migrate tests/ci_parity.rs to a real YAML parser.

## Reproduction Steps
1. Inspect `crates/docs`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/docs`
