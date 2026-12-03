# external command adapter protocol (`rocket_bench_adapter`)

## Scope
Subprocess adapter bridge (`src/adapter.rs`):
- Loads `~/.config/rocket-bench/adapters.toml` (`AdaptersFile`, `AdapterConfig`).
- Executes `push_component_cmd`, `push_feature_cmd`, and `pull_status_cmd` with 30s timeout and 4 MiB output bounds.
- Reconciles `ExternalTaskRef` lists and links `FeatureItem.pushed` / `external_id`.

## Connections
- **Parent:** `rocket_bench`
- **Depends on:** `rocket_bench_export`, `rocket_bench_model`
- **Invoked by:** `rocket_bench` CLI, `rocket_bench_tui`
