## Problem Description
In src/tui/terminal.rs:107-200 (parse_editor_command, suspend_for_editor), STEP 31D unconditionally replaced 'vi' with 'nano' when EDITOR is unset/blank/unclosed-quote. On minimal Linux/macOS/BSD hosts lacking nano, pressing v fails with ErrorKind::NotFound instead of falling back to POSIX vi. Fix: keep nano as default and fall back to vi in suspend_for_editor only when EDITOR used the default fallback and spawning nano returns NotFound.

## Reproduction Steps
1. Inspect `crates/rocket_bench_tui`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/rocket_bench_tui`
