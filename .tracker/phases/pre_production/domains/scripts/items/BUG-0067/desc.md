## Problem Description
`scripts/phased-step.sh:237` — `fingerprint()` runs `git -c core.quotePath=false status --porcelain=v1 --no-renames --untracked-files=all`, which still wraps filenames containing spaces in literal double quotes (`"..."`). As a result, `[[ -f "$p" ]]` fails and `fingerprint()` records `DELETED  "path with space"` instead of its SHA-256 hash, which also prevents `changed_since_snapshot()` from recognizing newly gitignored unchanged files whose paths contain spaces. Suggested fix: parse NUL-delimited `git status --porcelain=v1 -z --no-renames --untracked-files=all` in `fingerprint()`.
Kind: bug
Found during: STEP 21B (Neon)

## Reproduction Steps
1. Create an untracked file with a space in its name (e.g. `.agents/my note.txt`) and run `scripts/phased-step.sh start <ID>`.
2. Add `.agents/` to `.gitignore` and run `scripts/phased-step.sh check <ID> --no-gate`.
3. Observe: `fingerprint()` records `DELETED  ".agents/my note.txt"` and `check` flags `".agents/my note.txt"` as out-of-scope.

## Fix Log & Agent Notes
