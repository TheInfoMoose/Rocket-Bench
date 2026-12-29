## Problem Description
docs/cli.md:134-137 lists only exit codes 0 and 1 and attributes invalid arguments to exit code 1. In src/main.rs:7, clap::Parser::parse() exits with status 2 on CLI syntax/flag errors, while exit code 1 is used for runtime errors (RbError::InvalidArgument, I/O/validation/adapter failures, or failed audit --strict/--fail-on-warnings). Add exit code 2 and clarify exit code 1.

## Reproduction Steps
1. Inspect `crates/docs`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/docs`
