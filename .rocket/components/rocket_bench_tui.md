# ratatui canvas & modal TUI (`rocket_bench_tui`)

## Scope
Interactive terminal workbench (`src/tui/`):
- **State & Actions (`app/`):** `App`, `InputMode`, `FocusColumn`, transactional save-failure rollback, grid movement/expand collision shifting, and background adapter sync.
- **Rendering & Terminal (`canvas.rs`, `modal.rs`, `style.rs`, `terminal.rs`, `ui.rs`):** Zoomed snap-grid canvas (`Compact`/`Normal`/`Expanded`), underlined-mnemonic footer, keyboard help (`?`), theme switcher (`t`), and `$EDITOR` suspension (`v`).

## Connections
- **Parent:** `rocket_bench`
- **Depends on:** `rocket_bench_model`, `rocket_bench_audit`, `rocket_bench_adapter`
