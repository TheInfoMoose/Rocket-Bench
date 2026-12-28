# Rocket Bench (`rktb`)

Rocket Bench is a Rust terminal user interface (`ratatui`) and CLI workbench for planning application architectures in `.rocket/` workspaces using TOML component manifests, Markdown specifications, and external command-based adapters.

## Documentation

- [CLI Reference](docs/cli.md) — global flags, subcommands, exit codes, and environment variables
- [TUI Guide](docs/tui.md) — 3-pane layout, navigation, modals, external Markdown editing, and display controls
- [Workspace Layout & Themes](docs/workspace-and-themes.md) — `.rocket/` directory structure, TOML schemas, sub-component hierarchy rules, and RON theme customization
- [External Adapters](docs/adapters.md) — `adapters.toml` configuration, execution limits, `push`/`pull` JSON contracts, and reconciliation rules
- [Changelog](CHANGELOG.md) — version history and release notes

## Prerequisites

- **Rust** (`1.88` or newer, installed via [rustup](https://rustup.rs/))
- **Git** (`git` CLI)

## Installation

### Install directly from Git (recommended)

Starting from any working directory, install the latest tagged release (`v0.1.2`) into `~/.cargo/bin`:

```bash
cargo install --git https://github.com/TheInfoMoose/Rocket-Bench.git --tag v0.1.2 --locked
```

Or install the latest `main` branch commit into `~/.cargo/bin`:

```bash
cargo install --git https://github.com/TheInfoMoose/Rocket-Bench.git --branch main --locked
```

After either command finishes, the `rktb` binary is installed in `~/.cargo/bin` (`%USERPROFILE%\.cargo\bin` on Windows).

### Build and install from a local clone

Starting from the parent directory where you want to store the repository, clone the repository (this creates a `./Rocket-Bench` directory):

```bash
git clone https://github.com/TheInfoMoose/Rocket-Bench.git
```

Enter the cloned repository directory and install `rktb` into `~/.cargo/bin`:

```bash
cd Rocket-Bench && cargo install --path . --locked
```

Your shell is now in the `Rocket-Bench` repository root and `rktb` is installed in `~/.cargo/bin`.

#### Build a local release binary without installing

From the `Rocket-Bench` repository root, build `target/release/rktb` without modifying `~/.cargo/bin`:

```bash
cargo build --release --locked
```

Expected result: the compiled binary is written to `target/release/rktb` (or `target\release\rktb.exe` on Windows).

### Configure `$PATH` and verify installation

`cargo install` places `rktb` in `~/.cargo/bin` (`%USERPROFILE%\.cargo\bin` on Windows). If that directory is not already on your `PATH`, add it before running `rktb`.

- **POSIX shells (bash / zsh)** — add `~/.cargo/bin` to the current shell session:

  ```bash
  export PATH="$HOME/.cargo/bin:$PATH"
  ```

  To persist across sessions, append that line to `~/.bashrc` (or `~/.zshrc`) and open a new shell or source the profile file.

- **Windows PowerShell** — add `%USERPROFILE%\.cargo\bin` to the current session:

  ```powershell
  $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
  ```

  To persist for the current user, add `%USERPROFILE%\.cargo\bin` to your user `Path` environment variable and open a new terminal.

From any working directory, verify that `rktb` resolves on `PATH` (expected output: usage summary and subcommand list):

```bash
rktb --help
```

## Quick Start

Starting from any parent directory where you want to create a new workspace:

1. **Initialize a workspace** (creates `./my-project/.rocket/project.toml` and `./my-project/.rocket/components/`):

   ```bash
   rktb --path ./my-project init --name "my-project" --description "Service architecture blueprint"
   ```

   To initialize an existing directory instead, run `rktb init --name "my-project"` inside that directory (`--path` defaults to `.`).

2. **Launch the interactive TUI** from the same parent directory against the newly initialized `./my-project` workspace:

   ```bash
   rktb --path ./my-project
   ```

   Inside the TUI, press `n` to add a component, `?` for keyboard help, and `q` to quit and return to your shell.

3. **Verify the workspace via CLI audit** from the same parent directory (expected output when valid: `No audit findings.`):

   ```bash
   rktb --path ./my-project audit
   ```

## Testing & Verification

From the `Rocket-Bench` repository root, run each verification check in order. Each command should exit `0` with no warnings or test failures.

1. Verify formatting:

   ```bash
   cargo fmt --all -- --check
   ```

2. Run Clippy across all targets:

   ```bash
   cargo clippy --workspace --all-targets --locked -- -D warnings
   ```

3. Run the full test suite:

   ```bash
   cargo test --workspace --locked
   ```

4. Verify rustdoc builds without warnings:

   ```bash
   RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace --locked
   ```

## Releases

Release history is tracked in [CHANGELOG.md](CHANGELOG.md) and published on [GitHub Releases](https://github.com/TheInfoMoose/Rocket-Bench/releases).

- **Current release:** `v0.1.2`

Pushing a `v*` Git tag triggers `.github/workflows/release.yml`, which builds release binaries with `cargo build --release --locked`, extracts the matching version section from `CHANGELOG.md` as the GitHub Release notes, and publishes platform archives alongside `.sha256` checksum files for:

- **Linux** (`x86_64-unknown-linux-gnu`): `rktb-<tag>-x86_64-unknown-linux-gnu.tar.gz` + `.sha256`
- **macOS** (`aarch64-apple-darwin`): `rktb-<tag>-aarch64-apple-darwin.tar.gz` + `.sha256`
- **Windows** (`x86_64-pc-windows-msvc`): `rktb-<tag>-x86_64-pc-windows-msvc.zip` + `.sha256`

### Verify and extract a downloaded Unix release archive

Starting in the directory containing both the downloaded `.tar.gz` archive and its `.sha256` file:

1. Verify the checksum (expected output: `rktb-v0.1.2-x86_64-unknown-linux-gnu.tar.gz: OK`):

   ```bash
   sha256sum -c rktb-v0.1.2-x86_64-unknown-linux-gnu.tar.gz.sha256
   ```

2. After checksum verification succeeds, extract the archive into the current directory (produces the `rktb` executable):

   ```bash
   tar -xzf rktb-v0.1.2-x86_64-unknown-linux-gnu.tar.gz
   ```

## Repository Layout

In addition to the Rust crate (`src/`, `tests/`, `Cargo.toml`), `.tracker/`, `.orrery/`, `.phased/`, `docs/`, `scripts/`, and `STEPPED_IMPLEMENTATION_PLAN.md` are tracked on `main` for documentation, project planning, and workflow automation. These directories and planning files are excluded from published crate packages via `exclude` in `Cargo.toml`.

## License

Rocket Bench is licensed under the MIT License. See [LICENSE](LICENSE) for details.
