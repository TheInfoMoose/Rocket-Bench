## Problem Description
In src/tui/ui.rs:1550-1668 and 2354-2546, extend render_help_modal_blocks_canvas_bleed_through_and_keeps_right_padding to assert right-column x-coordinate alignment and <80 col rendering, and extend render_reorganized_keybind_bars_across_header_canvas_and_footer to assert MODE and GAPS preservation on <80 cols and long project names.

## Reproduction Steps
1. Inspect `src/tui`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `src/tui`
