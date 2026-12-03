## Problem Description
Phase 28 review finding #1 (regression, origin: coder): tests/ci_parity.rs:873-883,926-927 stores if_rest.trim() without strip_yaml_quotes and is_exact_cache_hit_guard does not strip outer YAML quotes, causing valid YAML-quoted guards such as if: "${{ steps.cache-cargo-audit.outputs.cache-hit != 'true' }}" to panic (accepted at e367a07).

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
