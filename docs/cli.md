# CLI Reference

Running `rktb` without a subcommand opens the interactive TUI for the target `.rocket/` workspace (see [TUI Guide](tui.md)).

## Global Flags

Global flags can be passed before or after a subcommand.

| Flag | Default | Description |
| :--- | :--- | :--- |
| `--path <DIR>` | `.` | Workspace root directory containing `.rocket/`. |
| `--adapters-file <PATH>` | `~/.config/rocket-bench/adapters.toml` | Path to the external adapters configuration file. Defaults to `~/.config/rocket-bench/adapters.toml` when `$HOME` is set and non-empty; when `$HOME` is unset or empty, no implicit workspace `.rocket/adapters.toml` fallback is used (pass `--adapters-file` explicitly). |
| `--auto-pull` | `false` | Boolean flag that enables a one-shot pull on TUI startup when `active_adapters` are configured. |
| `--version` / `-V` | — | Prints `rktb <version>` and exits. |
| `--help` / `-h` | — | Prints CLI usage information and exits. |

## Subcommands

### `rktb init`

Initializes `.rocket/project.toml` and `.rocket/components/` in the workspace root. Fails if `.rocket/project.toml` already exists.

```bash
rktb init --name <NAME> [--description <DESC>]
```

- `--name <NAME>` (required): Project name written to `.rocket/project.toml`.
- `--description <DESC>` (optional, default `""`): Project description.

### `rktb audit`

Validates the workspace and prints `[ERROR]` and `[WARN]` findings, or `No audit findings.` when clean.

```bash
rktb audit [--strict] [--fail-on-warnings]
```

- `--strict`: Exits with status `1` if any `[ERROR]` finding (including `HierarchyDrift`, `UntrackedComponent`, `DanglingConnection`, `DuplicateComponentId`, `InvalidParent`, `SelfConnection`, or `InvalidGrid`) is present.
- `--fail-on-warnings`: Exits with status `1` if any `[ERROR]` or `[WARN]` finding is present.

### `rktb export`

Exports workspace data to `stdout`.

```bash
rktb export --format <manifest|roadmap|json> [--component <ID>]
```

- `--format manifest`: Exports a single component's TOML manifest (requires `--component <ID>`).
- `--format roadmap`: Exports a Markdown roadmap of the project.
- `--format json`: Exports the full project as JSON.

### `rktb push`

Pushes component(s) via `push_component_cmd` and unpushed features via `push_feature_cmd`, then persists updated `pushed` and `external_id` fields on features.

```bash
rktb push [--component <ID>] [--adapter <NAME>]
```

- `--component <ID>` (optional): Push only the specified component; otherwise pushes all components.
- `--adapter <NAME>` (optional): Target a specific adapter from `adapters.toml`; otherwise uses all `active_adapters` from `.rocket/project.toml`.

### `rktb pull`

Pulls external task status via `pull_status_cmd`, reconciles `external_tasks` and feature links, and saves updated component files.

```bash
rktb pull [--adapter <NAME>]
```

- `--adapter <NAME>` (optional): Pull from a specific adapter; otherwise pulls from all `active_adapters` in `.rocket/project.toml`.

### `rktb component`

Manages workspace components non-interactively while keeping `parent_id` and `contains` edges synchronized.

#### `rktb component add`

```bash
rktb component add --id <ID> --name <NAME> [--kind <KIND>] [--parent <ID>] [--description <DESC>] [--relative-path <PATH>] [--col <U16>] [--row <U16>] [--tag <TAG>]... [--tech <TECH>]... [--file <PATH>]... [--feature <TITLE>]...
```

- `--id <ID>` (required): Component ID (`1`–`64` characters from `[a-z0-9_-]`, cannot start with `-`).
- `--name <NAME>` (required): Display name.
- `--kind <KIND>` (default `concept`): One of `concept`, `interface`, `logic`, `data`, `integration`, `custom` (or legacy values `ui_view`, `data_stream`, `service_core`, `cli_tool`, `storage`).
- `--parent <ID>`: Parent component ID; automatically creates the matching `contains` connection in `.rocket/project.toml`.
- `--description <DESC>`: Component description.
- `--relative-path <PATH>`: Repository-relative directory or crate path.
- `--col <U16>`, `--row <U16>`: Grid coordinates.
- `--tag`, `--tech`, `--file`, `--feature`: Repeatable options to populate `tags`, `tech_stack`, `files`, and `features`.

#### `rktb component edit`

```bash
rktb component edit <ID> [--name <NAME>] [--kind <KIND>] [--parent <ID> | --clear-parent] [--description <DESC>] [--relative-path <PATH> | --clear-relative-path] [--col <U16>] [--row <U16>] [--add-feature <TITLE>]...
```

- `--parent <ID>` and `--clear-parent` are mutually exclusive; both update `parent_id` and `contains` connections together.
- `--relative-path <PATH>` and `--clear-relative-path` are mutually exclusive.
- `--add-feature <TITLE>`: Repeatable option to append new features.

#### `rktb component remove`

```bash
rktb component remove <ID>
```

Removes the component manifest and Markdown file, removes incident connections, and detaches any child sub-components.

### `rktb connect`

Manages component connections non-interactively while keeping `contains` edges and `parent_id` synchronized.

#### `rktb connect add`

```bash
rktb connect add --from <ID> --to <ID> [--kind <KIND>] [--label <LABEL>]
```

- `--kind <KIND>` (default `depends_on`): One of `depends_on`, `data_flow`, `renders`, `invokes`, `contains`, `custom`.
- `--label <LABEL>` (optional): Edge label.

#### `rktb connect remove`

```bash
rktb connect remove --from <ID> --to <ID> [--kind <KIND>]
```

- `--kind <KIND>` (optional): Restrict removal to a specific edge kind.

## Exit Codes

| Exit Code | Meaning |
| :--- | :--- |
| `0` | Command succeeded (or `audit` completed without failing `--strict` / `--fail-on-warnings`, or `--help` / `--version`). |
| `1` | Runtime failure (post-parse `RbError::InvalidArgument`, I/O or validation error, adapter failure, or `audit` failed under `--strict` / `--fail-on-warnings`). |
| `2` | CLI argument parsing error from `clap` (unknown flag, missing required option/subcommand, or invalid flag value syntax). |

## Environment Variables

| Variable | Behavior |
| :--- | :--- |
| `RKTB_POLL_INTERVAL_SECS` | Positive integer interval in seconds for automatic `pull` sync in the TUI when `active_adapters` is non-empty and no modal is open. Disabled when unset, invalid, or `0`. |
| `VISUAL` | Primary external editor command launched when pressing `v` in the TUI to edit `.rocket/components/<id>.md`. Parsed with quote/escape-aware tokenization (`'...'`, `"..."` with `\"` and `\\` escapes, and unquoted `\x` escapes). Falls through to `EDITOR` when unset, empty, whitespace-only, empty-quoted, or containing unclosed quotes. |
| `EDITOR` | Secondary external editor command used when `VISUAL` is unset or invalid. Uses the same quote/escape-aware parser. When neither `VISUAL` nor `EDITOR` resolves to a valid command, Rocket Bench tries `nano`, then `micro`, then `scriptui` in order on `NotFound` (reporting an actionable error if none are installed; explicitly configured `VISUAL`/`EDITOR` commands never fall back). |
