## Problem Description
Phase 29 review F4 (synthetic/test-only, origin: pre-existing). tests/ci_parity.rs:1043-1056 rejects step-level if: on the Security audit step and job-level continue-on-error: on security-and-scripts:, but ignores job-level if: (e.g. if: false) under security-and-scripts:, allowing the entire audit job to be skipped while passing parity tests. Fix: panic when in_security_job && is_job_key && trimmed.starts_with("if:") and add a negative test.

## Reproduction Steps
1. Inspect `crates/docs`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/docs`
