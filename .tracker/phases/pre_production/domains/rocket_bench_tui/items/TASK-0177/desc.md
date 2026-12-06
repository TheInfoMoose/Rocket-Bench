## Problem Description
STEP 33D spec gap: STEP 33D routes `+`/`=`/`-` in `App::handle_key` to `scale_focused_up`/`scale_focused_down` and lists `src/tui/ui.rs` in `FORBIDDEN_SCOPE`, but `tui::ui::tests::render_component_list_shows_expand_collapse_indicators_and_nested_indentation` (`src/tui/ui.rs:2075`) calls `app.handle_key(KeyEvent::new(KeyCode::Char('+'), KeyModifiers::NONE))` while focused on `FocusColumn::List` expecting canvas zoom to `Normal` so `expanded_one.contains("bus_worker")` passes. With focus-aware scaling, `+` on `List` widens the list column instead of zooming the canvas, causing `cargo test --workspace` to fail at `src/tui/ui.rs:2117`. Suggested fix: replace line 2075 with `app.zoom_in()` (or `Tab` to `Canvas` before `+`). Location: `src/tui/ui.rs:2075`.
Lapse: L2 file outside ALLOWED_FILES
Kind: scope-lapse
Found during: STEP 33D (Neon)

## Reproduction Steps
n/a (spec gap)

## Fix Log & Agent Notes
