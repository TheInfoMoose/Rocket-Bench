# TUI Guide

Launch the interactive terminal user interface by running `rktb` in an initialized workspace (or `rktb --path <DIR>`).

## Layout

The TUI consists of:

- **Header bar**: Workspace title and active status/mode indicators.
- **Component List** (left pane): Selectable list of workspace components and sub-components.
- **Snap Grid Canvas** (center pane): 2D grid displaying component cards and connections.
- **Component Details** (right pane): Metadata, features, external tasks, and Markdown specification for the selected component.
- **Footer bar**: Context-sensitive status messages and shortcut hints.

## Keyboard Reference

### Navigation

| Key | Action |
| :--- | :--- |
| `Tab` / `Shift+Tab` | Cycle focus across List, Canvas, and Detail panes. |
| `hjkl` / Arrow keys | Move selection in List/Canvas, move the active card in Move Card mode, or scroll Component Details. |
| `Space` / `Enter` | Expand or collapse sub-components of the selected parent card (with automatic collision shifting on expand). |
| `f` | Toggle the Gaps Only filter. |

### Editing & Canvas

| Key | Action |
| :--- | :--- |
| `n` | New top-level component (defaults to top-center placement on the canvas). |
| `a` | Add a sub-component under the selected component (Navigate mode). |
| `e` | Edit the selected component. |
| `E` | Edit an outgoing edge from the selected component (opens with the first matching connection selected when multiple exist). |
| `d` | Delete the selected component (opens confirmation modal). |
| `D` | Delete a connection on the selected component (opens with the first matching connection selected when multiple exist). |
| `m` | Toggle Move Card mode. |
| `c` | Enter Connect mode (`<A> depends on <target>`, i.e., `from = <A>`, `to = <target>`); confirming on an already-connected target toggles and removes the existing edge. |
| `Enter` (Connect mode) | Confirm connect target. |
| `v` | Open the selected component's Markdown specification (`.rocket/components/<id>.md`) in an external editor. |

### Sync & Display

| Key | Action |
| :--- | :--- |
| `+` / `=` | Focus-aware scaling: zoom in on the Canvas (`Compact` -> `Normal` -> `Expanded`; defaults to `Compact`, fitting `>= 4x4` cards on `>= 114x26` terminals), or widen the focused List or Detail pane while preserving minimum canvas width. |
| `-` | Focus-aware scaling: zoom out on the Canvas (`Expanded` -> `Normal` -> `Compact`), or narrow the focused List or Detail pane. |
| `r` / `S` | Pull external task status from all `active_adapters`. |
| `p` | Push the selected component and its unpushed features to `active_adapters`. |
| `t` | Open the RON Theme switcher modal. |
| `s` | Open the Settings modal. |
| `Ctrl+L` / `F5` | Refresh the TUI view and clear/redraw the terminal buffer. |

### General

| Key | Action |
| :--- | :--- |
| `?` | Toggle keyboard help modal. |
| `Esc` | Cancel the current mode or close an open modal. |
| `q` | Quit the TUI (when no modal is open). |
| `Ctrl+C` | Force quit immediately. |

## Modal Controls

- **Component / Sub-Component / Connection forms (`n`, `a`, `e`, `E`)**:
  - `Tab`, `Shift+Tab`, `Up`, and `Down` navigate between fields.
  - `Left` and `Right` cycle enum options.
  - `Enter` saves; `Esc` cancels.
  - `a` (in Navigate mode) opens the New Sub-Component modal scoped under the currently selected parent component.
  - `e` (Edit Component) supports changing component archetypes (`kind`) and includes an `Add Sub-component` action.
  - `E` (Edit Edge) supports `contains` to attach existing cards as sub-components or detach them when changed away. When multiple outgoing connections exist, cycle candidates with `[` / `]` or `PgUp` / `PgDn` on the Kind field, and with `PgUp` / `PgDn` on the Label field (where `[` / `]` type literal characters).
- **Delete confirmation (`d`, `D`)**:
  - `Enter` or `y` confirms deletion; `Esc` or `n` cancels.
  - When `D` matches multiple connections on the selected component, `Up` / `Down` selects among candidates.
- **Settings (`s`)**:
  - `Up`/`Down` or `j`/`k` selects an entry, `Enter` opens it (such as the RON Theme switcher), `Esc` cancels.
- **Theme switcher (`t`)**:
  - `Up`/`Down` or `j`/`k` selects a theme, `Enter` applies and persists it to `.rocket/project.toml`, `Esc` cancels.
- **Keyboard help (`?`)**:
  - `Esc`, `?`, `Enter`, or `q` closes the modal.

## External Markdown Editing (`v`)

Pressing `v` on a selected component temporarily restores the terminal, launches an external editor on `.rocket/components/<id>.md`, and reloads the file when the editor exits.

Editor command resolution order:

1. `$VISUAL` — tokenized with quote/escape-aware parsing (`'...'`, `"..."` with `\"` and `\\` escapes, and unquoted `\x` escapes).
2. `$EDITOR` — used if `$VISUAL` is unset, empty, whitespace-only, empty-quoted, or has unclosed quotes.
3. Default fallback (`nano` -> `micro` -> `scriptui`) — if neither `$VISUAL` nor `$EDITOR` resolves to a valid command, Rocket Bench tries `nano`, then `micro`, then `scriptui` in order on `NotFound` (default fallback only; explicitly configured `$VISUAL`/`$EDITOR` commands never fall back). If none of the three are installed, an actionable error is shown in the status bar.

For example, `VISUAL='code --wait'` invokes `code` with `--wait` followed by the Markdown file path.
