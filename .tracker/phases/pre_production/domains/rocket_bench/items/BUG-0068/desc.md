## Problem Description
tests/ci_parity.rs:137-142 uses release_content.find("\n  build:\n") and release_content.find("\n  publish:\n"). Because the repo has no .gitattributes forcing LF, Git core.autocrlf=true on GitHub Actions windows-latest checks out .github/workflows/release.yml with CRLF (\r\n), causing find() to return None and panic. Fix by matching job headers line-by-line via .lines() (matching the rest of tests/ci_parity.rs) or normalizing \r\n.

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
