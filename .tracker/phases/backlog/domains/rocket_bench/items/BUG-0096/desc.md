## Problem Description
Phase 34 review F-2 (plan, src/cli.rs:436-443,455-462): When all in-bounds grid cells are occupied and an existing out-of-bounds component already occupies row grid.rows, resolve_add_grid_pos expands grid.rows += 1 and returns (parent_pos.col.min(grid.cols - 1), old_rows) or (0, old_rows) without checking !occupied.contains(&cand), creating an InvalidGrid overlap.

## Reproduction Steps
1. Inspect `crates/rocket_bench`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/rocket_bench`
