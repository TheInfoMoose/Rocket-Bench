## Problem Description
CI run 46750550769 (commit e5e8b41) failed in job 'Check (windows-latest)' (job 143012145974, https://github.com/TheInfoMoose/Rocket-Bench/actions/runs/46750550769/job/143012145974) at step 6 'Run clippy' ('cargo clippy --workspace --all-targets --locked -- -D warnings'), exiting with code 1 (log line 1316) and skipping 'Run tests'.

History:
- Failing continuously on windows-latest since run 45559160946 (STEP 20E / 52b02db when windows-latest was added to the CI matrix). ubuntu-latest and macos-latest pass.

Note on raw logs:
- Exact clippy diagnostic output could not be downloaded via 'gh run view 46750550769 --log-failed' (HTTP 403: Must have admin rights to Repository) because 'gh auth status' reports the token in ~/.config/gh/hosts.yml is invalid. Re-authenticate gh ('gh auth login -h github.com') or inspect the job URL to attach the exact Windows clippy diagnostic.

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
