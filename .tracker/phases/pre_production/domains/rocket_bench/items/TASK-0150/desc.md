## Problem Description
Architectural constraint: stop relying on the git-hosted rustsec/audit-check GitHub Action (pinned at v2.0.0 in .github/workflows/ci.yml:67, which is outdated, runs on deprecated Node.js 20, and causes BUG-0071 HTTP 403 check-run creation failures) and instead source security audits via https://rustsec.org/ (e.g. cargo-audit against the official RustSec advisory database/endpoint).

Files to update:
- .github/workflows/ci.yml: replace rustsec/audit-check step in security-and-scripts (lines 59-72) while keeping top-level permissions: contents: read.
- tests/ci_parity.rs: update ci_required_snippets assertion at line 227 (currently checks for 'rustsec/audit-check@').

Related items: BUG-0071, BUG-0073.

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
