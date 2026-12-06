# Phase 32 review

Range: `265dae8e6a91ce3281ca23a3d7bc96edf6d261d6..b1fce89ddb876c52602c7e7d4e6dc3334243817b`

## Independent pass

### Findings

1. **`src/tui/ui.rs:234-280` — `render_header` truncates `GAPS: N` across widths `17..=(15 + gaps_w)` while width `16` displays it in full** (`new defect`)
   - **Trigger:** Render the TUI header at any terminal width `w` in `17..=(right_w + gaps_w)` (i.e. `17..=22` for single-digit gap counts where `right_w = 15`, `gaps_w = 7`; `17..=23` for 2-digit gap counts; etc.).
   - **Effect:** Because the outer branch checks `if inner_w > right_w + 1` (`inner_w >= 17`) rather than requiring `left_budget >= gaps_w` (`inner_w >= right_w + 1 + gaps_w`), it reserves 16 columns for `r/S sync  push ` and leaves `left_budget = 1..=(gaps_w - 1)`. The inner `else` branch then calls `truncate_text(&gaps_text, left_budget)`, collapsing `"GAPS: 1"` into `"…"` (at width 17) through `"GAPS:…"` (at width 22) and hiding the gap count. One column narrower at width `16`, the outer `else` drops `right_spans` and displays `" ROCK… | GAPS: 1"` in full. The new test `render_header_preserves_mode_and_gap_alert_on_narrow_and_long_names` tests widths `40` and `16`, jumping over `17..=22`.

2. **`src/tui/ui.rs:263-270` & `src/tui/ui.rs:289-296` — `render_header` renders a content-free `"… | "` or `" … | "` title prefix at two narrow boundary widths** (`new defect`)
   - **Trigger:** Render the header when `left_budget` is `4 + gaps_w` or `5 + gaps_w` (widths `27..=28` for 1-digit gaps) or in the outer `else` when `inner_w` is `4 + gaps_w` or `5 + gaps_w` (widths `11..=12` for 1-digit gaps).
   - **Effect:** `title_text` begins with a leading space (`" ROCKET BENCH :: ..."`). With `max_width = 1`, `truncate_text` returns `"…"` (rendering `"… | GAPS: 1"`); with `max_width = 2`, `truncate_text` takes only the leading space plus ellipsis (rendering `" … | GAPS: 1"`). Four to five columns are spent on punctuation without showing any character of the title. (The `GAPS: N` alert itself remains intact and styled.)

### Traced & Clean
- **`render_header` (`src/tui/ui.rs:187-317`):** Verified all 5 width branches, integer subtraction bounds (no underflow), `pad` calculation (`left_w + right_w < inner_w` whenever `inner_w > right_w + 1`), `overflow_status` fallback on `y = 2`, and `MODE` + `GAPS` preservation across widths `55..=200` (with `Example Project`), `80x24` with long project names, and `23..=54`. No regressions vs. `<base>`.
- **`fit_display_width` (`src/tui/ui.rs:840-848`) & `ModalState::Help` (`src/tui/ui.rs:1007-1117`):** Verified exact character widths of all 15 left and 15 right rows in both narrow (`< 80`, `left_col_width = 28`, max line width `53`, popup width `57` for `w >= 59`, wrap-free for `w >= 57`) and wide (`>= 80`, `left_col_width = 34`, max line width `75`, popup width `78`, wrap-free with 1 trailing space before right border). Right column aligns cleanly at `left_col_width + 2`, right descriptions align at `+7` on every key row, and `c  Connect (A depends on B)` no longer pushes `q  Quit` right. No regressions vs. `<base>` (narrow wrap-free threshold improved from `68` to `57`).
- **Tests (`src/tui/ui.rs:1607-1829, 2704-2876`):** No existing assertions weakened or deleted. New tests exercise the real `render` and `handle_key('?')` paths and assert exact buffer cells, alert styling, modal borders, row height, and column x-coordinates.
- **Static & Test Gates:** `cargo test --workspace` (all unit, `ci_parity`, `e2e`, `regression`, and doc tests pass), `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo fmt --all -- --check` all exited `0`.
- **Sensitive Data:** None found in changed code or tests.

### Not Checked
- Live interactive terminal rendering across terminal emulators (only verified via `ratatui::backend::TestBackend` and manual column-width tracing).
- Multi-codepoint grapheme clusters / ZWJ emoji sequences in project names (pre-existing `.chars()` iteration inside `truncate_text`).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step Compliance
- **`STEP 32A` (`TASK-0170`, `bb2cc36`, `Advances: BUG-0088`):** **PASS.** Strictly inside `ALLOWED_FILES` (`src/tui/ui.rs`, `rocket_bench_tui`). Preserves `< 80` (`left_col_width = 28`) and `>= 80` (`left_col_width = 34`) 15-row layouts (`centered_rect(78, 19, area)` at `80x24`), fits every `left_rows` entry `<= left_col_width` while keeping `"Connect (A depends on B)"` intact and enforcing column width via `fit_display_width`, aligns every right-column key prefix to 7 columns (`"^L/F5  Refresh view"`), keeps `< 80` right rows `<= 23` cols (`"r / S  Pull sync status"`), keeps `>= 80` verbatim descriptions, and adds both required test updates (`render_help_modal_aligns_right_column_across_narrow_and_wide_widths` and right-column x-coordinate equality in `render_help_modal_blocks_canvas_bleed_through_and_keeps_right_padding`).
- **`STEP 32B` (`TASK-0171`, `cd18c0e`, `Advances: BUG-0089, TASK-0169`):** **PASS.** Strictly inside `ALLOWED_FILES` (`src/tui/ui.rs`, `rocket_bench_tui`). Implements all four `inner_w > right_w + 1` width tiers and the `inner_w <= right_w + 1` ultra-narrow fallback verbatim as specified, preserves `gap_style` without concatenating `title_text` and `gaps_text`, extends `render_reorganized_keybind_bars_across_header_canvas_and_footer` with `MODE: Navigate`, and adds `render_header_preserves_mode_and_gap_alert_on_narrow_and_long_names` covering sub-cases `(a)`–`(d)`.
- **Boundary Alignment (`.rocket/`):** All changes are confined to `src/tui/ui.rs` (`rocket_bench_tui`). No deferrals, no amendments, no unrequested edits.

### Independent Findings — Origin Assignment
1. **Finding #1 (`src/tui/ui.rs:234-280`, `GAPS: N` truncated across widths `17..=(15 + gaps_w)`):** **Origin: `plan`.** `STEP 32B` Contract item 1 explicitly specified `inner_w > right_w + 1` (`left_budget = inner_w - right_w - 1`) with fallback `truncate_text(&gaps_text, left_budget)`, causing widths `17..=(15 + gaps_w)` to keep 15-col `r/S sync  push ` at the cost of truncating `GAPS: N`, while width `16` drops `right_spans` and displays `GAPS: N` in full. Not withdrawn.
2. **Finding #2 (`src/tui/ui.rs:263-270, 289-296`, content-free `"… | "` / `" … | "` prefix at widths `11..=12` and `27..=28`):** **Origin: `plan`.** `STEP 32B` Contract items 1c and ultra-narrow fallback explicitly specified `4 + gaps_w` (`1` title col + `" | "` + `gaps_w`), overlooking the leading space in `" ROCKET BENCH :: ..."` which yields `"…"` at `max_width == 1` and `" …"` at `max_width == 2`. Not withdrawn.

### Duplicate Check (Read-Only `neb list --json`)
- No existing pending/open `neb` items match Finding #1 or Finding #2.
- `Advances:` items proposed for closure: `BUG-0088`, `BUG-0089`, `TASK-0169` (all three fully satisfied by `STEP 32A`–`STEP 32B`).

## Finding Triage Cards

### Card 1 — Ultra-narrow header (`17..=(15 + gaps_w)` cols) truncates `GAPS: N` while `16` cols shows it in full
- **Class:** `new defect`
- **Origin:** `plan`
- **Location:** `rocket_bench_tui` (`src/tui/ui.rs:234-280`)
- **Impact:** Real runtime UI discontinuity, but restricted to ultra-narrow terminals (`17..=22` cols for 1-digit gaps, `17..=23` for 2-digit gaps) well below usable 3-column TUI widths (`>= 60` cols).
- **Fix sketch:** Guard the right-keybind branch with `inner_w >= right_w + 1 + gaps_w` (requiring `left_budget >= gaps_w`) so widths `17..=(15 + gaps_w)` fall through to the `right_spans`-omitted branch and display full `GAPS: N`; add a `w = 17..=22` assertion in `src/tui/ui.rs`. Blast radius: `src/tui/ui.rs` only.
- **Recommended disposition:** `[backlog]` (severity: `low`) — Phase 32 is already the single fix sub-phase for Phase 31, and this only affects terminals `< 23` columns wide; parking in `backlog/rocket_bench_tui` avoids sub-phase drift while preserving the defect for future polish.

### Card 2 — Ultra-narrow header (`11..=12` and `27..=28` cols) shows content-free `"… | "` / `" … | "` title prefix
- **Class:** `new defect`
- **Origin:** `plan`
- **Location:** `rocket_bench_tui` (`src/tui/ui.rs:263-270`, `src/tui/ui.rs:289-296`)
- **Impact:** Minor cosmetic quirk at four ultra-narrow widths (`11`, `12`, `27`, `28` cols for 1-digit gaps); `GAPS: N` alert and styling remain intact and no panic/overflow occurs.
- **Fix sketch:** Raise the title-plus-separator threshold from `4 + gaps_w` to `6 + gaps_w` (requiring at least 3 cols so `" R…"` displays at least one title character after the leading space). Blast radius: `src/tui/ui.rs` only.
- **Recommended disposition:** `[drop]` — Negligible cosmetic edge case at `< 29`-column terminals where `GAPS: N` is already preserved intact (or optionally fold into Card 1 in `backlog` if preferred).

## Handoff
- **Verdict:** PASS (`STEP 32A`–`STEP 32B` in `src/tui/ui.rs`; `cargo fmt`, `clippy -D warnings`, and `cargo test --workspace` green).
- **Closed `Advances:` items:** `BUG-0088` (`bb2cc36`), `BUG-0089` (`cd18c0e`), `TASK-0169` (`cd18c0e`).
- **Filed `next-phase` items:** None (`pre_production` pending bug/task queue is now empty).
- **Filed `backlog` items:**
  - `BUG-0091` (`low`, `backlog/rocket_bench_tui`): `render_header` (`src/tui/ui.rs:234-280`) truncates `GAPS: N` across widths `17..=(15+gaps_w)` while width `16` shows it in full.
- **Deferred steps to re-split:** None.
- **Sync:** `.rocket/` updated via `rktb pull` (8 components, 37 tasks, 4 features).
- **Next decision:** Active phase (`pre_production`) has zero remaining pending bugs/tasks; decide whether to start a new feature phase, pull from `backlog` (`BUG-0082`–`BUG-0085`, `BUG-0090`, `BUG-0091`), or push Phases 31–32 for live GitHub Actions verification.
