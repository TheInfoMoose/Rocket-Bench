## Problem Description
In tests/ci_parity.rs:754-778, ci_parity_security_audit_uses_cargo_audit_without_audit_check_action uses raw whole-file ci_content.contains(...) / !ci_content.contains(...) assertions without stripping YAML comments, verifying the steps live in security-and-scripts in install-before-audit order, or rejecting job-level permissions blocks with varied spacing (e.g. checks:  write or write-all). Sibling pre-existing substring checks exist at tests/ci_parity.rs:221-237.

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
