## Problem Description
In src/tui/ui.rs:975-1065 (render_modal, ModalState::Help), STEP 31F grew right_rows from 13 to 15 rows, pairing 42-col/36-col left_rows[13] (' c ... Connect (A depends on B)') with right_rows[13] ('q      Quit'). Because format!('{l_text:<left_col_width$}') pads without truncating, 'q      Quit' is shifted 8 columns right of 'Enter' and 'Ctrl+C' at every terminal width. Also align the 'Ctrl+L / F5' description offset and verify <80 right padding while keeping 'Connect (A depends on B)' intact (asserted by render_help_modal_clarifies_connect_dependency_direction).

## Reproduction Steps
1. Inspect `src/tui`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `src/tui`
