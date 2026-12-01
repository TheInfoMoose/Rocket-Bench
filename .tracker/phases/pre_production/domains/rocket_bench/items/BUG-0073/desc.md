## Problem Description
CI run 46750550769 (commit e5e8b41) in job 'Security Audit & Script Checks' (job 143012145655, step 'Security audit') reported:
- No vulnerabilities were found
- Warning: 3 warnings found!
- Found 1 unmaintained, 2 unsound

Investigate the 3 flagged crates in Cargo.lock (via cargo audit locally or after fixing BUG-0071's checks: write permission so rustsec/audit-check posts full check-run details) and update or replace affected dependencies.

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
