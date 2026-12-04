## Problem Description
Relocate and reorganize TUI keybind menu items from the bottom bar into a structured, domain-clustered layout:
- **New right-aligned field above existing top bar**: Add `settings` and `? help`.
- **Existing top bar (right-aligned)**: Move `r/S sync` and `push` to the right side of the `ROCKET BENCH :: ...` top bar.
- **Snap Grid border line**: Move `+/- zoom` and `filter` onto the `Snap Grid` panel border line.
- **Bottom bar**:
  - Keep `Tab focus` in place on the left.
  - Cluster remaining items by domain — component card actions (`new`, `edit`, `view md`, `move`) followed by connection/hierarchy actions (`conn`, `add sub`, `Edit edge`): `new   edit   view md   move  conn   add sub   Edit edge`.
  - Move `quit` to the far right of the bottom bar, right-aligned with clear visibility (e.g., `[q] quit` or bold).

## Reproduction Steps
1. Inspect `src/tui`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `src/tui`
