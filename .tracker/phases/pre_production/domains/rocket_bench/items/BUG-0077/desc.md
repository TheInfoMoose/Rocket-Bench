## Problem Description
Phase 27 review finding #1 (regression, origin: plan): tests/ci_parity.rs:911-931 replaced the whole-workflow !ci_content.contains("checks: write") check with a job-level permissions: check gated behind if !in_security_job. Adding permissions: write-all or permissions: checks: write to jobs.check or jobs.linux-git-build in .github/workflows/ci.yml now passes all parity tests. Reject job-level permissions: across all jobs in ci.yml (none of ci.yml's jobs require elevated permissions).

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
