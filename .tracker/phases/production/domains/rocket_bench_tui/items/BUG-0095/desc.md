## Problem Description
Phase 34 review F-1 (pre-existing, src/tui/app/actions.rs:529-550): In ModalAction::UpdateConnection, changing an existing parent_b -> child edge to EdgeKind::Contains updates child.parent_id = Some(parent_b) without pruning prior Contains edges (c.kind == EdgeKind::Contains && c.to == to && c.from != from), leaving dual Contains edges and immediately producing a HierarchyDrift [ERROR] that fails rktb audit --strict.

## Reproduction Steps
1. Inspect `src/tui`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `src/tui`
