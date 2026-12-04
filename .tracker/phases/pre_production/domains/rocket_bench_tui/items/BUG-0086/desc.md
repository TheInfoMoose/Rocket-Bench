## Problem Description
Horizontal and vertical orthogonal connection lines and their intersections cut through component card borders and interiors, collide with card text and edge labels, and corrupt rendering across the TUI Snap Grid workspace. Confirmed across all three zoom scales: `Expanded` (8x6), `Normal` (9x8), and `Compact` (13x11).

## Reproduction Steps
1. Inspect `src/tui`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `src/tui`
