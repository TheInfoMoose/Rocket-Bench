# Phase 31 review

Range: `7a9297b68afc8a593c26f37e04214db0f4ad0c45..9703436194e747d861dbe565c1bd1ec92b1cca40`

## Independent pass

Static checks run cleanly at HEAD:
- `cargo fmt --all -- --check`: pass
- `cargo clippy --workspace --all-targets -- -D warnings`: pass
- `cargo test --workspace`: pass (193 unit, 22 ci_parity, 19 e2e, 11 regression)

### Findings

1. **`src/tui/ui.rs:975-1065` — Help modal row 13 shifts `"q      Quit"` 8 columns right across all terminal widths (`regression`)**
   - **Trigger:** Press `?` to open Keyboard Help at any terminal width (`< 80`, `80x24`, or `>= 120`).
   - **Effect:** At `<base>`, `right_rows` had 13 rows (`0..=12`), so `left_rows[13]` (`" c                Connect (A depends on B)"`, 42 cols > `left_col_width = 34`; or `" c          Connect (A depends on B)"`, 36 cols > `left_col_width = 28` at `< 80`) paired with `None` and did not affect the right column. Adding `"s      Settings"` and `"Ctrl+L / F5  Refresh view"` expanded `right_rows` to 15 rows (`0..=14`), pairing `left_rows[13]` with `right_rows[13]` (`"q      Quit"`). Because `format!("{l_text:<left_col_width$}")` (line 1062) pads only up to `left_col_width` without truncating, `"q      Quit"` is shifted 8 columns to the right of every other right-column entry (`Enter` above and `Ctrl+C` below) at every width. In addition, the new `"Ctrl+L / F5  Refresh view"` row (line 1042) uses a 13-column key prefix versus the 7-column key prefix used on every other right-column row, and at `60` cols (`< 80` layout) Row 4 (`28 + 2 + 26 = 56`) fills the full `popup_inner_width` (`56`) with zero right padding and wraps below `58` cols.

2. **`src/tui/ui.rs:233-280` — Header drops `MODE` early and truncates `GAPS: N` (losing alert styling) on narrow widths or medium/long project names (`regression`)**
   - **Trigger:** Render the TUI with (a) width `<= 74` cols on the 15-char default `"Example Project"`, (b) width `80` cols with any project name `>= 21` chars, or (c) width `80` cols with a project name `>= 44` chars (or `60` cols with `>= 24` chars).
   - **Effect:** Permanently reserving 16 columns on row 1 for `"r/S sync  push "` shrinks `left_budget` from `78` to `64` at 80 cols. When `title_w + mode_w + gaps_w > left_budget`, `render_header` drops `MODE: <Navigate|MoveCard|Connect|Modal>` completely instead of truncating `title_text` first—hiding active mode indicators (`MoveCard`, `Connect`) at 80 cols for 21+ char project names and at `<= 74` cols even for `"Example Project"`. When `title_w + 3 + gaps_w > left_budget` (line 260) or `inner_w <= right_w + 1` (line 274), it calls `truncate_text(&format!("{title_text} | {gaps_text}"), ...)` using `header_style`, chopping `GAPS: N` off the right end and dropping `gap_style` (bold red alert when `gap_count > 0`). At `<base>`, `MODE` and `GAPS: N` stayed visible for project names up to 34 chars at 80 cols and down to ~61 cols for `"Example Project"`.

3. **`src/tui/terminal.rs:107-109,177-179,191,197-200` — Unconditional `nano` fallback breaks Markdown editing (`v`) when `$EDITOR` is unset on hosts without `nano` (`regression`)**
   - **Trigger:** Press `v` (Edit Markdown) with `$EDITOR` unset, empty, whitespace-only, or containing unclosed quotes on a Unix/macOS/minimal container host where POSIX `vi` is installed but `nano` is not.
   - **Effect:** `parse_editor_command` now unconditionally returns `"nano"` instead of `"vi"`, and `suspend_for_editor` spawns `Command::new(&program)` without falling back to `vi` on `ErrorKind::NotFound`. Where `<base>` opened `vi`, `v` now fails with an I/O error (`No such file or directory`).

4. **`src/tui/ui.rs:1550-1668,2354-2546` — New UI tests omit `< 80` col layout, long project names, and Help modal right-column alignment (`test defect`)**
   - **Trigger:** Running `cargo test --workspace` passes while Findings 1 and 2 are present.
   - **Effect:** `render_help_modal_blocks_canvas_bleed_through_and_keeps_right_padding` only tests `80x24` and never verifies right-column start alignment or `< 80` col layout. `render_reorganized_keybind_bars_across_header_canvas_and_footer` only tests `80x24` and `120x30` with `"Example Project"` and never verifies `MODE` or `GAPS` preservation on `< 80` cols or longer project names.

### Traced & Verified Clean
- `src/tui/canvas.rs`: Obstacle-avoiding A* routing (`route_orthogonal_edge_avoiding`, `find_orthogonal_path`, `compute_search_bounds`, `path_to_segments`, `compute_label_pos_avoiding`, `render_canvas_with_cache`) preserves the fast direct path when unobstructed, routes around intermediate cards across `Compact`/`Normal`/`Expanded` zoom levels without overflowing card bounds or losing terminal arrowheads on corridor merges, keeps labels outside card rects via `compute_label_pos_avoiding` + `alternate_label_candidates`, and keeps the public `route_orthogonal_edge` API intact.
- `src/tui/modal.rs`, `src/tui/app/actions.rs`, `src/tui/app/state.rs`, `src/tui/terminal.rs`: `s` opens `ModalState::Settings` in Navigate mode (ignored in `MoveCard`/`Connect`), `Enter` transitions to `ThemeSwitcher`, `t` still opens `ThemeSwitcher` directly, `Ctrl+L` and `F5` set `pending_terminal_clear` outside modals without breaking plain `l` navigation, and `run_event_loop` clears and redraws on the next iteration.
- `src/tui/ui.rs` (`render_footer`, `render_top_utility_bar`, `render_modal` opaque backdrop): `Clear` + `Block::default().style(base)` eliminates canvas bleed-through under modals; footer fits all clustered actions cleanly down to 68 cols and degrades gracefully from the right while preserving `Tab focus` and `quit` down to 15 cols.
- Sensitive data scan across all changed code and test files: clean.

### Not Checked
- Live interactive terminal rendering (`crossterm` real TTY alternate screen, real `nano` subprocess spawn via `suspend_for_editor`, real terminal resize/repaint behavior on terminal emulators).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step-by-Step Contract & Scope Verification
- **STEP 31A (`TASK-0162`, `BUG-0086`, `b7f5e5b`)** — Scope clean (`src/tui/canvas.rs`). All `Contract & Behavior`, `Must still work`, and `Tests` items met (`route_orthogonal_edge` signature preserved, `route_orthogonal_edge_avoiding` + A* detour wired into `render_canvas_with_cache`, `canvas_routing_avoids_intermediate_cards_across_all_zoom_levels` passes across all 3 zoom levels).
- **STEP 31B (`TASK-0163`, `BUG-0087`, `c2b50e9`)** — Scope clean (`src/tui/ui.rs`). Opaque `Clear` + `Block::default().style(base)`, centered close hint, and `80x24` right-border padding all met at `c2b50e9`. However, `STEP 31F` subsequently appended 2 rows to `right_rows`, introducing **Finding 1** (row 13 `"q      Quit"` shifted 8 columns right across all widths).
- **STEP 31C (`TASK-0164`, `FEAT-0011`, `1c8e7c5`)** — Scope clean (`src/tui/app/state.rs`, `src/tui/app/actions.rs`, `src/tui/terminal.rs`). All contract items (`pending_terminal_clear`, `Ctrl+L`/`F5` outside Modal, `process_pending_terminal_clear`, `run_event_loop` wiring, unit test) met.
- **STEP 31D (`TASK-0165`, `FEAT-0012`, `0a673e9`)** — Scope clean (`src/tui/terminal.rs`). All contract items (`parse_editor_command` falling back to `"nano"` for `None`, blank, and unclosed quotes; updated unit tests) met as specified in `Drops:`. **Finding 3** (no `vi` fallback on `NotFound` when `nano` is absent) originates in the plan (`origin: plan`) and is retained without withdrawal.
- **STEP 31E (`TASK-0166`, `FEAT-0013`, `a3e8253`)** — Scope clean (`src/tui/modal.rs`, `src/tui/app/actions.rs`, `src/tui/ui.rs`). All contract items (`SettingsItem::Theme`, `SettingsForm`, `ModalState::Settings`, `s` keybind, `Enter` -> `ThemeSwitcher`, `t` retained, `"theme"` dropped from footer, tests) met.
- **STEP 31F (`TASK-0167`, `FEAT-0014`, `TASK-0168`, `7111001`)** — Initial attempt deferred cleanly in `157c4af` (`.phased/deferred/31F.md`: scope lapse because `tests/regression.rs` needed updating for relocated `? help`, tracked as `TASK-0168`). Restaged in `5f4fe3d` adding `tests/regression.rs` to `ALLOWED_FILES`, then executed cleanly in `7111001` within scope (`src/tui/canvas.rs`, `src/tui/ui.rs`, `tests/regression.rs`). **Contract gaps / regressions introduced by `STEP 31F`:**
  1. Adding `"s      Settings"` and `"Ctrl+L / F5  Refresh view"` to `ModalState::Help` (`STEP 31F` bullet 4) regressed `STEP 31B`'s column alignment by pairing 42-col/36-col `left_rows[13]` (`" c ... Connect (A depends on B)"`) with `right_rows[13]` (`"q      Quit"`), shifting `"q      Quit"` 8 cols right (**Finding 1**, `origin: coder`).
  2. `render_header` (`STEP 31F` bullet 2: *"without truncating `ROCKET BENCH :: <name>` or `GAPS: <n>` at `>= 80` columns"*) drops `MODE` at `80` cols for `>= 21`-char project names (and `<= 74` cols for `"Example Project"`) and truncates `GAPS: <n>` off the right end (dropping `gap_style`) at `80` cols for `>= 44`-char project names (**Finding 2**, `origin: coder`).
- **Deferrals & Amendments:** `.phased/deferred/31F.md` was already restaged and completed cleanly in `5f4fe3d` + `7111001` (no remaining unexecuted deferred steps or amendments).

### Origin Mapping of Independent Findings
- **Finding 1** (`src/tui/ui.rs:975-1065`, `regression`): **Origin = `coder`** (`STEP 31F` appended 2 rows to `right_rows` without accounting for `left_rows[13]` exceeding `left_col_width`).
- **Finding 2** (`src/tui/ui.rs:233-280`, `regression` + `STEP 31F` contract gap): **Origin = `coder`** (`render_header` drops `MODE` and concatenates `title + GAPS` before truncating instead of truncating only `title_text` to preserve `MODE` and `GAPS`).
- **Finding 3** (`src/tui/terminal.rs:107-109,177-179,191,197-200`, `regression`): **Origin = `plan`** (`STEP 31D` explicitly specified dropping `"vi"` in favor of `"nano"` with no runtime `NotFound` fallback).
- **Finding 4** (`src/tui/ui.rs:1550-1668,2354-2546`, `test defect`): **Origin = `coder`** (`STEP 31B`/`STEP 31F` tests omitted right-column alignment, `< 80` col layout, and long project name checks).

## Finding Triage Cards

### Card 1 — Help modal row 13 shifts `"q      Quit"` 8 columns right across all widths
- **Class:** `regression`
- **Origin:** `coder`
- **Location:** `rocket_bench_tui` — `src/tui/ui.rs:975-1065`
- **Impact:** Concrete runtime visual defect: pressing `?` at any width renders `"q      Quit"` 8 columns right of `"Enter"` and `"Ctrl+C"` (plus misaligned `"Ctrl+L / F5"` description offset and zero right padding on Row 4 at `60` cols).
- **Fix sketch:** Keep `"Connect (A depends on B)"` intact (asserted by `render_help_modal_clarifies_connect_dependency_direction` at `80x24` and `68x24`) while preventing `left_rows[13]` from colliding with `right_rows[13]` (e.g., tighten left-column key-to-description padding or move `c` below `right_rows.len()` so every paired row fits `<= left_col_width`, and align the `Ctrl+L/F5` description column). Blast radius: `src/tui/ui.rs` (1 file).
- **Recommended disposition:** `[next-phase]` — Visible UI regression introduced by `STEP 31F` inside the exact modal `BUG-0087` aimed to clean up; small 1-file fix.

### Card 2 — Header drops `MODE` early and truncates `GAPS: N` (losing alert style) on narrow widths or medium/long project names
- **Class:** `regression` (also `contract gap` on `STEP 31F` `GAPS: <n>` at `>= 80` cols)
- **Origin:** `coder`
- **Location:** `rocket_bench_tui` — `src/tui/ui.rs:233-280`
- **Impact:** Concrete runtime UX defect: `MODE: MoveCard` / `MODE: Connect` disappears at `80` cols for any project name `>= 21` chars (and at `<= 74` cols for `"Example Project"`), and `GAPS: N` + bold red alert styling are truncated away at `80` cols for project names `>= 44` chars.
- **Fix sketch:** Reserve width for `gaps_text` (with `gap_style`) and `mode_text` first and truncate only `title_text` to fit the remaining `left_budget`, dropping `mode_text` only when even a minimal title + `mode_text` + `gaps_text` cannot fit. Blast radius: `src/tui/ui.rs` (1 file).
- **Recommended disposition:** `[next-phase]` — Concrete runtime regression + `STEP 31F` contract gap in the same file (`src/tui/ui.rs`) as Card 1.

### Card 3 — Unconditional `nano` fallback breaks `view MD` (`v`) when `$EDITOR` is unset on hosts without `nano`
- **Class:** `regression`
- **Origin:** `plan`
- **Location:** `rocket_bench_tui` — `src/tui/terminal.rs:107-109,177-179,191,197-200`
- **Impact:** Concrete runtime portability issue on minimal Linux containers / macOS / BSD hosts lacking `nano` (with `$EDITOR` unset/invalid): pressing `v` fails with `No such file or directory` instead of opening POSIX `vi`.
- **Fix sketch:** Keep `parse_editor_command` defaulting to `"nano"`, and in `suspend_for_editor` fall back to `"vi"` only if `$EDITOR` used the default fallback and spawning `"nano"` fails with `ErrorKind::NotFound`. Blast radius: `src/tui/terminal.rs` (1 file).
- **Recommended disposition:** `[backlog]` — `STEP 31D` explicitly dropped `"vi"` per `FEAT-0012`; a runtime `NotFound` fallback is a low-priority portability hardening rather than a Phase 31 blocker (or `[drop]` if you want no `vi` fallback at all).

### Card 4 — New UI tests omit Help right-column alignment, `< 80` col layout, and long-project-name header checks
- **Class:** `test defect`
- **Origin:** `coder`
- **Location:** `rocket_bench_tui` — `src/tui/ui.rs:1550-1668,2354-2546`
- **Impact:** `synthetic/test-only` — test suite passes with Cards 1 and 2 present.
- **Fix sketch:** Add right-column x-coordinate alignment and `< 80` col assertions to `render_help_modal_blocks_canvas_bleed_through_and_keeps_right_padding`, and add `< 80` col + long-project-name `MODE`/`GAPS` assertions to `render_reorganized_keybind_bars_across_header_canvas_and_footer`. Blast radius: `src/tui/ui.rs` (1 file).
- **Recommended disposition:** `[next-phase]` — Locks in Cards 1 and 2 in the same `src/tui/ui.rs` polish step.

## Handoff

- **Verdict:** PASS WITH FOLLOW-UPS (`7a9297b..9703436`, 245 tests passing; fmt & clippy clean).
- **Closed `Advances:` items:** `BUG-0086`, `BUG-0087`, `FEAT-0011`, `FEAT-0012`, `FEAT-0013`, `FEAT-0014`, `TASK-0168`.
- **Filed `[next-phase]` (`pre_production/rocket_bench_tui`, pending):**
  - `BUG-0088` (`medium`): Help modal row 13 shifts `"q      Quit"` 8 cols right across all widths (`src/tui/ui.rs:975-1065`; preserve `"Connect (A depends on B)"` wording).
  - `BUG-0089` (`medium`): `render_header` drops `MODE` early (`<= 74` cols or `>= 21`-char name at `80` cols) and truncates `GAPS: N` + `gap_style` (`>= 44`-char name at `80` cols) (`src/tui/ui.rs:233-280`).
  - `TASK-0169` (`low`): Add Help right-column alignment, `< 80` col layout, and long-project-name `MODE`/`GAPS` header tests (`src/tui/ui.rs:1550-1668,2354-2546`).
- **Filed `[backlog]` (`backlog/rocket_bench_tui`, pending):**
  - `BUG-0090` (`low`): Unconditional `nano` fallback breaks `view MD` when `$EDITOR` is unset on hosts without `nano` (`src/tui/terminal.rs:107-200`).
- **Deferred steps to re-split:** None (`STEP 31F` was already restaged and completed in `7111001`).
- **Sync:** `rktb pull` synced `.rocket/` (`8` components, `38` tasks, `4` features).
- **Decisions for user:** None; open a fresh `Neon High` session with `phase-plan` for a 1-step `src/tui/ui.rs` follow-up phase (`BUG-0088`, `BUG-0089`, `TASK-0169`).
