## Problem Description
Phase 27 review findings #2-#5 (test defects, origin: coder / pre-existing) in tests/ci_parity.rs: (1) lines 945-986,1055-1060 never capture the actions/cache step id: or correlate it with steps.<id>.outputs.cache-hit != 'true'; (2) lines 988-1023,1080-1084 fall back to matching non-run: YAML lines via .unwrap_or(trimmed) (so name: lines match) and never verify cargo audit --deny warnings runs in an unguarded step (current_step_cache_hit_guard.is_none()); (3) lines 957-976 allow two actions/cache steps to satisfy path: and key: across separate steps; (4) line 262 assert_panics_with still hardcodes assert_release_workflow_invariants in its expect_err message.

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
