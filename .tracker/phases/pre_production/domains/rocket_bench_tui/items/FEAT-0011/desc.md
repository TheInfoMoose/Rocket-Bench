## Problem Description
Provide a keybind/action to force a full TUI view and terminal buffer refresh (clear + full redraw) so users can recover on demand from visual artifacts, terminal resize glitches, or external editor handoff residue.

## Reproduction Steps
1. Inspect `src/tui`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `src/tui`
