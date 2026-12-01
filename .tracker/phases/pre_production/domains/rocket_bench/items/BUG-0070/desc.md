## Problem Description
tests/ci_parity.rs:254-299: Test name implies a missing publish: job check, but only tests reordered publish: before build: and missing needs: build, and catch_unwind(...).is_err() does not assert the panic message.

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
