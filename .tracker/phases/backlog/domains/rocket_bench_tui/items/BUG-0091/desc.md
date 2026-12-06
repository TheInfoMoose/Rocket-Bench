## Problem Description
In src/tui/ui.rs:234-280 (render_header), the outer check inner_w > right_w + 1 reserves 16 columns for r/S sync / push even when left_budget < gaps_w, collapsing GAPS: N to '...'..'GAPS:...' at widths 17..=(15+gaps_w) whereas width 16 omits right_spans and displays GAPS: N in full. Fix: guard the right-keybind branch with inner_w >= right_w + 1 + gaps_w and add a 17..=22 width test.

## Reproduction Steps
1. Inspect `crates/rocket_bench_tui`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/rocket_bench_tui`
