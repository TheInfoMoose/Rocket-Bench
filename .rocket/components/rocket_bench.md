# rocket-bench CLI & crate root (`rocket_bench`)

## Scope
Top-level `rocket-bench` package (`src/lib.rs`, `src/main.rs`, `src/cli.rs`, `src/error.rs`) and `rktb` binary entrypoint:
- Parses global flags (`--path`, `--adapters-file`, `--auto-pull`, `--version`) and dispatches `init`, `audit [--strict]`, `export`, `push`, `pull`, or interactive TUI launch (`RKTB_POLL_INTERVAL_SECS`).
- Houses end-to-end and regression test suites (`tests/e2e.rs`, `tests/regression.rs`).

## Connections
- **Contains:** `rocket_bench_model`, `rocket_bench_audit`, `rocket_bench_export`, `rocket_bench_adapter`, `rocket_bench_tui`
- **Invoked by:** `scripts`
- **Documented by:** `docs`
