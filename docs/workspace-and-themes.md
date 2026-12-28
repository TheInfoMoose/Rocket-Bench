# Workspace Layout & Themes

## `.rocket/` Workspace Layout

A Rocket Bench workspace stores its configuration, component manifests, Markdown specifications, and optional workspace-local themes under `.rocket/`:

```text
<workspace>/
└── .rocket/
    ├── project.toml
    ├── components/
    │   ├── <id>.toml
    │   └── <id>.md
    └── themes/
        └── <theme_name>.ron
```

### `.rocket/project.toml` (`ProjectConfig`)

All fields in `ProjectConfig` use `#[serde(default)]` during TOML deserialization:

- `name` (`String`, default `""`): Project display name.
- `description` (`String`, default `""`): Project summary.
- `theme` (`String`, default `""`; `rktb init` sets `"crt_amber"`): Active RON theme name.
- `active_adapters` (`Vec<String>`, default `[]`): Adapter names from `adapters.toml` enabled for `push` and `pull`.
- `[grid]` (`GridConfig`, default `cols = 8`, `rows = 6`): Grid dimensions; both `cols` and `rows` must be at least `1`. The canvas uses an effective grid floor of at least the visible canvas capacity minus sidebars, and `project.toml` expands automatically when a card is placed or moved beyond saved bounds.
- `[[connections]]` (`Vec<Connection>`, default `[]`):
  - `from` (`String`): Source component ID.
  - `to` (`String`): Target component ID.
  - `kind` (`EdgeKind`): `depends_on`, `data_flow`, `renders`, `invokes`, `contains`, or `custom`.
  - `label` (`Option<String>`): Optional edge label.

### `.rocket/components/<id>.toml` (`Component`)

In `src/model.rs`, `id` is required; all remaining fields use `#[serde(default)]`:

- `id` (`String`, **required**): `1`–`64` characters from `[a-z0-9_-]`, cannot start with `-`, and must match the `<id>.toml` filename stem.
- `name` (`String`, default `""`): Display name.
- `kind` (`ComponentKind`, default `concept`): Archetype — `concept`, `interface`, `logic`, `data`, `integration`, or `custom` (legacy values `ui_view`, `data_stream`, `service_core`, `cli_tool`, and `storage` remain supported).
- `parent_id` (`Option<String>`, default `None`): Parent component ID when this component is a sub-component.
- `description` (`String`, default `""`): Summary of the component.
- `relative_path` (`Option<String>`, default `None`): Optional workspace-relative directory or crate path.
- `[position]` (`GridPos`, default `{ col = 0, row = 0 }`): Grid coordinates (`col`, `row`).
- `tags` (`Vec<String>`, default `[]`): Free-form tags.
- `tech_stack` (`Vec<String>`, default `[]`): Technologies used by the component.
- `files` (`Vec<String>`, default `[]`): Associated repository file paths.
- `flags` (`Vec<String>`, default `[]`): Component flags.
- `[[features]]` (`Vec<FeatureItem>`, default `[]`): Planned features with `id`, `title`, `pushed` (`bool`), and `external_id` (`Option<String>`).
- `[[external_tasks]]` (`Vec<ExternalTaskRef>`, default `[]`): Synced tracker tasks with `external_id`, `title`, and `status` (`pending` | `in_progress` | `blocked` | `complete`).

### `.rocket/components/<id>.md`

Markdown specification body for component `<id>`, rendered in the TUI Component Details pane and opened via `v`.

## Workspace Invariants

`rktb audit` checks the following structural invariants:

1. **Dual sub-component hierarchy invariant**: Every sub-component must set **both**:
   - `parent_id = "<parent_id>"` in `.rocket/components/<child_id>.toml`, and
   - a matching `[[connections]]` entry `{ from = "<parent_id>", to = "<child_id>", kind = "contains" }` in `.rocket/project.toml`.
   Mismatches in either direction produce an `[ERROR] HierarchyDrift` finding. Self-parenting and `parent_id` cycles are invalid.
2. **Unique grid position**: Every component must occupy a unique `[position]` (`col`, `row`) strictly inside `[grid]` (`0 <= col < cols`, `0 <= row < rows`).
3. **Tracked components**: Components with neither `[[features]]` nor `[[external_tasks]]` produce an `UntrackedComponent` finding.

## RON Themes

Rocket Bench styles the TUI using RON (Rusty Object Notation) theme files defining a 16-color RGB palette.

### Theme Search Order

When loading a theme named `<name>`, Rocket Bench searches in order:

1. `<workspace>/.rocket/themes/<name>.ron`
2. `~/.config/rocket-bench/themes/<name>.ron` (skipped when `$HOME` is unset or empty)
3. Built-in `crt_amber` (fallback when `<name>` is `"crt_amber"` and no override file exists)

### Validation & Safety Rules

- Theme names may only contain ASCII alphanumerics (`A-Z`, `a-z`, `0-9`), `_`, and `-`.
- Theme files are limited to `256 KiB` (`262,144` bytes).
- Symlinked theme directories and symlinks resolving outside the theme directory are rejected.

### Custom `.ron` Theme Schema

Create `.rocket/themes/custom_palette.ron` (or `~/.config/rocket-bench/themes/custom_palette.ron`) with a `name` and all 16 `RgbColor` fields (`r`, `g`, `b` values `0`–`255`):

```ron
(
    name: "custom_palette",
    palette: (
        background: (r: 10, g: 10, b: 8),
        surface: (r: 20, g: 18, b: 14),
        foreground: (r: 255, g: 176, b: 0),
        muted: (r: 153, g: 107, b: 20),
        accent: (r: 255, g: 196, b: 61),
        border_default: (r: 120, g: 82, b: 16),
        border_focused: (r: 255, g: 209, b: 102),
        status_gap: (r: 140, g: 100, b: 36),
        status_planned: (r: 214, g: 158, b: 46),
        status_in_progress: (r: 255, g: 196, b: 61),
        status_blocked: (r: 255, g: 82, b: 82),
        status_complete: (r: 64, g: 224, b: 112),
        md_heading: (r: 255, g: 218, b: 121),
        md_code: (r: 94, g: 212, b: 212),
        alert_warn: (r: 255, g: 159, b: 28),
        alert_error: (r: 255, g: 82, b: 82),
    ),
)
```

Switch between discovered themes in the TUI with `t` (or via `s` -> Settings).
