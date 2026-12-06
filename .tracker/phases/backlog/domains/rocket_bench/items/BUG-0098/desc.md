## Problem Description
Phase 34 review F-4 (plan, src/cli.rs:528-544): Unlike ComponentCommand::Edit and ConnectCommand::Add, ComponentCommand::Add does not strip pre-existing stale/dangling Contains edges targeting id from other parents, converting a dangling edge into a HierarchyDrift [ERROR].

## Reproduction Steps
1. Inspect `crates/rocket_bench`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/rocket_bench`
