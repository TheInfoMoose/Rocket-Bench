## Problem Description
Phase 28 review finding #3 (regression, origin: coder): tests/ci_parity.rs:1013-1035 matches 4-space-indented sequence items (    - name: ...) as is_job_key, resetting in_steps = false and skipping all step lines in security-and-scripts: (at e367a07, 6-space keys under a column-4 dash were still parsed).

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
