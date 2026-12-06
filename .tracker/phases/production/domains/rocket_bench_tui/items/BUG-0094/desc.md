## Problem Description
In src/tui/app/state.rs:144-186, scale_list_by and scale_detail_by store achieved = new_cols[i].width - base_cols[i].width back into only the active column delta while leaving the opposing delta untouched. When both side columns have positive deltas exceeding side_budget (e.g., widening both panels at 80x24, or resizing 140x36 -> 60x24 then pressing +), column_layout_for proportionally trims both columns again on the next render: status_message disagrees with the rendered width and pressing + can shrink the focused pane while widening the unfocused pane. Fix by computing current rendered widths, stepping the focused column, and normalizing both list_width_delta and detail_width_delta from resolved new_cols.

## Reproduction Steps
1. Inspect `src/tui`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `src/tui`
