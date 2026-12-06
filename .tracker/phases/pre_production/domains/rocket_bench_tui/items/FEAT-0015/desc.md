## Problem Description
Add width scaling to the Components (FocusColumn::List) and Component Details (FocusColumn::Detail) columns. Suggested implementation: associate the zoom keys (+/= and -) with the currently focused column so pressing + or - when Components or Component Details is focused expands or contracts that column's width respectively (within usable min/max bounds). Snap Grid zoom behavior (Compact/Normal/Expanded) remains the same except it now requires FocusColumn::Canvas to be focused. Update keybind hints and Keyboard Help modal accordingly.

## Reproduction Steps
1. Inspect `src/tui`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `src/tui`
