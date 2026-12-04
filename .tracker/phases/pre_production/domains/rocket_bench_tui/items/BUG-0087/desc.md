## Problem Description
Two defects affect the Keyboard Help modal (`?`):
1. **Formatting & alignment**: The two-column layout (`Navigation`/`Editing & Canvas` vs `Zoom`/`Sync & Display`/`General`) has uneven spacing, descriptions crowd or touch the right border (e.g., `r / S Pull status from active adapters`), and `[Esc/?/Enter/q] Close` is awkwardly aligned.
2. **Canvas/connection bleed-through**: Underlying Snap Grid elements (component card borders, card text, vertical/horizontal connection lines, and arrowheads) bleed through and overwrite the modal interior and borders, corrupting readability.

## Reproduction Steps
1. Inspect `src/tui`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `src/tui`
