## Problem Description
Update git remote origin URL and package/documentation repository URLs from TheInfoMoose/Rocket-Factory to TheInfoMoose/Rocket-Bench after renaming the GitHub repo:
- git remote origin (fetch/push)
- Cargo.toml:9 (repository field)
- README.md:15,21-22 (cargo install --git, git clone, cd Rocket-Factory)

## Reproduction Steps
1. Inspect `scripts`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `scripts`
