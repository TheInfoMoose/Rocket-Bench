## Problem Description
Currently settings and ? help are rendered on the top utility row (render_top_utility_bar) while r/S sync and push are right-aligned directly below them on the header row (render_header), causing all four items to stack in the top-right corner. Keep settings and ? help at the far right, and place r/S sync and push inline on the same row to their left (either immediately left of settings/? help or centered on that row to the left, similar to new/edit/etc. on the bottom bar). Update header width budgeting and UI tests in src/tui/ui.rs accordingly.

## Reproduction Steps
1. Inspect `src/tui`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `src/tui`
