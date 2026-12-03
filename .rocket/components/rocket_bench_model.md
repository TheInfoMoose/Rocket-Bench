# model, storage, archetypes & themes (`rocket_bench_model`)

## Scope
Data model, persistence, scaffolding, and theme resolution layer (`src/model.rs`, `src/storage.rs`, `src/archetype.rs`, `src/theme.rs`):
- Defines `Project`, `ProjectConfig`, `Component`, `ComponentKind`, `Connection`, `EdgeKind`, `FeatureItem`, `ExternalTaskRef`, and `GridConfig`.
- Enforces atomic writes (`create_new`, `sync_all`, rename) and symlink containment (`ensure_contained`) for `.rocket/` workspaces and `.ron` themes.

## Connections
- **Parent:** `rocket_bench`
- **Used by:** `rocket_bench_audit`, `rocket_bench_export`, `rocket_bench_adapter`, `rocket_bench_tui`
