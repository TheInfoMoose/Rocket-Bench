## Problem Description
STEP 26B spec gap: MUTATION_SPEC items 2 and 3 require that `lru` does not appear as a `[[package]]` in `Cargo.lock` when upgrading to `ratatui 0.30` with `default-features = false` (omitting `layout-cache`), vs `ratatui-core 0.1.2` (and `0.1.0`) declaring `lru` as an unconditional dependency (`[dependencies.lru] version = "0.18"` — `layout-cache` only gates `dep:critical-section`), so `lru 0.18.5` always appears in `Cargo.lock` (while `paste` is removed and `lru` is upgraded from `0.12.5` to `0.18.5`). Location: `Cargo.toml:47`, `Cargo.lock`, `tests/ci_parity.rs`.
Lapse: L4 other
Kind: scope-lapse
Found during: STEP 26B (Neon)

## Reproduction Steps
n/a (spec gap)

## Fix Log & Agent Notes
