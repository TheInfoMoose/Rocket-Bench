# External Adapters (`adapters.toml`)

Rocket Bench integrates with external trackers and tooling by spawning configured commands and exchanging payloads over `stdin` and `stdout`.

## Configuration Path & Resolution

- **Default path**: `~/.config/rocket-bench/adapters.toml` when `$HOME` is set and non-empty.
- **Override**: Pass `--adapters-file <PATH>` to `rktb`.
- **Unset `$HOME`**: When `$HOME` is unset or empty, no implicit workspace `.rocket/adapters.toml` fallback is used; pass `--adapters-file` explicitly.
- **Enabling adapters**: List adapter `name` values under `active_adapters` in `.rocket/project.toml`, or target one explicitly with `--adapter <NAME>` on `rktb push` / `rktb pull`.

## `adapters.toml` Schema

```toml
[[adapters]]
name = "example_tracker"
export_format = "json" # "toml_manifest" | "markdown_roadmap" | "json" (default: "json")

[adapters.push_component_cmd]
program = "/usr/local/bin/example-tracker-adapter"
args = ["push-component"]

[adapters.push_feature_cmd]
program = "/usr/local/bin/example-tracker-adapter"
args = ["push-feature"]

[adapters.pull_status_cmd]
program = "/usr/local/bin/example-tracker-adapter"
args = ["pull-status"]
```

- `name` (`String`, required): Unique adapter identifier.
- `export_format` (`"json"` | `"toml_manifest"` | `"markdown_roadmap"`, default `"json"`): Format sent on `stdin` to `push_component_cmd`.
- `push_component_cmd`, `push_feature_cmd`, `pull_status_cmd` (optional `CommandSpec` tables): Each specifies `program` (`String`) and optional `args` (`Vec<String>`, default `[]`).

## Execution Limits & Error Handling

Each adapter command runs with the workspace root as its working directory and is subject to built-in limits (`src/adapter.rs`):

- **Command timeout**: `30s` (`DEFAULT_COMMAND_TIMEOUT`). Commands that exceed `30` seconds are terminated and fail the operation.
- **Output cap**: `4 MiB` (`4,194,304` bytes, `MAX_COMMAND_OUTPUT_BYTES`). Output exceeding this limit fails the operation.
- **Exit status**: Any non-zero exit code fails the operation and surfaces `stderr`.

## Command Stdin/Stdout Contracts

### `push_component_cmd`

- **stdin**: Formatted according to the adapter's `export_format`:
  - `toml_manifest`: Single component TOML manifest (same output as `rktb export --format manifest --component <id>`).
  - `markdown_roadmap`: Full project Markdown roadmap (same output as `rktb export --format roadmap`).
  - `json`: Pretty-printed JSON representation of the target `Component`.
- **stdout**: Empty output, or a `PushResponse` JSON object (both fields optional):

```json
{
  "external_id": "CMP-101",
  "message": "synced"
}
```

Returned `external_id` and `message` values from `push_component_cmd` are surfaced in the push status summary and are not persisted onto the component manifest.

### `push_feature_cmd`

- **stdin**: `PushFeaturePayload` JSON object:

```json
{
  "component_id": "ui_view",
  "feature": {
    "id": "ui_view_f1",
    "title": "Render status header",
    "pushed": false,
    "external_id": null
  }
}
```

- **stdout**: Empty output, or a `PushResponse` JSON object:

```json
{
  "external_id": "TASK-204",
  "message": "created"
}
```

When multiple active adapters define `push_feature_cmd`, each unpushed feature is sent to every such adapter; if all succeed, the feature is marked `pushed = true` and records the first non-null `external_id` returned.

### `pull_status_cmd`

- **stdin**: Full `Project` serialized as JSON (same output as `rktb export --format json`).
- **stdout**: `PullStatusResponse` JSON object:

```json
{
  "components": [
    {
      "component_id": "ui_view",
      "tasks": [
        {
          "external_id": "TASK-204",
          "title": "Render status header",
          "status": "complete"
        }
      ]
    }
  ]
}
```

## Task Statuses & Reconciliation Rules

- **Valid `status` values**: `"pending"`, `"in_progress"`, `"blocked"`, and `"complete"`.
- **Reconciliation**:
  1. Across all active adapters, responses are merged per component ID (unknown component IDs are ignored) and deduplicated by `external_id` (later entries overwrite earlier ones). Only components returned by at least one adapter have their `external_tasks` list replaced; omitted components retain their existing `external_tasks`.
  2. Each component feature is linked (`pushed = true` and `external_id` populated) when a merged task matches the feature's existing `external_id`, or — if `external_id` is unset — when **exactly one** merged task matches the feature's exact `title` (ambiguous duplicate task titles are skipped and left unlinked).
  3. Updated component manifests are persisted to `.rocket/components/<id>.toml`.
