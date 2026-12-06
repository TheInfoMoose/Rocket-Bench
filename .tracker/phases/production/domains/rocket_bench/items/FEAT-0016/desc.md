## Problem Description
Expose scriptable CLI commands (e.g. rktb component add|edit|remove --parent <ID> and rktb connect add|remove) so agents and scripts do not have to hand-edit .rocket/ TOML files. Automatically synchronize parent_id in .rocket/components/<child>.toml with EdgeKind::Contains in .rocket/project.toml and assign free grid coordinates.

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
