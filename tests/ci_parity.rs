use std::fs;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::Command;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn sanitize_ref(ref_name: &str) -> String {
    ref_name.replace('/', "-")
}

fn assert_all_uses_pinned_to_40_char_sha(workflow_path: &Path, content: &str) {
    let mut uses_count = 0usize;
    for (idx, raw_line) in content.lines().enumerate() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let rest = trimmed
            .strip_prefix("uses:")
            .or_else(|| trimmed.strip_prefix("- uses:"));
        let Some(rest) = rest else {
            continue;
        };
        uses_count += 1;
        let value = rest
            .split('#')
            .next()
            .unwrap_or("")
            .trim()
            .trim_matches(|c| c == '"' || c == '\'');
        let Some((action, sha)) = value.rsplit_once('@') else {
            panic!(
                "{}:{}: `uses:` directive must pin an @<40-char-sha>: {raw_line}",
                workflow_path.display(),
                idx + 1
            );
        };
        assert!(
            !action.is_empty(),
            "{}:{}: empty action name in `uses:`: {raw_line}",
            workflow_path.display(),
            idx + 1
        );
        assert!(
            sha.len() == 40 && sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
            "{}:{}: `uses:` ref `{sha}` is not a 40-char lowercase hex SHA",
            workflow_path.display(),
            idx + 1
        );
    }
    assert!(
        uses_count > 0,
        "{}: expected at least one `uses:` directive",
        workflow_path.display()
    );
}

fn assert_top_level_permissions_contents_read(workflow_path: &Path, content: &str) {
    let mut in_top_permissions = false;
    let mut saw_top_permissions = false;
    let mut saw_contents_read = false;

    for raw_line in content.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let is_top_level = !raw_line.starts_with(' ') && !raw_line.starts_with('\t');
        if is_top_level {
            if trimmed == "permissions:" {
                in_top_permissions = true;
                saw_top_permissions = true;
            } else {
                in_top_permissions = false;
            }
            continue;
        }
        if in_top_permissions {
            let entry = trimmed.split('#').next().unwrap_or("").trim();
            if entry == "contents: read" {
                saw_contents_read = true;
            } else {
                panic!(
                    "{}: unexpected top-level permission `{entry}`; expected only `contents: read`",
                    workflow_path.display()
                );
            }
        }
    }

    assert!(
        saw_top_permissions && saw_contents_read,
        "{}: top-level `permissions:` must restrict to `contents: read`",
        workflow_path.display()
    );
}

fn assert_release_workflow_invariants(workflow_path: &Path, content: &str) {
    let mut in_jobs = false;
    let mut in_publish_job = false;
    let mut build_line: Option<usize> = None;
    let mut publish_line: Option<usize> = None;
    let mut publish_needs_build = false;
    let mut publish_tag_gate = false;

    for (idx, raw_line) in content.lines().enumerate() {
        let without_comment = raw_line.split('#').next().unwrap_or("");
        let trimmed = without_comment.trim();
        if trimmed.is_empty() {
            continue;
        }

        let is_top_level = !raw_line.starts_with(' ') && !raw_line.starts_with('\t');
        if is_top_level {
            in_jobs = trimmed == "jobs:";
            in_publish_job = false;
            continue;
        }

        if !in_jobs {
            continue;
        }

        let is_job_header = raw_line.starts_with("  ")
            && !raw_line
                .as_bytes()
                .get(2)
                .is_some_and(u8::is_ascii_whitespace);
        if is_job_header {
            in_publish_job = false;
            if trimmed == "build:" {
                build_line = Some(idx);
            } else if trimmed == "publish:" {
                publish_line = Some(idx);
                in_publish_job = true;
            }
            continue;
        }

        if in_publish_job {
            let is_job_key = raw_line.starts_with("    ")
                && raw_line
                    .as_bytes()
                    .get(4)
                    .is_some_and(|b| !b.is_ascii_whitespace());
            if is_job_key {
                if trimmed == "needs: build" {
                    publish_needs_build = true;
                } else if trimmed == "if: startsWith(github.ref, 'refs/tags/v')" {
                    publish_tag_gate = true;
                }
            }
        }
    }

    let build_pos = build_line.unwrap_or_else(|| {
        panic!(
            "{}: missing `build:` job under `jobs:`",
            workflow_path.display()
        )
    });
    let publish_pos = publish_line.unwrap_or_else(|| {
        panic!(
            "{}: missing `publish:` job under `jobs:`",
            workflow_path.display()
        )
    });
    assert!(
        publish_pos > build_pos,
        "{}: must define `publish:` after `build:`",
        workflow_path.display()
    );
    assert!(
        publish_needs_build,
        "{}: `publish` job must declare `needs: build`",
        workflow_path.display()
    );
    assert!(
        publish_tag_gate,
        "{}: `publish` job must gate on `if: startsWith(github.ref, 'refs/tags/v')`",
        workflow_path.display()
    );

    let release_required_snippets = [
        "x86_64-unknown-linux-gnu",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "${GITHUB_REF_NAME//\\//-}",
        "$env:GITHUB_REF_NAME -replace '/', '-'",
    ];
    for snippet in release_required_snippets {
        assert!(
            content.contains(snippet),
            "{}: missing required invariant: `{snippet}`",
            workflow_path.display()
        );
    }
}

#[test]
fn ci_parity_workflows_pin_shas_and_define_required_jobs() {
    let root = repo_root();
    let ci_path = root.join(".github/workflows/ci.yml");
    let release_path = root.join(".github/workflows/release.yml");

    let ci_content = fs::read_to_string(&ci_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", ci_path.display()));
    let release_content = fs::read_to_string(&release_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", release_path.display()));

    assert_all_uses_pinned_to_40_char_sha(&ci_path, &ci_content);
    assert_all_uses_pinned_to_40_char_sha(&release_path, &release_content);

    assert_top_level_permissions_contents_read(&ci_path, &ci_content);
    assert_top_level_permissions_contents_read(&release_path, &release_content);

    // CI workflow invariants
    let ci_required_snippets = [
        "[ubuntu-latest, macos-latest, windows-latest]",
        "cargo clippy --workspace --all-targets --locked -- -D warnings",
        "cargo test --workspace --locked",
        "cargo doc --no-deps --workspace --locked",
        "cargo package --locked",
        "cargo install cargo-audit --locked",
        "cargo audit --deny warnings",
        "bash -n scripts/phased-step.sh scripts/neon-dispatch",
        "linux-git-build:",
    ];
    for snippet in ci_required_snippets {
        assert!(
            ci_content.contains(snippet),
            "ci.yml missing required invariant: `{snippet}`"
        );
    }

    // Release workflow invariants
    assert_release_workflow_invariants(&release_path, &release_content);
}

#[test]
fn ci_parity_release_workflow_check_handles_crlf_line_endings() {
    let root = repo_root();
    let release_path = root.join(".github/workflows/release.yml");
    let release_content = fs::read_to_string(&release_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", release_path.display()));

    let crlf_content = release_content.replace("\r\n", "\n").replace('\n', "\r\n");
    assert!(
        crlf_content.contains("\r\n"),
        "expected synthetic CRLF workflow content"
    );

    assert_all_uses_pinned_to_40_char_sha(&release_path, &crlf_content);
    assert_top_level_permissions_contents_read(&release_path, &crlf_content);
    assert_release_workflow_invariants(&release_path, &crlf_content);
}

fn assert_panics_with<F: FnOnce() + std::panic::UnwindSafe>(f: F, expected_substring: &str) {
    let err = std::panic::catch_unwind(f)
        .expect_err("expected panic from assert_release_workflow_invariants");
    let msg = if let Some(s) = err.downcast_ref::<&str>() {
        (*s).to_owned()
    } else if let Some(s) = err.downcast_ref::<String>() {
        s.clone()
    } else {
        panic!("unexpected non-string panic payload");
    };
    assert!(
        msg.contains(expected_substring),
        "expected panic message to contain `{expected_substring}`, got: `{msg}`"
    );
}

#[test]
fn ci_parity_release_workflow_check_rejects_missing_or_reordered_publish_job() {
    let synthetic_path = Path::new("synthetic-release.yml");

    let reordered_crlf = [
        "name: Release",
        "jobs:",
        "  publish:",
        "    needs: build",
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "  build:",
        "    # x86_64-unknown-linux-gnu aarch64-apple-darwin x86_64-pc-windows-msvc",
        "    # ${GITHUB_REF_NAME//\\//-}",
        "    # $env:GITHUB_REF_NAME -replace '/', '-'",
        "",
    ]
    .join("\r\n");

    assert_panics_with(
        || assert_release_workflow_invariants(synthetic_path, &reordered_crlf),
        "must define `publish:` after `build:`",
    );

    let missing_publish_crlf = [
        "name: Release",
        "jobs:",
        "  build:",
        "    # x86_64-unknown-linux-gnu aarch64-apple-darwin x86_64-pc-windows-msvc",
        "    # ${GITHUB_REF_NAME//\\//-}",
        "    # $env:GITHUB_REF_NAME -replace '/', '-'",
        "",
    ]
    .join("\r\n");

    assert_panics_with(
        || assert_release_workflow_invariants(synthetic_path, &missing_publish_crlf),
        "missing `publish:` job under `jobs:`",
    );

    let missing_needs_crlf = [
        "name: Release",
        "jobs:",
        "  build:",
        "    # x86_64-unknown-linux-gnu aarch64-apple-darwin x86_64-pc-windows-msvc",
        "    # ${GITHUB_REF_NAME//\\//-}",
        "    # $env:GITHUB_REF_NAME -replace '/', '-'",
        "  publish:",
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "",
    ]
    .join("\r\n");

    assert_panics_with(
        || assert_release_workflow_invariants(synthetic_path, &missing_needs_crlf),
        "`publish` job must declare `needs: build`",
    );
}

#[test]
fn ci_parity_release_workflow_check_rejects_step_level_publish_gate() {
    let synthetic_path = Path::new("synthetic-release.yml");

    let step_level_gate_crlf = [
        "name: Release",
        "jobs:",
        "  build:",
        "    # x86_64-unknown-linux-gnu aarch64-apple-darwin x86_64-pc-windows-msvc",
        "    # ${GITHUB_REF_NAME//\\//-}",
        "    # $env:GITHUB_REF_NAME -replace '/', '-'",
        "  publish:",
        "    needs: build",
        "    steps:",
        "      - name: Publish GitHub Release",
        "        if: startsWith(github.ref, 'refs/tags/v')",
        "        run: echo publish",
        "",
    ]
    .join("\r\n");

    assert_panics_with(
        || assert_release_workflow_invariants(synthetic_path, &step_level_gate_crlf),
        "`publish` job must gate on `if: startsWith(github.ref, 'refs/tags/v')`",
    );
}

#[test]
fn ci_parity_cargo_metadata_and_release_docs_present() {
    let root = repo_root();
    let cargo_toml_path = root.join("Cargo.toml");
    let cargo_raw = fs::read_to_string(&cargo_toml_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", cargo_toml_path.display()));
    let manifest: toml::Value = cargo_raw
        .parse()
        .expect("Cargo.toml must parse as valid TOML");

    let package = manifest
        .get("package")
        .and_then(toml::Value::as_table)
        .expect("Cargo.toml must have a [package] table");

    assert_eq!(
        package.get("name").and_then(toml::Value::as_str),
        Some("rocket-bench")
    );
    assert_eq!(
        package.get("repository").and_then(toml::Value::as_str),
        Some("https://github.com/TheInfoMoose/Rocket-Bench")
    );
    assert_eq!(
        package.get("license").and_then(toml::Value::as_str),
        Some("MIT")
    );
    assert_eq!(
        package.get("readme").and_then(toml::Value::as_str),
        Some("README.md")
    );

    for doc_file in ["README.md", "LICENSE"] {
        let doc_path = root.join(doc_file);
        let text = fs::read_to_string(&doc_path)
            .unwrap_or_else(|e| panic!("{doc_file} must exist and be readable: {e}"));
        assert!(!text.trim().is_empty(), "{doc_file} must be non-empty");
    }

    let excludes: Vec<&str> = package
        .get("exclude")
        .and_then(toml::Value::as_array)
        .expect("Cargo.toml [package] must define `exclude` array")
        .iter()
        .filter_map(toml::Value::as_str)
        .collect();

    let required_excludes = [
        ".github/**",
        ".orrery/**",
        ".phased/**",
        ".tracker/**",
        "scripts/**",
        "STEPPED_IMPLEMENTATION_PLAN.md",
        "Rocket Factory.md",
    ];
    for entry in required_excludes {
        assert!(
            excludes.contains(&entry),
            "Cargo.toml package.exclude missing required entry: `{entry}`"
        );
    }
}

#[test]
fn ci_parity_release_archive_packaging_and_sha256_verification() {
    let root = repo_root();
    let bin_path = PathBuf::from(env!("CARGO_BIN_EXE_rktb"));
    let readme_path = root.join("README.md");
    let license_path = root.join("LICENSE");

    let safe_ref = sanitize_ref("feature/release-check");
    assert_eq!(safe_ref, "feature-release-check");

    #[cfg(unix)]
    {
        let tempdir = tempfile::tempdir().expect("create tempdir");
        let stage_dir = tempdir.path().join("stage");
        let dist_dir = tempdir.path().join("dist");
        fs::create_dir_all(&stage_dir).expect("create stage dir");
        fs::create_dir_all(&dist_dir).expect("create dist dir");

        fs::copy(&bin_path, stage_dir.join("rktb")).expect("copy rktb binary");
        fs::copy(&readme_path, stage_dir.join("README.md")).expect("copy README.md");
        fs::copy(&license_path, stage_dir.join("LICENSE")).expect("copy LICENSE");

        let asset_name = format!("rktb-{safe_ref}-x86_64-unknown-linux-gnu.tar.gz");
        let archive_path = dist_dir.join(&asset_name);

        let tar_create = Command::new("tar")
            .arg("-C")
            .arg(&stage_dir)
            .arg("-czf")
            .arg(&archive_path)
            .args(["rktb", "README.md", "LICENSE"])
            .output()
            .expect("invoke tar -czf");
        assert!(
            tar_create.status.success(),
            "tar -czf failed: {}",
            String::from_utf8_lossy(&tar_create.stderr)
        );

        let (checksum_tool, checksum_args, checksum_output) = match Command::new("sha256sum")
            .arg(&asset_name)
            .current_dir(&dist_dir)
            .output()
        {
            Ok(out) => ("sha256sum", vec!["-c"], out),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                let out = Command::new("shasum")
                    .args(["-a", "256", &asset_name])
                    .current_dir(&dist_dir)
                    .output()
                    .expect("invoke shasum -a 256");
                ("shasum", vec!["-a", "256", "-c"], out)
            }
            Err(err) => panic!("failed to invoke sha256sum: {err}"),
        };
        assert!(
            checksum_output.status.success(),
            "{checksum_tool} failed: {}",
            String::from_utf8_lossy(&checksum_output.stderr)
        );
        let sha256_file_name = format!("{asset_name}.sha256");
        let sha256_path = dist_dir.join(&sha256_file_name);
        fs::write(&sha256_path, &checksum_output.stdout).expect("write .sha256 file");

        let verify_output = Command::new(checksum_tool)
            .args(&checksum_args)
            .arg(&sha256_file_name)
            .current_dir(&dist_dir)
            .output()
            .expect("invoke checksum verification");
        assert!(
            verify_output.status.success(),
            "{checksum_tool} -c failed: stdout={}, stderr={}",
            String::from_utf8_lossy(&verify_output.stdout),
            String::from_utf8_lossy(&verify_output.stderr)
        );

        let tar_list = Command::new("tar")
            .arg("-tzf")
            .arg(&archive_path)
            .output()
            .expect("invoke tar -tzf");
        assert!(
            tar_list.status.success(),
            "tar -tzf failed: {}",
            String::from_utf8_lossy(&tar_list.stderr)
        );
        let listing = String::from_utf8_lossy(&tar_list.stdout);
        let members: Vec<&str> = listing
            .lines()
            .map(|line| line.trim().trim_start_matches("./"))
            .collect();
        for expected in ["rktb", "README.md", "LICENSE"] {
            assert!(
                members.contains(&expected),
                "archive listing missing `{expected}`; got: {members:?}"
            );
        }
    }

    #[cfg(not(unix))]
    {
        for path in [&bin_path, &readme_path, &license_path] {
            let meta = fs::metadata(path)
                .unwrap_or_else(|e| panic!("expected {} to exist: {e}", path.display()));
            assert!(
                meta.is_file() && meta.len() > 0,
                "expected {} to be a non-empty file",
                path.display()
            );
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn ci_parity_phased_step_fingerprint_handles_paths_with_spaces() {
    let script_path = repo_root().join("scripts/phased-step.sh");
    let tempdir = tempfile::tempdir().expect("create tempdir");
    let repo_dir = tempdir.path();

    let run_git = |args: &[&str]| {
        let out = Command::new("git")
            .args(args)
            .current_dir(repo_dir)
            .output()
            .unwrap_or_else(|e| panic!("failed to run git {args:?}: {e}"));
        assert!(
            out.status.success(),
            "git {args:?} failed: stdout={}, stderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    };

    run_git(&["init"]);
    run_git(&["config", "user.name", "testuser"]);
    run_git(&["config", "user.email", "testuser@example.com"]);

    let plan_content = "\
# Test Plan

**Workflow:** phased
**Base gate:** `true`
**Forbidden paths:** `STEPPED_IMPLEMENTATION_PLAN.md`

### STEP 1A: Update gitignore

```text
[STEP_ID]
STEP 1A: Update gitignore

[SCOPE_LOCK]
ALLOWED_FILES:
  - .gitignore

[PRE_GATE]
true

[POST_GATE]
true

[HALT_INVARIANT]
Halt.
```
";
    fs::write(
        repo_dir.join("STEPPED_IMPLEMENTATION_PLAN.md"),
        plan_content,
    )
    .expect("write minimal phased plan");
    run_git(&["add", "STEPPED_IMPLEMENTATION_PLAN.md"]);
    run_git(&["-c", "commit.gpgsign=false", "commit", "-m", "init"]);

    let agents_dir = repo_dir.join(".agents");
    fs::create_dir_all(&agents_dir).expect("create .agents dir");
    let note_path = agents_dir.join("my note.txt");
    fs::write(&note_path, "initial note\n").expect("write untracked file with space");

    let run_phased = |args: &[&str]| {
        Command::new("bash")
            .arg(&script_path)
            .args(args)
            .current_dir(repo_dir)
            .output()
            .unwrap_or_else(|e| panic!("failed to run phased-step.sh {args:?}: {e}"))
    };

    let start_out = run_phased(&["start", "1A"]);
    assert!(
        start_out.status.success(),
        "phased-step.sh start 1A failed: stdout={}, stderr={}",
        String::from_utf8_lossy(&start_out.stdout),
        String::from_utf8_lossy(&start_out.stderr)
    );

    let snap_tree_path = repo_dir.join(".git/phased/steps/1A/tree");
    let snap_tree = fs::read_to_string(&snap_tree_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", snap_tree_path.display()));
    let matched_line = snap_tree
        .lines()
        .find_map(|line| line.strip_suffix("  .agents/my note.txt"))
        .unwrap_or_else(|| {
            panic!(
                "expected unquoted `  .agents/my note.txt` entry in snapshot tree, got:\n{snap_tree}"
            )
        });
    assert!(
        matched_line.len() == 64
            && matched_line
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
        "expected 64-char lowercase hex SHA-256 hash (not DELETED), got: `{matched_line}`"
    );

    fs::write(repo_dir.join(".gitignore"), ".agents/\n").expect("write .gitignore");

    let check_clean_out = run_phased(&["check", "1A", "--no-gate"]);
    assert!(
        check_clean_out.status.success(),
        "phased-step.sh check 1A --no-gate should pass for unchanged newly gitignored file with space: stdout={}, stderr={}",
        String::from_utf8_lossy(&check_clean_out.stdout),
        String::from_utf8_lossy(&check_clean_out.stderr)
    );

    fs::write(&note_path, "modified note\n").expect("modify file with space");

    let check_dirty_out = run_phased(&["check", "1A", "--no-gate"]);
    assert!(
        !check_dirty_out.status.success(),
        "phased-step.sh check 1A --no-gate must fail after modifying `.agents/my note.txt`"
    );
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&check_dirty_out.stdout),
        String::from_utf8_lossy(&check_dirty_out.stderr)
    );
    assert!(
        combined.contains(".agents/my note.txt"),
        "expected check failure output to report `.agents/my note.txt`, got:\n{combined}"
    );
}

fn parse_semver_core(version: &str) -> (u64, u64, u64) {
    let core = version.split(['-', '+']).next().unwrap_or(version);
    let mut parts = core.split('.');
    let major = parts
        .next()
        .and_then(|p| p.parse::<u64>().ok())
        .unwrap_or_else(|| panic!("invalid semver major in `{version}`"));
    let minor = parts
        .next()
        .and_then(|p| p.parse::<u64>().ok())
        .unwrap_or_else(|| panic!("invalid semver minor in `{version}`"));
    let patch = parts
        .next()
        .and_then(|p| p.parse::<u64>().ok())
        .unwrap_or_else(|| panic!("invalid semver patch in `{version}`"));
    assert!(
        parts.next().is_none(),
        "unexpected extra semver component in `{version}`"
    );
    (major, minor, patch)
}

#[test]
fn ci_parity_cargo_lock_excludes_flagged_rustsec_crates() {
    let lock_path = repo_root().join("Cargo.lock");
    let lock_raw = fs::read_to_string(&lock_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", lock_path.display()));
    let lock: toml::Value = toml::from_str(&lock_raw).expect("Cargo.lock must parse as valid TOML");
    let packages = lock
        .get("package")
        .and_then(toml::Value::as_array)
        .expect("Cargo.lock must contain [[package]] entries");

    let mut saw_ratatui = false;
    let mut saw_crossterm = false;

    for pkg in packages {
        let name = pkg
            .get("name")
            .and_then(toml::Value::as_str)
            .expect("Cargo.lock [[package]] entry must have a `name`");
        let version = pkg
            .get("version")
            .and_then(toml::Value::as_str)
            .expect("Cargo.lock [[package]] entry must have a `version`");

        match name {
            "ratatui" => {
                assert!(
                    version.starts_with("0.30."),
                    "expected `ratatui` in Cargo.lock to be 0.30.x, found `{version}`"
                );
                saw_ratatui = true;
            }
            "crossterm" => {
                assert!(
                    version.starts_with("0.29."),
                    "expected `crossterm` in Cargo.lock to be 0.29.x, found `{version}`"
                );
                saw_crossterm = true;
            }
            "paste" => {
                panic!(
                    "Cargo.lock must not contain unmaintained crate `paste` (RUSTSEC-2024-0436), found `{version}`"
                );
            }
            "lru" => {
                let parsed = parse_semver_core(version);
                assert!(
                    parsed >= (0, 18, 2),
                    "Cargo.lock `lru` version `{version}` must be >= 0.18.2 (RUSTSEC-2026-0002 / RUSTSEC-2026-0253)"
                );
            }
            _ => {}
        }
    }

    assert!(saw_ratatui, "Cargo.lock must contain a `ratatui` package");
    assert!(
        saw_crossterm,
        "Cargo.lock must contain a `crossterm` package"
    );
}

#[test]
fn ci_parity_security_audit_uses_cargo_audit_without_audit_check_action() {
    let ci_path = repo_root().join(".github/workflows/ci.yml");
    let ci_content = fs::read_to_string(&ci_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", ci_path.display()));

    assert!(
        ci_content.contains("cargo install cargo-audit --locked"),
        "ci.yml must install cargo-audit with --locked"
    );
    assert!(
        ci_content.contains("cargo audit --deny warnings"),
        "ci.yml must run `cargo audit --deny warnings`"
    );
    assert!(
        !ci_content.contains("rustsec/audit-check"),
        "ci.yml must not reference deprecated `rustsec/audit-check`"
    );
    assert!(
        !ci_content.contains("checks: write"),
        "ci.yml must not grant `checks: write` permissions"
    );

    assert_top_level_permissions_contents_read(&ci_path, &ci_content);
    assert_all_uses_pinned_to_40_char_sha(&ci_path, &ci_content);
}
