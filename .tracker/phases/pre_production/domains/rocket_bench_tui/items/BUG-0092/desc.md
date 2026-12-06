## Problem Description
Component borders are still shifting right when horizontal connections exist on the same row. Each subsequent component card and connection shifts the following card's right border (|) and the Component Details panel border further to the right on rows aligned with connection arrows. Likely caused by ambiguous/2-cell terminal rendering width of Unicode triangle arrowhead glyphs (▶, ◀, ▼, ▲) in src/tui/canvas.rs while ratatui counts them as 1 cell wide. Affects component cards and Component Details border across zoom scales.

## Reproduction Steps
1. Inspect `src/tui`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `src/tui`
