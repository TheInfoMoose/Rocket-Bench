## Problem Description
Rename remaining cosmetic 'rf' test fixture identifiers to 'rktb':
- src/tui/terminal.rs:568-569 (/tmp/rf_demo -> /tmp/rktb_demo)
- tests/e2e.rs:1379 ("rf-e2e" -> "rktb-e2e")

## Reproduction Steps
1. Inspect `scripts`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `scripts`
