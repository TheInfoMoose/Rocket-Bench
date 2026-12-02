## Problem Description
In .github/workflows/ci.yml:71-75 (job security-and-scripts), cargo install cargo-audit --locked omits --version <exact>, so crates.io serves whichever latest release exists (--locked only locks transitive deps of that release), creating an unpinned supply-chain boundary inconsistent with 40-char SHA-pinned actions and risking unexpected CI breakage on upstream changes. Additionally, Swatinem/rust-cache does not cache ~/.cargo/bin or cargo install temp build dirs, recompiling cargo-audit on every run.

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
