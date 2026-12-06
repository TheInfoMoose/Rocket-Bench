## Problem Description
Currently HierarchyDrift (parent_id without matching Contains edge or vice versa) is FindingSeverity::Warning and rktb audit --strict exits 0. Add --fail-on-warnings (or escalate HierarchyDrift under --strict) so CI and phased workflow gates automatically catch half-wired sub-components.

## Reproduction Steps
1. Inspect `src/audit.rs`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `src/audit.rs`
