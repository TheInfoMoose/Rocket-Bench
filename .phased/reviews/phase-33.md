# Phase 33 review

Range: `d1fc23340189f8f801ce6ccea78d0376c6d37e6b..98e538721cdaed21a19f492a4323c1993ee20156`

## Independent pass

### Traced
- Full diffs of all 6 changed code files (`src/tui/app/actions.rs`, `src/tui/app/mod.rs`, `src/tui/app/state.rs`, `src/tui/canvas.rs`, `src/tui/ui.rs`, `tests/e2e.rs`) and surrounding code in `src/tui/style.rs`.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (all 200 lib unit tests, 22 `ci_parity`, 20 `e2e`, and 11 `regression` tests pass).
- Boundary widths (`0..=140`) for `column_layout_for`, `trim_pair_toward_floor`, `render_top_utility_bar`, `render_header`, `width_border_hint`, and Help modal (`< 80` and `>= 80`).
- Arrowhead replacement (`▶`/`◀`/`▼`/`▲` -> `>`/`<`/`v`/`^`) across routing, corridor merging, label placement, and remaining Unicode glyphs.
- Sensitive data scan across all diffs (only reserved placeholders `testuser@example.com` and `/tmp/example-project`).

### Findings

1. **`src/tui/app/state.rs:144-186` (`scale_list_by` and `scale_detail_by`) — `new defect`**
   - **Trigger:** Both side columns have positive width deltas competing for `side_budget = area.width - min_canvas` (`excess > 0` in `column_layout_for`), and the user presses `+`/`=` on one of the side columns. Concrete reproductions:
     - At `80x24` (`base_left=15, base_right=20, side_budget=60`): widen List to max (`list_width_delta=25`, rendered `40/20/20`), Tab to Detail, press `+` (`candidate=4`). `column_layout_for(80, 25, 4)` trims `(40, 24)` to `(37, 23)` and stores `detail_width_delta=3` with `status_message = "Details width: 23 cols"`, leaving `list_width_delta=25`. On the next `ui::render`, `column_layout_for(80, 25, 3)` sees `excess=3` again and trims `(40, 23)` to `(38, 22)`.
     - At `80x24`: widen Detail to max (`detail_width_delta=20`), Tab to List and press `+` 4 times (`list_width_delta=11`, rendered `24/20/36`, status says `"Components width: 26 cols"`). Tab back to Detail (rendered at `36` cols) and press `+`: `column_layout_for(80, 11, 24)` gives `[24, 20, 36]`, `achieved=16`, storing `(11, 16)` and `"Details width: 36 cols"`. Next `ui::render` calls `column_layout_for(80, 11, 16)` (`excess=2`), rendering `[26, 20, 34]`.
     - After terminal shrink: widen both panels to max at `140x36` (`deltas=(26, 30)`), resize terminal to `60x24` (`base_left=14, base_right=18, side_budget=40`; rendered `[19, 20, 21]`), then press `+` on List. `scale_list_by` stores `list_width_delta=5` and `"Components width: 19 cols"`; next `ui::render` calls `column_layout_for(60, 5, 30)` (`excess=9`), rendering `[17, 20, 23]`.
   - **Effect:** Because `scale_list_by` and `scale_detail_by` write the post-trim width delta back into only the active column while leaving the opposing column's untrimmed excess delta intact, `column_layout_for` double-trims on the subsequent `render()`. `status_message` displays a stale/wrong column width that disagrees with the rendered pane width, and pressing `+` (widen) can actively **shrink** the focused column while widening the unfocused column.

2. **`src/tui/app/mod.rs:1676-1743`, `src/tui/ui.rs:3244-3342`, `tests/e2e.rs:2307-2443` — `test defect`**
   - **Trigger:** All three new focus-aware scaling tests only exercise `+`/`-` when `left_w + right_w <= side_budget` (`excess == 0`): `scale_keys_are_focus_aware_for_list_canvas_and_detail` sets `last_body_width = Some(80)` with `list_width_delta = 4` (`19 + 40 = 59 <= 60`) and never renders or compares `status_message` to rendered widths; `render_focus_aware_column_scaling_updates_rendered_borders_and_hints` narrows List to `10` cols before widening Detail; `e2e_focus_aware_column_width_scaling_and_canvas_zoom` widens both panels to `30 + 38 = 68 <= 100` at `120x30` and renders at `60x24` without pressing `+`/`-` after the shrink.
   - **Effect:** The suite passes while Finding 1 (double-trimming, status/render width mismatch, and `+` shrinking a focused pane under budget contention or post-shrink resizing) goes undetected.

### Not checked
- Interactive live terminal emulator rendering across VTE/Alacritty/Kitty/iTerm2/Windows Terminal (verified via `TestBackend` buffer inspection and ASCII codepoint invariants only).
- Visual inspection of real-time terminal resize events in `src/tui/terminal.rs` (unchanged in this phase).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step-by-step contract verification
- **STEP 33A (`TASK-0172`, `1b1acaf`, `Advances: BUG-0092`):** Met. Replaced `'▶'`, `'◀'`, `'▼'`, `'▲'` with `'>'`, `'<'`, `'v'`, `'^'` in `is_arrow`, `primary_edge_endpoints`, `candidate_end_anchors`, `compute_label_pos_avoiding`, and `alternate_label_candidates`; preserved `forbidden_canvas_chars` in `src/tui/ui.rs`; updated existing assertions and added `horizontal_and_vertical_arrows_use_single_cell_ascii_and_keep_borders_aligned`.
- **STEP 33B (`TASK-0173`, `cc7bace`, `Advances: BUG-0093`, subsumes backlog `BUG-0091`):** Met. Moved `r/S sync` and `push` inline into `render_top_utility_bar` (`y = 0`, 34-col threshold with 3-space cluster gap before `settings  ? help `), unified `render_header` width tiers on full `inner_w`, verified `GAPS: 1` across `16..=22` cols, and added `render_top_utility_bar_places_sync_and_push_inline_left_of_settings_and_help`.
- **STEP 33C (`TASK-0174`, `59efa13`, `Advances: FEAT-0015`):** Met written contract verbatim (`column_layout_for`, 6 exported constants, `App` fields, `scale_focused_up`/`scale_focused_down`, layout unit test). However, the contract itself introduced **Independent Finding #1** (see Origins below).
- **STEP 33D (`TASK-0175`, `77dee8f`, `Advances: FEAT-0015, TASK-0177`):** Met after two deferrals/restages (`59e30a2` added `src/tui/ui.rs` test-only update for `TASK-0177` to `ALLOWED_FILES`; `6477ea6` restaged after snapshot reset). Wired `+`/`=`/`-` in `src/tui/app/actions.rs`, updated existing zoom tests across `src/tui/app/mod.rs`, `src/tui/canvas.rs`, `src/tui/ui.rs`, and `tests/e2e.rs` without touching production code in `src/tui/ui.rs`, and added `scale_keys_are_focus_aware_for_list_canvas_and_detail` + `e2e_focus_aware_column_width_scaling_and_canvas_zoom`.
- **STEP 33E (`TASK-0176`, `3914435`, `Advances: FEAT-0015`):** Met after two cascade deferrals (`PRE_GATE` waited on `33D`). Added `width_border_hint` (`>= 13` -> `" +/- width "`, `7..=12` -> `" +/- "`, `< 7` -> omitted) to `render_component_list` and `render_detail_panel`, updated `ModalState::Help` narrow/wide rows 0–2 (`Zoom & Width`), updated existing UI tests, and added `render_focus_aware_column_scaling_updates_rendered_borders_and_hints`.
- **Scope adherence & deferrals/amendments:** All 5 committed steps stayed strictly inside their `ALLOWED_FILES`. Zero files in `.phased/amendments/`. Deferrals `.phased/deferred/33D.md` and `33E.md` were both resolved and completed within Phase 33 — no open deferred steps remain.

### Nebulous lifecycle stage check
- `neb --root /srv/devshare/Rocket-Bench stage --json`: `active_phase = "pre_production"` (281 total / 271 completed / 10 non-closed); `production` = 0 items; `post_production` = 0 items; `backlog` = 6 pending items (`BUG-0082`–`BUG-0085`, `BUG-0090`, `BUG-0091`).
- `STEPPED_IMPLEMENTATION_PLAN.md` has no `**Nebulous stage:**` header yet and `git tag -l` has no release tags (`v0.1.0` not tagged yet).
- **Assessment:** Overdue for **`pre_production` -> `production`**. Rocket Bench completed 33 execution phases (full CLI, TUI, `.rocket/` architecture, `nebulous` adapter, CI/Release workflows) and is in active feature implementation (`FEAT-0015` just shipped; `FEAT-0016` and `FEAT-0017` are pending feature work ahead of `v0.1.0`). Not yet ready for `post_production` (no `v0.1.0` tag and pending feature items remain).
- Carryover items to move if transitioning `pre_production` -> `production`: `FEAT-0007`, `FEAT-0008`, `FEAT-0009`, `FEAT-0010`, `FEAT-0016`, `FEAT-0017`.

### Rocket Bench hierarchy check
- `cargo run --quiet -- --path /srv/devshare/Rocket-Bench audit --strict` exited `0` with `No audit findings.` (zero `[ERROR]` and zero `[WARN] HierarchyDrift`).
- `.rocket/components/rocket_bench_tui.toml` still lists `FEAT-0015`, `BUG-0092`, and `BUG-0093` as `pending` until `rktb pull` runs post-approval.

### Independent finding origins
1. **Finding #1 (`scale_list_by` / `scale_detail_by` double-trimming & delta-render desync):** Origin = **`plan`**. `STEP 33C` Contract & Behavior item 2 explicitly specified storing `achieved = new_cols[i].width - base_cols[i].width` into only the scaled column's delta while leaving the opposing column's delta untouched, overlooking that `column_layout_for` re-trims proportionally when `excess > 0`.
2. **Finding #2 (missing contention / post-shrink scaling test coverage):** Origin = **`plan`**. `STEP 33D` and `STEP 33E` `Tests:` specifications only exercised non-contending deltas (`excess == 0`) and did not verify `status_message` against rendered column widths or post-shrink `+`/`-` presses.

## Finding Triage Cards

### Card 1 — `scale_list_by` / `scale_detail_by` double-trimming and status/render width desync under `side_budget` contention
- **Class:** `new defect`
- **Origin:** `plan`
- **Location:** `rocket_bench_tui` — `src/tui/app/state.rs:144-186`
- **Impact:** Concrete runtime UX defect. Whenever both `Components` and `Component Details` have positive width deltas exceeding `area.width - min_canvas` (e.g., widening both panels on an `80`-col terminal, or resizing from `140` down to `60` cols and pressing `+`), `status_message` reports the wrong column width and pressing `+` (widen) can actively shrink the focused panel while widening the unfocused panel.
- **Fix sketch:** In `scale_list_by` and `scale_detail_by`, compute the current rendered widths `cur_cols = column_layout_for(area, self.list_width_delta, self.detail_width_delta)`, step the focused column from its rendered width (or rebalance the opposing delta against `side_budget`), and normalize **both** `self.list_width_delta` and `self.detail_width_delta` from the resolved `new_cols` so `column_layout_for(area, list_width_delta, detail_width_delta)` is idempotent on the next frame and `status_message` always matches the rendered width. Blast radius: `src/tui/app/state.rs` (plus tests).
- **Recommended disposition:** `[next-phase]` (`bug`, `medium`, scope `rocket_bench_tui`) — concrete interactive defect directly in newly shipped `FEAT-0015`.

### Card 2 — Focus-aware scaling tests miss `side_budget` contention (`excess > 0`), post-shrink scaling, and `status_message` parity
- **Class:** `test defect`
- **Origin:** `plan`
- **Location:** `rocket_bench_tui` — `src/tui/app/mod.rs:1676-1743`, `src/tui/ui.rs:3244-3342`, `tests/e2e.rs:2307-2443`
- **Impact:** `synthetic/test-only` gap — allows Card 1 to pass CI undetected.
- **Fix sketch:** Add unit and E2E cases exercising `+`/`-` at `80x24` with both side panels competing for `side_budget` (`excess > 0`) and after shrinking `140x36` -> `60x24`, asserting `+` never shrinks the focused column and `status_message` matches actual rendered column width. Blast radius: `src/tui/app/mod.rs`, `src/tui/ui.rs`, `tests/e2e.rs`.
- **Recommended disposition:** `[next-phase]` (`task`, `low`, scope `rocket_bench_tui`) — pairs directly with Card 1's fix so regression tests ship alongside the fix.

## Handoff

- **Verdict:** Conditional Pass — `STEP 33A`–`33E` complete (`cargo fmt`/`clippy`/`test` + `rktb audit --strict` green); 1 runtime defect and 1 companion test gap filed for next phase.
- **Nebulous stage:** `production` (transitioned `pre_production` -> `production`; moved carryover `FEAT-0007`, `FEAT-0008`, `FEAT-0009`, `FEAT-0010`, `FEAT-0016`, `FEAT-0017`; `pre_production` 275/275 complete).
- **Closed items:** `BUG-0092`, `BUG-0093`, `BUG-0091` (backlog, subsumed by `STEP 33B`), `TASK-0177`, `FEAT-0015`.
- **Filed `next-phase` items (`production/rocket_bench_tui`, `pending`):**
  - `BUG-0094` (`medium`): `scale_list_by` / `scale_detail_by` double-trim and desync `status_message` under `side_budget` contention or post-shrink resizing (`src/tui/app/state.rs:144-186`).
  - `TASK-0178` (`low`): add `side_budget` contention (`excess > 0`), post-shrink (`140x36` -> `60x24`), and `status_message` parity scaling tests (`src/tui/app/mod.rs`, `src/tui/ui.rs`, `tests/e2e.rs`).
- **Filed `backlog` items:** None (`BUG-0082`–`BUG-0085`, `BUG-0090` remain parked in `backlog`).
- **Deferred steps to re-split:** None (`33D` and `33E` were restaged and completed in Phase 33).
- **Notes for next `phase-plan`:** Add `**Nebulous stage:** \`production\`` to the `STEPPED_IMPLEMENTATION_PLAN.md` header; pending `production` items are `BUG-0094`, `TASK-0178` (`rocket_bench_tui`), `FEAT-0016` (`rocket_bench`), and `FEAT-0017` (`rocket_bench_audit`).
