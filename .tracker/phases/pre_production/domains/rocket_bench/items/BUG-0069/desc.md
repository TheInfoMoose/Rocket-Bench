## Problem Description
tests/ci_parity.rs:143-149: assert_release_workflow_invariants matches needs: build and if: startsWith(github.ref, 'refs/tags/v') at any indentation inside publish: instead of restricting to 4-space job-level keys. A step-level if: or run: line inside publish: would satisfy the check even if the job-level tag gate were removed.

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
