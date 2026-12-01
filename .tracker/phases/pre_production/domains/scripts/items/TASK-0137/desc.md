## Problem Description
Update Nebulous tracker metadata still referencing Rocket-Factory / rocket_factory:
- .tracker/project.toml:2 (name = "Rocket-Factory")
- .tracker/phases/pre_production/domains/rocket_factory/scope.toml
- .tracker/phases/production/domains/rocket_factory/scope.toml
- .tracker/phases/post_production/domains/rocket_factory/scope.toml

## Reproduction Steps
1. Inspect `scripts`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `scripts`
