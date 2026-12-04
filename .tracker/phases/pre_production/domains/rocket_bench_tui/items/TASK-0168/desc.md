## Problem Description
STEP 31F spec gap: STEP 31F explicitly drops `? help` from the bottom footer bar (relocating it to the top utility bar) and runs `cargo test --workspace` in POST_GATE, but `tests/regression.rs` is outside ALLOWED_FILES (`src/tui/ui.rs`, `src/tui/canvas.rs`). `regression_tui_narrow_terminal_renders_cleanly_with_help_and_footer` asserts `footer_row.contains("? help")` on row 23 instead of checking the top utility row (row 0). Location: `tests/regression.rs:871-875`.
Lapse: L2 file outside ALLOWED_FILES
Kind: scope-lapse
Found during: STEP 31F (Neon)

## Reproduction Steps
n/a (spec gap)

## Fix Log & Agent Notes
