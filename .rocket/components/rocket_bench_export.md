# manifest, roadmap & JSON exporter (`rocket_bench_export`)

## Scope
Deterministic export formatting (`src/export.rs`):
- `export_component_manifest_toml`
- `export_roadmap_markdown`
- `export_project_json`

## Connections
- **Parent:** `rocket_bench`
- **Depends on:** `rocket_bench_model`
- **Used by:** `rocket_bench_adapter`, `rocket_bench` CLI
