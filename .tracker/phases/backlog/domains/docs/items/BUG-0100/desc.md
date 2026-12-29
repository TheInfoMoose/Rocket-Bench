## Problem Description
docs/adapters.md:115-117 states external_tasks is replaced with returned tasks and features link on exact title, omitting two behaviors in src/adapter.rs:160-226: (1) multi-adapter responses are merged and deduplicated by external_id across adapters before replacing external_tasks; (2) title-based feature linking only fires on a unique exact title match (ambiguous duplicate titles are skipped).

## Reproduction Steps
1. Inspect `crates/docs`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/docs`
