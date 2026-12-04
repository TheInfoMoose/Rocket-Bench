## Problem Description
In src/tui/ui.rs:233-280 (render_header), reserving 16 cols for right-aligned 'r/S sync  push ' shrinks left_budget to 64 at 80 cols. render_header drops MODE completely when title+mode+gaps > left_budget (80 cols with >=21-char project name, or <=74 cols with 'Example Project') and truncates 'title | GAPS: N' as a single string with header_style when title+3+gaps > left_budget (80 cols with >=44-char name), chopping off GAPS: N and losing bold red gap_style. Fix: reserve budget for GAPS (preserving gap_style) and MODE first and truncate only title_text.

## Reproduction Steps
1. Inspect `src/tui`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `src/tui`
