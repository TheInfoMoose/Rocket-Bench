## Problem Description
Phase 34 review F-3 (coder, src/cli.rs:577,731,764,780,788,791): Multi-file rollback Results in ComponentCommand::{Add, Edit, Remove} are ignored via let _ = ..., unlike ConnectCommand::{Add, Remove} (src/cli.rs:880-887,950-957) which attach rollback failures to the returned RbError::Io.

## Reproduction Steps
1. Inspect `crates/rocket_bench`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/rocket_bench`
