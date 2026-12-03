# structural audit & status rollup (`rocket_bench_audit`)

## Scope
Graph, grid, and tracking integrity validator (`src/audit.rs`):
- Computes per-component `CardStatus` (`Gap`, `Planned`, `InProgress`, `Blocked`, `Complete`) and `TaskProgress`.
- Detects `DuplicateComponentId`, `InvalidGrid` (global `(col, row)` collisions and out-of-bounds), `UntrackedComponent`, `InvalidParent`, `SelfConnection`, `DanglingConnection`, `UnpushedFeatures`, and `HierarchyDrift`.

## Connections
- **Parent:** `rocket_bench`
- **Depends on:** `rocket_bench_model`
- **Used by:** `rocket_bench_tui`, `rocket_bench` CLI
