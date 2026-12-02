## Problem Description
In tests/ci_parity.rs:669-689,735-741, parse_semver_core splits on ['-', '+'] and compares only (major, minor, patch) >= (0, 18, 2). A pre-release version such as 0.18.2-alpha.1 (which sorts below 0.18.2 in SemVer) would falsely pass ci_parity_cargo_lock_excludes_flagged_rustsec_crates. Reject pre-release suffixes when core == (0, 18, 2) or parse full SemVer precedence.

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
