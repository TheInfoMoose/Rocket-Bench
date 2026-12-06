## Problem Description
In src/tui/app/mod.rs, src/tui/ui.rs, and tests/e2e.rs, add unit and E2E tests covering +/- column scaling at 80x24 when both side columns compete for side_budget (excess > 0) and after shrinking 140x36 -> 60x24, asserting + never shrinks the focused pane and status_message matches actual rendered column width.

## Reproduction Steps
1. Inspect `src/tui`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `src/tui`
