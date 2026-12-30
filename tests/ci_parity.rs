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
        "bash -n scripts/phased-step.sh scripts/neon-dispatch",
        "linux-git-build:",
    ];
    for snippet in ci_required_snippets {
        assert!(
            ci_content.contains(snippet),
            "ci.yml missing required invariant: `{snippet}`"
        );
    }
    assert_security_audit_workflow_invariants(&ci_path, &ci_content);
    assert_ci_schedule_cron_avoids_top_of_hour(&ci_path, &ci_content);
    assert_ci_default_branch_is_main(&ci_path, &ci_content);

    // Release workflow invariants
    assert_release_workflow_invariants(&release_path, &release_content);
    assert_release_notes_workflow_invariants(&release_path, &release_content);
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
    assert_release_notes_workflow_invariants(&release_path, &crlf_content);
}

fn assert_panics_with<F: FnOnce() + std::panic::UnwindSafe>(f: F, expected_substring: &str) {
    let err = match std::panic::catch_unwind(f) {
        Ok(()) => {
            panic!("expected panic containing `{expected_substring}`, but closure did not panic")
        }
        Err(err) => err,
    };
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
    let manifest: toml::Value =
        toml::from_str(&cargo_raw).expect("Cargo.toml must parse as valid TOML");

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

fn is_semver_at_least(version: &str, min_stable: (u64, u64, u64)) -> bool {
    let without_build = match version.split_once('+') {
        Some((before_build, build)) => {
            assert!(
                !build.is_empty(),
                "empty semver build metadata in `{version}`"
            );
            before_build
        }
        None => version,
    };

    let (core, has_prerelease) = match without_build.split_once('-') {
        Some((core, prerelease)) => {
            assert!(
                !prerelease.is_empty(),
                "empty semver pre-release suffix in `{version}`"
            );
            (core, true)
        }
        None => (without_build, false),
    };

    let parse_component = |part: Option<&str>, label: &str| -> u64 {
        let raw = part.unwrap_or_else(|| panic!("missing semver {label} in `{version}`"));
        assert!(
            !raw.is_empty() && raw.bytes().all(|b| b.is_ascii_digit()),
            "invalid semver {label} in `{version}`"
        );
        raw.parse::<u64>()
            .unwrap_or_else(|_| panic!("invalid semver {label} in `{version}`"))
    };

    let mut parts = core.split('.');
    let major = parse_component(parts.next(), "major");
    let minor = parse_component(parts.next(), "minor");
    let patch = parse_component(parts.next(), "patch");
    assert!(
        parts.next().is_none(),
        "unexpected extra semver component in `{version}`"
    );

    let core_tuple = (major, minor, patch);
    core_tuple > min_stable || (core_tuple == min_stable && !has_prerelease)
}

#[test]
fn ci_parity_semver_rejects_prerelease_below_minimum_and_accepts_stable_or_higher() {
    let min_stable = (0, 18, 2);

    for version in [
        "0.18.2",
        "0.18.2+build.1",
        "0.18.2+exp-2026",
        "0.18.3-alpha.1",
        "0.18.5",
        "1.0.0-rc.1",
    ] {
        assert!(
            is_semver_at_least(version, min_stable),
            "expected `{version}` to satisfy >= 0.18.2"
        );
    }

    for version in [
        "0.18.1",
        "0.18.2-alpha.1",
        "0.18.2-rc.1+build.5",
        "0.18.2-0",
        "0.17.9",
    ] {
        assert!(
            !is_semver_at_least(version, min_stable),
            "expected `{version}` to be rejected as < 0.18.2"
        );
    }
}

#[test]
fn ci_parity_semver_rejects_malformed_version_strings() {
    for version in [
        "0.18",
        "0.18.2.1",
        "0.18.2-",
        "0.18.2+",
        "0.18.2-+meta",
        "not-a-version",
    ] {
        let result = std::panic::catch_unwind(|| is_semver_at_least(version, (0, 18, 2)));
        let err = match result {
            Ok(outcome) => panic!(
                "expected `{version}` to panic as malformed SemVer, but returned `{outcome}`"
            ),
            Err(err) => err,
        };
        let message = err
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| err.downcast_ref::<&str>().copied())
            .unwrap_or("");
        assert!(
            message.contains(version),
            "expected panic diagnostic for `{version}` to contain `{version}`, got `{message}`"
        );
    }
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
    let mut saw_serde = false;
    let mut saw_serde_core = false;
    let mut saw_serde_derive = false;
    let mut saw_serde_json = false;
    let mut saw_toml = false;
    let mut saw_ron = false;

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
                assert!(
                    is_semver_at_least(version, (0, 18, 2)),
                    "Cargo.lock `lru` version `{version}` must be >= 0.18.2 (RUSTSEC-2026-0002 / RUSTSEC-2026-0253)"
                );
            }
            "serde_json" => {
                assert!(
                    is_semver_at_least(version, (1, 0, 157)),
                    "Cargo.lock `serde_json` version `{version}` must be >= 1.0.157 (RUSTSEC-2026-0649 / RUSTSEC-2026-0650 / RUSTSEC-2026-0659)"
                );
                saw_serde_json = true;
            }
            "serde" | "serde_core" | "serde_derive" => {
                assert!(
                    is_semver_at_least(version, (1, 0, 230)),
                    "Cargo.lock `{name}` version `{version}` must be >= 1.0.230 (excludes yanked 1.0.229)"
                );
                match name {
                    "serde" => saw_serde = true,
                    "serde_core" => saw_serde_core = true,
                    "serde_derive" => saw_serde_derive = true,
                    _ => unreachable!(),
                }
            }
            "toml" => {
                assert!(
                    is_semver_at_least(version, (1, 2, 0)),
                    "Cargo.lock `toml` version `{version}` must be >= 1.2.0"
                );
                saw_toml = true;
            }
            "ron" => {
                assert!(
                    is_semver_at_least(version, (0, 12, 0)),
                    "Cargo.lock `ron` version `{version}` must be >= 0.12.0"
                );
                saw_ron = true;
            }
            _ => {}
        }
    }

    assert!(saw_ratatui, "Cargo.lock must contain a `ratatui` package");
    assert!(
        saw_crossterm,
        "Cargo.lock must contain a `crossterm` package"
    );
    assert!(
        saw_serde_json,
        "Cargo.lock must contain a `serde_json` package"
    );
    assert!(saw_serde, "Cargo.lock must contain a `serde` package");
    assert!(
        saw_serde_core,
        "Cargo.lock must contain a `serde_core` package"
    );
    assert!(
        saw_serde_derive,
        "Cargo.lock must contain a `serde_derive` package"
    );
    assert!(saw_toml, "Cargo.lock must contain a `toml` package");
    assert!(saw_ron, "Cargo.lock must contain a `ron` package");
}

fn dependency_version_spec<'a>(deps: &'a toml::Value, name: &str) -> &'a str {
    let entry = deps
        .get(name)
        .unwrap_or_else(|| panic!("Cargo.toml [dependencies] must declare `{name}`"));
    if let Some(version) = entry.as_str() {
        return version;
    }
    entry
        .as_table()
        .and_then(|table| table.get("version"))
        .and_then(toml::Value::as_str)
        .unwrap_or_else(|| {
            panic!(
                "Cargo.toml [dependencies].{name} must be a version string or a table with `version`"
            )
        })
}

fn strip_leading_version_comparator(spec: &str) -> &str {
    let trimmed = spec.trim();
    if let Some(rest) = trimmed.strip_prefix(">=") {
        rest.trim()
    } else if let Some(rest) = trimmed.strip_prefix('^') {
        rest.trim()
    } else {
        trimmed
    }
}

#[test]
fn ci_parity_cargo_toml_requires_patched_serde_and_serde_json() {
    let manifest_path = repo_root().join("Cargo.toml");
    let manifest_raw = fs::read_to_string(&manifest_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", manifest_path.display()));
    let manifest: toml::Value =
        toml::from_str(&manifest_raw).expect("Cargo.toml must parse as valid TOML");
    let deps = manifest
        .get("dependencies")
        .expect("Cargo.toml must contain [dependencies]");

    let serde_spec = dependency_version_spec(deps, "serde");
    let serde_version = strip_leading_version_comparator(serde_spec);
    assert!(
        is_semver_at_least(serde_version, (1, 0, 230)),
        "Cargo.toml [dependencies].serde `{serde_spec}` must require >= 1.0.230 (excludes yanked 1.0.229)"
    );

    let serde_json_spec = dependency_version_spec(deps, "serde_json");
    let serde_json_version = strip_leading_version_comparator(serde_json_spec);
    assert!(
        is_semver_at_least(serde_json_version, (1, 0, 157)),
        "Cargo.toml [dependencies].serde_json `{serde_json_spec}` must require >= 1.0.157 (RUSTSEC-2026-0649 / RUSTSEC-2026-0650 / RUSTSEC-2026-0659)"
    );
}

fn is_manifest_semver_at_least(spec: &str, min_stable: (u64, u64, u64)) -> bool {
    let version = strip_leading_version_comparator(spec);
    let without_build = match version.split_once('+') {
        Some((before_build, build)) => {
            if build.is_empty() {
                return false;
            }
            before_build
        }
        None => version,
    };

    let (core, has_prerelease) = match without_build.split_once('-') {
        Some((core, prerelease)) => {
            if prerelease.is_empty() {
                return false;
            }
            (core, true)
        }
        None => (without_build, false),
    };

    let parse_component = |part: Option<&str>| -> Option<u64> {
        let raw = part?;
        if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        raw.parse::<u64>().ok()
    };

    let mut parts = core.split('.');
    let Some(major) = parse_component(parts.next()) else {
        return false;
    };
    let Some(minor) = parse_component(parts.next()) else {
        return false;
    };
    let patch = match parts.next() {
        Some(raw) => match parse_component(Some(raw)) {
            Some(val) => val,
            None => return false,
        },
        None => {
            if has_prerelease {
                return false;
            }
            0
        }
    };
    if parts.next().is_some() {
        return false;
    }

    let core_tuple = (major, minor, patch);
    core_tuple > min_stable || (core_tuple == min_stable && !has_prerelease)
}

#[test]
fn ci_parity_cargo_toml_requires_modern_toml_and_ron() {
    let manifest_path = repo_root().join("Cargo.toml");
    let manifest_raw = fs::read_to_string(&manifest_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", manifest_path.display()));
    let manifest: toml::Value =
        toml::from_str(&manifest_raw).expect("Cargo.toml must parse as valid TOML");
    let deps = manifest
        .get("dependencies")
        .expect("Cargo.toml must contain [dependencies]");

    let toml_spec = dependency_version_spec(deps, "toml");
    assert!(
        is_manifest_semver_at_least(toml_spec, (1, 2, 0)),
        "Cargo.toml [dependencies].toml `{toml_spec}` must require >= 1.2.0"
    );

    let ron_spec = dependency_version_spec(deps, "ron");
    assert!(
        is_manifest_semver_at_least(ron_spec, (0, 12, 0)),
        "Cargo.toml [dependencies].ron `{ron_spec}` must require >= 0.12.0"
    );

    for (spec, min) in [
        ("1.2", (1, 2, 0)),
        ("^0.12", (0, 12, 0)),
        (">= 1.2.3", (1, 2, 0)),
        ("1.2.0+spec-1.1.0", (1, 2, 0)),
        ("1.2.1-rc.1", (1, 2, 0)),
    ] {
        assert!(
            is_manifest_semver_at_least(spec, min),
            "expected manifest spec `{spec}` to satisfy >= {min:?}"
        );
    }

    for (spec, min) in [
        ("0.8", (0, 12, 0)),
        ("1.1", (1, 2, 0)),
        ("1.2.0-rc.1", (1, 2, 0)),
        ("1.2-rc.1", (1, 2, 0)),
        ("1", (1, 0, 0)),
        ("1.2.3.4", (1, 2, 0)),
        ("1.x", (1, 0, 0)),
        ("1.2.0-", (1, 2, 0)),
        ("1.2.0+", (1, 2, 0)),
        ("", (0, 0, 0)),
    ] {
        assert!(
            !is_manifest_semver_at_least(spec, min),
            "expected manifest spec `{spec}` to be rejected for >= {min:?}"
        );
    }
}

fn is_exact_semver(s: &str) -> bool {
    let mut parts = s.split('.');
    let (Some(major), Some(minor), Some(patch), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    [major, minor, patch]
        .iter()
        .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
}

fn key_contains_exact_version(key: &str, version: &str) -> bool {
    key.split(|c: char| !c.is_ascii_digit() && c != '.')
        .any(|token| token == version)
}

fn strip_yaml_quotes(s: &str) -> &str {
    let trimmed = s.trim();
    if trimmed.len() >= 2
        && ((trimmed.starts_with('"') && trimmed.ends_with('"'))
            || (trimmed.starts_with('\'') && trimmed.ends_with('\'')))
    {
        &trimmed[1..trimmed.len() - 1]
    } else {
        trimmed
    }
}

fn is_yaml_block_scalar_header(val: &str) -> bool {
    matches!(val, "|" | "|-" | "|+" | ">" | ">-" | ">+")
}

fn is_exact_cache_hit_guard(if_expr: &str, cache_id: &str) -> bool {
    let trimmed = if_expr.split('#').next().unwrap_or("").trim();
    let unquoted = if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        trimmed[1..trimmed.len() - 1].replace("\\\"", "\"")
    } else if trimmed.len() >= 2 && trimmed.starts_with('\'') && trimmed.ends_with('\'') {
        trimmed[1..trimmed.len() - 1].replace("''", "'")
    } else {
        trimmed.to_owned()
    };
    let unquoted = unquoted.trim();
    let unwrapped = unquoted
        .strip_prefix("${{")
        .and_then(|s| s.strip_suffix("}}"))
        .map(str::trim)
        .unwrap_or(unquoted);
    let expected_single = format!("steps.{cache_id}.outputs.cache-hit != 'true'");
    let expected_double = format!("steps.{cache_id}.outputs.cache-hit != \"true\"");
    unwrapped == expected_single || unwrapped == expected_double
}

#[derive(Default)]
struct SecurityStep {
    id: Option<String>,
    uses_cache_line: Option<usize>,
    with_path: Option<String>,
    with_key: Option<String>,
    if_expr: Option<String>,
    continue_on_error: Option<String>,
    shell: Option<String>,
    run_lines: Vec<(usize, String, String)>,
}

struct SecurityStepParser<'a> {
    workflow_path: &'a Path,
    with_block_col: Option<usize>,
    run_block_col: Option<usize>,
}

impl SecurityStepParser<'_> {
    fn apply_key(
        &mut self,
        idx: usize,
        raw_line: &str,
        key_col: usize,
        key_text: &str,
        step: &mut SecurityStep,
    ) {
        if let Some(id_rest) = key_text.strip_prefix("id:") {
            let val = strip_yaml_quotes(id_rest);
            if !val.is_empty() {
                step.id = Some(val.to_owned());
            }
        } else if let Some(uses_rest) = key_text.strip_prefix("uses:") {
            let value = strip_yaml_quotes(uses_rest);
            if let Some(sha) = value.strip_prefix("actions/cache@") {
                assert!(
                    sha.len() == 40 && sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
                    "{}:{}: `actions/cache` ref `{sha}` is not a 40-char lowercase hex SHA",
                    self.workflow_path.display(),
                    idx + 1
                );
                step.uses_cache_line = Some(idx);
            }
        } else if let Some(if_rest) = key_text.strip_prefix("if:") {
            step.if_expr = Some(if_rest.trim().to_owned());
        } else if let Some(continue_rest) = key_text.strip_prefix("continue-on-error:") {
            step.continue_on_error = Some(continue_rest.trim().to_owned());
        } else if let Some(shell_rest) = key_text.strip_prefix("shell:") {
            step.shell = Some(shell_rest.trim().to_owned());
        } else if key_text == "with:" {
            self.with_block_col = Some(key_col);
        } else if let Some(run_rest) = key_text.strip_prefix("run:") {
            let val = run_rest.trim();
            if is_yaml_block_scalar_header(val) {
                self.run_block_col = Some(key_col);
            } else if !val.is_empty() {
                step.run_lines
                    .push((idx, strip_yaml_quotes(val).to_owned(), raw_line.to_owned()));
            }
        }
    }
}

fn assert_security_audit_workflow_invariants(workflow_path: &Path, content: &str) {
    assert_top_level_permissions_contents_read(workflow_path, content);
    assert_all_uses_pinned_to_40_char_sha(workflow_path, content);

    let mut in_jobs = false;
    let mut current_job: Option<&str> = None;
    let mut in_security_job = false;
    let mut saw_security_job = false;
    let mut in_steps = false;
    let mut step_list_indent: Option<usize> = None;
    let mut step_key_col: Option<usize> = None;
    let mut parser = SecurityStepParser {
        workflow_path,
        with_block_col: None,
        run_block_col: None,
    };
    let mut steps: Vec<SecurityStep> = Vec::new();

    for (idx, raw_line) in content.lines().enumerate() {
        let without_comment = raw_line.split('#').next().unwrap_or("");
        let trimmed = without_comment.trim();
        if trimmed.is_empty() {
            continue;
        }

        assert!(
            !trimmed.contains("rustsec/audit-check"),
            "{}:{}: workflow must not reference deprecated `rustsec/audit-check`",
            workflow_path.display(),
            idx + 1
        );

        let indent = raw_line.bytes().take_while(|&b| b == b' ').count();

        let is_top_level = !raw_line.starts_with(' ') && !raw_line.starts_with('\t');
        if is_top_level {
            in_jobs = trimmed == "jobs:";
            current_job = None;
            in_security_job = false;
            in_steps = false;
            step_list_indent = None;
            step_key_col = None;
            parser.with_block_col = None;
            parser.run_block_col = None;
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
            let job_name = trimmed.strip_suffix(':').unwrap_or(trimmed);
            current_job = Some(job_name);
            in_security_job = trimmed == "security-and-scripts:";
            if in_security_job {
                saw_security_job = true;
            }
            in_steps = false;
            step_list_indent = None;
            step_key_col = None;
            parser.with_block_col = None;
            parser.run_block_col = None;
            continue;
        }

        let is_sequence_item = trimmed == "-" || trimmed.starts_with("- ");
        let is_job_key = raw_line.starts_with("    ")
            && raw_line
                .as_bytes()
                .get(4)
                .is_some_and(|b| !b.is_ascii_whitespace())
            && !is_sequence_item;
        if is_job_key {
            if trimmed.starts_with("permissions:") {
                let job_name = current_job.unwrap_or("<unknown>");
                panic!(
                    "{}:{}: `{job_name}` job must not define job-level `permissions:`",
                    workflow_path.display(),
                    idx + 1
                );
            }
            if in_security_job {
                if trimmed.starts_with("continue-on-error:") {
                    panic!(
                        "{}:{}: `security-and-scripts` job must not define job-level `continue-on-error:`",
                        workflow_path.display(),
                        idx + 1
                    );
                }
                in_steps = trimmed == "steps:";
                step_list_indent = None;
                step_key_col = None;
                parser.with_block_col = None;
                parser.run_block_col = None;
            }
            continue;
        }

        if !in_security_job {
            continue;
        }

        assert!(
            !trimmed.contains("Swatinem/rust-cache"),
            "{}:{}: `security-and-scripts` job must not use `Swatinem/rust-cache`",
            workflow_path.display(),
            idx + 1
        );

        if !in_steps {
            continue;
        }

        if let Some(col) = parser.run_block_col {
            if indent > col {
                if let Some(step) = steps.last_mut() {
                    step.run_lines
                        .push((idx, trimmed.to_owned(), raw_line.to_owned()));
                }
                continue;
            }
            parser.run_block_col = None;
        }

        if parser.with_block_col.is_some_and(|col| indent <= col) {
            parser.with_block_col = None;
        }

        let is_new_step = match step_list_indent {
            Some(si) => indent == si && is_sequence_item,
            None => is_sequence_item,
        };

        if is_new_step {
            if step_list_indent.is_none() {
                step_list_indent = Some(indent);
            }
            parser.with_block_col = None;
            steps.push(SecurityStep::default());

            if trimmed == "-" {
                step_key_col = None;
            } else {
                let after_dash = &without_comment[indent + 1..];
                let extra_spaces = after_dash.bytes().take_while(|&b| b == b' ').count();
                let key_col = indent + 1 + extra_spaces;
                step_key_col = Some(key_col);
                let key_text = after_dash.trim();
                if let Some(step) = steps.last_mut() {
                    parser.apply_key(idx, raw_line, key_col, key_text, step);
                }
            }
            continue;
        }

        let Some(step) = steps.last_mut() else {
            continue;
        };

        if parser.with_block_col.is_some_and(|wcol| indent > wcol) {
            if let Some(path_rest) = trimmed.strip_prefix("path:") {
                step.with_path = Some(strip_yaml_quotes(path_rest).to_owned());
            } else if let Some(key_rest) = trimmed.strip_prefix("key:") {
                step.with_key = Some(strip_yaml_quotes(key_rest).to_owned());
            }
            continue;
        }

        if step_key_col.is_none() && step_list_indent.is_some_and(|si| indent > si) {
            step_key_col = Some(indent);
        }

        if step_key_col.is_some_and(|col| indent == col) {
            parser.apply_key(idx, raw_line, indent, trimmed, step);
        }
    }

    assert!(
        saw_security_job,
        "{}: missing `security-and-scripts:` job under `jobs:`",
        workflow_path.display()
    );

    let cache_steps: Vec<(usize, &SecurityStep)> = steps
        .iter()
        .enumerate()
        .filter(|(_, step)| step.uses_cache_line.is_some())
        .collect();
    assert!(
        !cache_steps.is_empty(),
        "{}: `security-and-scripts` must cache `cargo-audit` with pinned `actions/cache`",
        workflow_path.display()
    );

    let (cache_step_idx, cache_step) = cache_steps
        .iter()
        .copied()
        .find(|(_, step)| step.with_path.as_deref() == Some("~/.cargo/bin/cargo-audit"))
        .unwrap_or_else(|| {
            panic!(
                "{}: `actions/cache` step in `security-and-scripts` must cache `~/.cargo/bin/cargo-audit`",
                workflow_path.display()
            )
        });
    let cache_id = cache_step.id.as_deref().unwrap_or_else(|| {
        panic!(
            "{}: `actions/cache` step in `security-and-scripts` must define a non-empty `id:`",
            workflow_path.display()
        )
    });
    let cache_key_val = cache_step.with_key.as_deref().unwrap_or_else(|| {
        panic!(
            "{}: `actions/cache` step in `security-and-scripts` must define a `key:`",
            workflow_path.display()
        )
    });

    let mut install_step_info: Option<(usize, String)> = None;
    let mut audit_step_idx: Option<usize> = None;

    const FORBIDDEN_SHELL_CHARS: [char; 10] = ['|', '&', ';', '<', '>', '(', ')', '`', '$', '\\'];

    for (step_idx, step) in steps.iter().enumerate() {
        for (line_idx, cmd, raw_line) in &step.run_lines {
            let leading = cmd.split(['|', '&', ';']).next().unwrap_or("");
            let leading_tokens: Vec<&str> = leading.split_whitespace().collect();
            if leading_tokens.starts_with(&["cargo", "install", "cargo-audit"]) {
                assert!(
                    !cmd.contains(FORBIDDEN_SHELL_CHARS),
                    "{}:{}: `cargo install cargo-audit` must not use shell operators, redirection, subshells, expansion, or line continuation: {raw_line}",
                    workflow_path.display(),
                    line_idx + 1
                );
                let tokens: Vec<&str> = cmd.split_whitespace().collect();
                let has_locked = tokens.contains(&"--locked");
                let version = tokens
                    .windows(2)
                    .find(|w| w[0] == "--version")
                    .map(|w| strip_yaml_quotes(w[1]));
                let Some(ver) = version.filter(|v| is_exact_semver(v)) else {
                    panic!(
                        "{}:{}: `cargo install cargo-audit` must pin an exact `--version <MAJOR.MINOR.PATCH>`: {raw_line}",
                        workflow_path.display(),
                        line_idx + 1
                    );
                };
                assert!(
                    has_locked,
                    "{}:{}: `cargo install cargo-audit` must pass `--locked`: {raw_line}",
                    workflow_path.display(),
                    line_idx + 1
                );
                if install_step_info.is_none() {
                    install_step_info = Some((step_idx, ver.to_owned()));
                }
            } else if leading_tokens.starts_with(&["cargo", "audit"]) {
                assert!(
                    !cmd.contains(FORBIDDEN_SHELL_CHARS),
                    "{}:{}: `cargo audit` must not use shell operators, redirection, subshells, expansion, or line continuation: {raw_line}",
                    workflow_path.display(),
                    line_idx + 1
                );
                let tokens: Vec<&str> = cmd.split_whitespace().collect();
                assert!(
                    tokens == ["cargo", "audit", "--deny", "warnings"],
                    "{}:{}: `cargo audit` must run exact command `cargo audit --deny warnings`: {raw_line}",
                    workflow_path.display(),
                    line_idx + 1
                );
                if audit_step_idx.is_none() {
                    audit_step_idx = Some(step_idx);
                }
            }
        }
    }

    let (install_step_idx, install_ver) = install_step_info.unwrap_or_else(|| {
        panic!(
            "{}: `security-and-scripts` must run `cargo install cargo-audit --version <MAJOR.MINOR.PATCH> --locked`",
            workflow_path.display()
        )
    });

    assert!(
        key_contains_exact_version(cache_key_val, &install_ver),
        "{}: `actions/cache` key `{cache_key_val}` must include exact pinned `cargo-audit` version `{install_ver}`",
        workflow_path.display()
    );

    let install_if = steps[install_step_idx].if_expr.as_deref().unwrap_or_else(|| {
        panic!(
            "{}: `cargo install cargo-audit` in `security-and-scripts` must be guarded by `steps.{cache_id}.outputs.cache-hit != 'true'`",
            workflow_path.display()
        )
    });
    assert!(
        is_exact_cache_hit_guard(install_if, cache_id),
        "{}: `cargo install cargo-audit` step `if:` (`{install_if}`) must match `steps.{cache_id}.outputs.cache-hit != 'true'`",
        workflow_path.display()
    );

    let audit_step_idx = audit_step_idx.unwrap_or_else(|| {
        panic!(
            "{}: `security-and-scripts` must run `cargo audit --deny warnings`",
            workflow_path.display()
        )
    });

    assert!(
        install_step_idx > cache_step_idx,
        "{}: `cargo install cargo-audit` with `cache-hit != 'true'` guard must appear strictly after `actions/cache` step",
        workflow_path.display()
    );
    assert!(
        audit_step_idx > install_step_idx,
        "{}: `cargo audit --deny warnings` must appear strictly after `cargo install cargo-audit`",
        workflow_path.display()
    );
    assert!(
        steps[audit_step_idx].if_expr.is_none(),
        "{}: `cargo audit --deny warnings` step in `security-and-scripts` must not be guarded by `if:`",
        workflow_path.display()
    );
    assert!(
        steps[install_step_idx].continue_on_error.is_none(),
        "{}: `cargo install cargo-audit` step in `security-and-scripts` must not set `continue-on-error:`",
        workflow_path.display()
    );
    assert!(
        steps[audit_step_idx].continue_on_error.is_none(),
        "{}: `cargo audit --deny warnings` step in `security-and-scripts` must not set `continue-on-error:`",
        workflow_path.display()
    );
    assert!(
        steps[install_step_idx].shell.is_none(),
        "{}: `cargo install cargo-audit` step in `security-and-scripts` must not override `shell:`",
        workflow_path.display()
    );
    assert!(
        steps[audit_step_idx].shell.is_none(),
        "{}: `cargo audit --deny warnings` step in `security-and-scripts` must not override `shell:`",
        workflow_path.display()
    );
    assert!(
        steps[install_step_idx].run_lines.len() == 1,
        "{}: `cargo install cargo-audit` step in `security-and-scripts` must contain only a single command line, found {}",
        workflow_path.display(),
        steps[install_step_idx].run_lines.len()
    );
    assert!(
        steps[audit_step_idx].run_lines.len() == 1,
        "{}: `cargo audit --deny warnings` step in `security-and-scripts` must contain only a single command line, found {}",
        workflow_path.display(),
        steps[audit_step_idx].run_lines.len()
    );
}

#[test]
fn ci_parity_security_audit_uses_cargo_audit_without_audit_check_action() {
    let ci_path = repo_root().join(".github/workflows/ci.yml");
    let ci_content = fs::read_to_string(&ci_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", ci_path.display()));

    assert_security_audit_workflow_invariants(&ci_path, &ci_content);

    let crlf_content = ci_content.replace("\r\n", "\n").replace('\n', "\r\n");
    assert!(
        crlf_content.contains("\r\n"),
        "expected synthetic CRLF workflow content"
    );
    assert_security_audit_workflow_invariants(&ci_path, &crlf_content);
}

fn valid_synthetic_security_ci() -> String {
    [
        "name: CI",
        "permissions:",
        "  contents: read",
        "jobs:",
        "  check:",
        "    runs-on: ubuntu-latest",
        "    steps:",
        "      - uses: Swatinem/rust-cache@98c8021b550208e191a6a3145459bfc9fb29c4c0",
        "  security-and-scripts:",
        "    runs-on: ubuntu-latest",
        "    steps:",
        "      - name: Cache cargo-audit",
        "        id: cache-cargo-audit",
        "        uses: actions/cache@0057852bfaa89a56745cba8c7296529d2fc39830",
        "        with:",
        "          path: ~/.cargo/bin/cargo-audit",
        "          key: ${{ runner.os }}-${{ runner.arch }}-cargo-audit-0.23.0",
        "      - name: Install cargo-audit",
        "        if: steps.cache-cargo-audit.outputs.cache-hit != 'true'",
        "        run: cargo install cargo-audit --version 0.23.0 --locked",
        "      - name: Security audit",
        "        run: cargo audit --deny warnings",
        "",
    ]
    .join("\n")
}

#[test]
fn ci_parity_security_audit_rejects_commented_or_reordered_or_misplaced_commands() {
    let synthetic_path = Path::new("synthetic-ci.yml");
    let base = valid_synthetic_security_ci();
    assert_security_audit_workflow_invariants(synthetic_path, &base);

    // (a) `# cargo audit --deny warnings` commented out
    let commented_audit = base.replace(
        "        run: cargo audit --deny warnings",
        "        # cargo audit --deny warnings",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &commented_audit),
        "must run `cargo audit --deny warnings`",
    );

    // (b) `cargo audit --deny warnings` placed before `cargo install cargo-audit --version 0.23.0 --locked`
    let reordered = [
        "name: CI",
        "permissions:",
        "  contents: read",
        "jobs:",
        "  security-and-scripts:",
        "    runs-on: ubuntu-latest",
        "    steps:",
        "      - name: Cache cargo-audit",
        "        id: cache-cargo-audit",
        "        uses: actions/cache@0057852bfaa89a56745cba8c7296529d2fc39830",
        "        with:",
        "          path: ~/.cargo/bin/cargo-audit",
        "          key: ${{ runner.os }}-${{ runner.arch }}-cargo-audit-0.23.0",
        "      - name: Security audit",
        "        run: cargo audit --deny warnings",
        "      - name: Install cargo-audit",
        "        if: steps.cache-cargo-audit.outputs.cache-hit != 'true'",
        "        run: cargo install cargo-audit --version 0.23.0 --locked",
        "",
    ]
    .join("\n");
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &reordered),
        "must appear strictly after `cargo install cargo-audit`",
    );

    // (c) install/audit steps placed inside another job outside `security-and-scripts:`
    let misplaced = [
        "name: CI",
        "permissions:",
        "  contents: read",
        "jobs:",
        "  other-job:",
        "    runs-on: ubuntu-latest",
        "    steps:",
        "      - name: Cache cargo-audit",
        "        id: cache-cargo-audit",
        "        uses: actions/cache@0057852bfaa89a56745cba8c7296529d2fc39830",
        "        with:",
        "          path: ~/.cargo/bin/cargo-audit",
        "          key: ${{ runner.os }}-${{ runner.arch }}-cargo-audit-0.23.0",
        "      - name: Install cargo-audit",
        "        if: steps.cache-cargo-audit.outputs.cache-hit != 'true'",
        "        run: cargo install cargo-audit --version 0.23.0 --locked",
        "      - name: Security audit",
        "        run: cargo audit --deny warnings",
        "  security-and-scripts:",
        "    runs-on: ubuntu-latest",
        "    steps:",
        "      - name: Validate shell scripts",
        "        run: bash -n scripts/phased-step.sh",
        "",
    ]
    .join("\n");
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &misplaced),
        "must cache `cargo-audit` with pinned `actions/cache`",
    );
}

#[test]
fn ci_parity_security_audit_rejects_unpinned_version_or_job_permissions() {
    let synthetic_path = Path::new("synthetic-ci.yml");
    let base = valid_synthetic_security_ci();

    // (a) unpinned `cargo install cargo-audit --locked`
    let unpinned = base.replace(
        "cargo install cargo-audit --version 0.23.0 --locked",
        "cargo install cargo-audit --locked",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &unpinned),
        "must pin an exact `--version <MAJOR.MINOR.PATCH>`",
    );

    // (b) caret-ranged `cargo install cargo-audit --version ^0.23.0 --locked`
    let caret_version = base.replace(
        "cargo install cargo-audit --version 0.23.0 --locked",
        "cargo install cargo-audit --version ^0.23.0 --locked",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &caret_version),
        "must pin an exact `--version <MAJOR.MINOR.PATCH>`",
    );

    // (c) cache key version mismatching install version
    let mismatched_key = base.replace(
        "key: ${{ runner.os }}-${{ runner.arch }}-cargo-audit-0.23.0",
        "key: ${{ runner.os }}-${{ runner.arch }}-cargo-audit-0.22.0",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &mismatched_key),
        "must include exact pinned `cargo-audit` version",
    );

    // (d) job-level `permissions: write-all` inside `security-and-scripts:`
    let inline_perms = base.replace(
        "  security-and-scripts:\n    runs-on: ubuntu-latest",
        "  security-and-scripts:\n    runs-on: ubuntu-latest\n    permissions: write-all",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &inline_perms),
        "must not define job-level `permissions:`",
    );

    // (e) multi-line job-level `permissions:` with `checks:  write` inside `security-and-scripts:`
    let multiline_perms = base.replace(
        "  security-and-scripts:\n    runs-on: ubuntu-latest",
        "  security-and-scripts:\n    runs-on: ubuntu-latest\n    permissions:\n      checks:  write",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &multiline_perms),
        "must not define job-level `permissions:`",
    );

    // (f) non-comment `rustsec/audit-check` reference
    let audit_check_ref = format!(
        "{base}      - uses: rustsec/audit-check@11bd71901bbe5b1630ceea73d27597364c9af683\n"
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &audit_check_ref),
        "rustsec/audit-check",
    );
}

#[test]
fn ci_parity_security_audit_rejects_sibling_job_permissions() {
    let synthetic_path = Path::new("synthetic-ci.yml");
    let base = valid_synthetic_security_ci();

    // (a) inline `permissions: write-all` under `jobs.check`
    let check_inline_perms = base.replace(
        "  check:\n    runs-on: ubuntu-latest",
        "  check:\n    runs-on: ubuntu-latest\n    permissions: write-all",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &check_inline_perms),
        "must not define job-level `permissions:`",
    );

    // (b) multi-line `permissions:` under `jobs.check`
    let check_multiline_perms = base.replace(
        "  check:\n    runs-on: ubuntu-latest",
        "  check:\n    runs-on: ubuntu-latest\n    permissions:\n      checks: write",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &check_multiline_perms),
        "must not define job-level `permissions:`",
    );

    // (c) multi-line `permissions:` under an added sibling job `jobs.linux-git-build`
    let sibling_multiline_perms = format!(
        "{base}  linux-git-build:\n    runs-on: ubuntu-latest\n    permissions:\n      checks: write\n    steps:\n      - run: cargo build --release --locked\n"
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &sibling_multiline_perms),
        "must not define job-level `permissions:`",
    );

    // (d) commented `# permissions: write-all` under `jobs.check` is allowed
    let check_commented_perms = base.replace(
        "  check:\n    runs-on: ubuntu-latest",
        "  check:\n    runs-on: ubuntu-latest\n    # permissions: write-all",
    );
    assert_security_audit_workflow_invariants(synthetic_path, &check_commented_perms);
}

#[test]
fn ci_parity_security_audit_rejects_broken_cache_id_guard_or_split_cache_steps() {
    let synthetic_path = Path::new("synthetic-ci.yml");
    let base = valid_synthetic_security_ci();

    // (a) `actions/cache` step missing `id: cache-cargo-audit`
    let missing_cache_id = base.replace("        id: cache-cargo-audit\n", "");
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &missing_cache_id),
        "must define a non-empty `id:`",
    );

    // (b) install `if:` referencing mismatched `steps.wrong-id.outputs.cache-hit != 'true'`
    let mismatched_guard_id = base.replace(
        "        if: steps.cache-cargo-audit.outputs.cache-hit != 'true'",
        "        if: steps.wrong-id.outputs.cache-hit != 'true'",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &mismatched_guard_id),
        "must match `steps.cache-cargo-audit.outputs.cache-hit != 'true'`",
    );

    // (c) install `if:` with compound `false && steps.cache-cargo-audit.outputs.cache-hit != 'true'`
    let compound_guard = base.replace(
        "        if: steps.cache-cargo-audit.outputs.cache-hit != 'true'",
        "        if: false && steps.cache-cargo-audit.outputs.cache-hit != 'true'",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &compound_guard),
        "must match `steps.cache-cargo-audit.outputs.cache-hit != 'true'`",
    );

    // (d) two separate `actions/cache` steps splitting `path: ~/.cargo/bin/cargo-audit`
    //     (with unversioned `key:`) and `key: ...-0.23.0` (with unrelated `path:`)
    let split_cache_steps = [
        "name: CI",
        "permissions:",
        "  contents: read",
        "jobs:",
        "  security-and-scripts:",
        "    runs-on: ubuntu-latest",
        "    steps:",
        "      - name: Cache cargo-audit path only",
        "        id: cache-cargo-audit",
        "        uses: actions/cache@0057852bfaa89a56745cba8c7296529d2fc39830",
        "        with:",
        "          path: ~/.cargo/bin/cargo-audit",
        "          key: ${{ runner.os }}-${{ runner.arch }}-cargo-audit-unversioned",
        "      - name: Cache versioned key elsewhere",
        "        id: cache-other",
        "        uses: actions/cache@0057852bfaa89a56745cba8c7296529d2fc39830",
        "        with:",
        "          path: ~/.cache/unrelated",
        "          key: ${{ runner.os }}-${{ runner.arch }}-cargo-audit-0.23.0",
        "      - name: Install cargo-audit",
        "        if: steps.cache-cargo-audit.outputs.cache-hit != 'true'",
        "        run: cargo install cargo-audit --version 0.23.0 --locked",
        "      - name: Security audit",
        "        run: cargo audit --deny warnings",
        "",
    ]
    .join("\n");
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &split_cache_steps),
        "must include exact pinned `cargo-audit` version",
    );
}

#[test]
fn ci_parity_security_audit_rejects_non_run_or_guarded_audit_step() {
    let synthetic_path = Path::new("synthetic-ci.yml");
    let base = valid_synthetic_security_ci();

    // (a) `cargo audit --deny warnings` placed only in `- name:` with `run: true`
    let audit_in_name_only = base.replace(
        "      - name: Security audit\n        run: cargo audit --deny warnings",
        "      - name: Run cargo audit --deny warnings\n        run: true",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &audit_in_name_only),
        "must run `cargo audit --deny warnings`",
    );

    // (b) `run: echo cargo audit --deny warnings`
    let echoed_audit = base.replace(
        "        run: cargo audit --deny warnings",
        "        run: echo cargo audit --deny warnings",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &echoed_audit),
        "must run `cargo audit --deny warnings`",
    );

    // (c) `cargo audit --deny warnings` inside the same guarded `run: |` install step
    let combined_guarded_install_and_audit = [
        "name: CI",
        "permissions:",
        "  contents: read",
        "jobs:",
        "  security-and-scripts:",
        "    runs-on: ubuntu-latest",
        "    steps:",
        "      - name: Cache cargo-audit",
        "        id: cache-cargo-audit",
        "        uses: actions/cache@0057852bfaa89a56745cba8c7296529d2fc39830",
        "        with:",
        "          path: ~/.cargo/bin/cargo-audit",
        "          key: ${{ runner.os }}-${{ runner.arch }}-cargo-audit-0.23.0",
        "      - name: Install and audit",
        "        if: steps.cache-cargo-audit.outputs.cache-hit != 'true'",
        "        run: |",
        "          cargo install cargo-audit --version 0.23.0 --locked",
        "          cargo audit --deny warnings",
        "",
    ]
    .join("\n");
    assert_panics_with(
        || {
            assert_security_audit_workflow_invariants(
                synthetic_path,
                &combined_guarded_install_and_audit,
            );
        },
        "must appear strictly after `cargo install cargo-audit`",
    );

    // (d) separate `Security audit` step guarded by `if: steps.cache-cargo-audit.outputs.cache-hit != 'true'`
    let guarded_audit_step = base.replace(
        "      - name: Security audit\n        run: cargo audit --deny warnings",
        "      - name: Security audit\n        if: steps.cache-cargo-audit.outputs.cache-hit != 'true'\n        run: cargo audit --deny warnings",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &guarded_audit_step),
        "must not be guarded by `if:`",
    );

    // Valid multi-line `run: |` unguarded audit step passes
    let multiline_unguarded_audit = base.replace(
        "      - name: Security audit\n        run: cargo audit --deny warnings",
        "      - name: Security audit\n        run: |\n          # Run security audit\n          cargo audit --deny warnings",
    );
    assert_security_audit_workflow_invariants(synthetic_path, &multiline_unguarded_audit);
}

#[test]
fn ci_parity_assert_panics_with_uses_generic_failure_message() {
    let err = std::panic::catch_unwind(|| assert_panics_with(|| {}, "sentinel-expected"))
        .expect_err("expected assert_panics_with to panic when closure does not panic");
    let msg = if let Some(s) = err.downcast_ref::<&str>() {
        (*s).to_owned()
    } else if let Some(s) = err.downcast_ref::<String>() {
        s.clone()
    } else {
        panic!("unexpected non-string panic payload");
    };
    assert!(
        msg.contains("sentinel-expected"),
        "expected failure message to include `sentinel-expected`, got: `{msg}`"
    );
    assert!(
        !msg.contains("assert_release_workflow_invariants"),
        "failure message must not hardcode `assert_release_workflow_invariants`, got: `{msg}`"
    );
}

#[test]
fn ci_parity_security_audit_accepts_yaml_quoted_if_guards_and_rejects_nested_string_literals() {
    let synthetic_path = Path::new("synthetic-ci.yml");
    let base = valid_synthetic_security_ci();

    let valid_quoted_guards = [
        r#""${{ steps.cache-cargo-audit.outputs.cache-hit != 'true' }}""#,
        r#"'${{ steps.cache-cargo-audit.outputs.cache-hit != "true" }}'"#,
        r#""steps.cache-cargo-audit.outputs.cache-hit != 'true'""#,
        r#"'steps.cache-cargo-audit.outputs.cache-hit != "true"'"#,
        r#""steps.cache-cargo-audit.outputs.cache-hit != \"true\"""#,
        r#"'steps.cache-cargo-audit.outputs.cache-hit != ''true'''"#,
    ];

    for guard in valid_quoted_guards {
        let variant = base.replace(
            "        if: steps.cache-cargo-audit.outputs.cache-hit != 'true'",
            &format!("        if: {guard}"),
        );
        assert_security_audit_workflow_invariants(synthetic_path, &variant);
    }

    let nested_string_literal_guards = [
        r#""'steps.cache-cargo-audit.outputs.cache-hit != \"true\"'""#,
        r#""${{ 'steps.cache-cargo-audit.outputs.cache-hit != \"true\"' }}""#,
    ];

    for guard in nested_string_literal_guards {
        let variant = base.replace(
            "        if: steps.cache-cargo-audit.outputs.cache-hit != 'true'",
            &format!("        if: {guard}"),
        );
        assert_panics_with(
            || assert_security_audit_workflow_invariants(synthetic_path, &variant),
            "must match `steps.cache-cargo-audit.outputs.cache-hit != 'true'`",
        );
    }
}

#[test]
fn ci_parity_security_audit_parses_column_four_step_sequences() {
    let synthetic_path = Path::new("synthetic-ci.yml");

    let valid_col4 = [
        "name: CI",
        "permissions:",
        "  contents: read",
        "jobs:",
        "  security-and-scripts:",
        "    runs-on:",
        "    - ubuntu-latest",
        "    steps:",
        "    - name: Cache cargo-audit",
        "      id: cache-cargo-audit",
        "      uses: actions/cache@0057852bfaa89a56745cba8c7296529d2fc39830",
        "      with:",
        "        path: ~/.cargo/bin/cargo-audit",
        "        key: ${{ runner.os }}-${{ runner.arch }}-cargo-audit-0.23.0",
        "    -",
        "      name: Install cargo-audit",
        "      if: steps.cache-cargo-audit.outputs.cache-hit != 'true'",
        "      run: |",
        "        cargo install cargo-audit --version 0.23.0 --locked",
        "    - name: Security audit",
        "      run: cargo audit --deny warnings",
        "",
    ]
    .join("\n");

    assert_security_audit_workflow_invariants(synthetic_path, &valid_col4);

    // (a) column-4 step uses Swatinem/rust-cache
    let with_rust_cache = valid_col4.replace(
        "    - name: Cache cargo-audit",
        "    - uses: Swatinem/rust-cache@98c8021b550208e191a6a3145459bfc9fb29c4c0\n    - name: Cache cargo-audit",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &with_rust_cache),
        "Swatinem/rust-cache",
    );

    // (b) column-4 steps omit `cargo audit --deny warnings`
    let missing_audit = valid_col4.replace(
        "    - name: Security audit\n      run: cargo audit --deny warnings\n",
        "",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &missing_audit),
        "must run `cargo audit --deny warnings`",
    );

    // (c) column-4 steps reorder audit before install
    let reordered_col4 = [
        "name: CI",
        "permissions:",
        "  contents: read",
        "jobs:",
        "  security-and-scripts:",
        "    runs-on: ubuntu-latest",
        "    steps:",
        "    - name: Cache cargo-audit",
        "      id: cache-cargo-audit",
        "      uses: actions/cache@0057852bfaa89a56745cba8c7296529d2fc39830",
        "      with:",
        "        path: ~/.cargo/bin/cargo-audit",
        "        key: ${{ runner.os }}-${{ runner.arch }}-cargo-audit-0.23.0",
        "    - name: Security audit",
        "      run: cargo audit --deny warnings",
        "    - name: Install cargo-audit",
        "      if: steps.cache-cargo-audit.outputs.cache-hit != 'true'",
        "      run: cargo install cargo-audit --version 0.23.0 --locked",
        "",
    ]
    .join("\n");
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &reordered_col4),
        "must appear strictly after `cargo install cargo-audit`",
    );

    // (d) column-4 steps followed by column-4 `    permissions: write-all`
    let trailing_permissions = format!("{valid_col4}    permissions: write-all\n");
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &trailing_permissions),
        "must not define job-level `permissions:`",
    );
}

#[test]
fn ci_parity_security_audit_rejects_shell_failure_suppression_or_extra_audit_flags() {
    let synthetic_path = Path::new("synthetic-ci.yml");
    let base = valid_synthetic_security_ci();

    // (a) `run: cargo audit --deny warnings || true`
    let or_true = base.replace(
        "        run: cargo audit --deny warnings",
        "        run: cargo audit --deny warnings || true",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &or_true),
        "must not use shell operators",
    );

    // (b) unspaced `run: cargo audit --deny warnings||true`
    let unspaced_or_true = base.replace(
        "        run: cargo audit --deny warnings",
        "        run: cargo audit --deny warnings||true",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &unspaced_or_true),
        "must not use shell operators",
    );

    // (c) `run: cargo audit --deny warnings; true`
    let semicolon_true = base.replace(
        "        run: cargo audit --deny warnings",
        "        run: cargo audit --deny warnings; true",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &semicolon_true),
        "must not use shell operators",
    );

    // (d) `run: cargo audit --deny warnings | cat`
    let piped_cat = base.replace(
        "        run: cargo audit --deny warnings",
        "        run: cargo audit --deny warnings | cat",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &piped_cat),
        "must not use shell operators",
    );

    // (e) `run: cargo audit --deny warnings &`
    let backgrounded = base.replace(
        "        run: cargo audit --deny warnings",
        "        run: cargo audit --deny warnings &",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &backgrounded),
        "must not use shell operators",
    );

    // (f) `run: cargo audit --deny warnings --ignore RUSTSEC-0000-0000`
    let extra_ignore_flag = base.replace(
        "        run: cargo audit --deny warnings",
        "        run: cargo audit --deny warnings --ignore RUSTSEC-0000-0000",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &extra_ignore_flag),
        "must run exact command `cargo audit --deny warnings`",
    );

    // (g) `run: cargo install cargo-audit --version 0.23.0 --locked || true`
    let install_or_true = base.replace(
        "        run: cargo install cargo-audit --version 0.23.0 --locked",
        "        run: cargo install cargo-audit --version 0.23.0 --locked || true",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &install_or_true),
        "must not use shell operators",
    );

    // (h) multi-line `run: |` containing `set +e` / `cargo audit --deny warnings` / `exit 0`
    let multiline_masked = base.replace(
        "        run: cargo audit --deny warnings",
        "        run: |\n          set +e\n          cargo audit --deny warnings\n          exit 0",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &multiline_masked),
        "must contain only a single command line",
    );
}

#[test]
fn ci_parity_security_audit_rejects_continue_on_error_or_custom_shell() {
    let synthetic_path = Path::new("synthetic-ci.yml");
    let base = valid_synthetic_security_ci();

    // (a) `continue-on-error: true` on the `Security audit` step
    let audit_continue_true = base.replace(
        "      - name: Security audit\n        run: cargo audit --deny warnings",
        "      - name: Security audit\n        continue-on-error: true\n        run: cargo audit --deny warnings",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &audit_continue_true),
        "continue-on-error",
    );

    // (b) `continue-on-error: ${{ true }}` on the `Security audit` step
    let audit_continue_expr = base.replace(
        "      - name: Security audit\n        run: cargo audit --deny warnings",
        "      - name: Security audit\n        continue-on-error: ${{ true }}\n        run: cargo audit --deny warnings",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &audit_continue_expr),
        "continue-on-error",
    );

    // (c) `continue-on-error: true` on the `Install cargo-audit` step
    let install_continue_true = base.replace(
        "      - name: Install cargo-audit\n        if: steps.cache-cargo-audit.outputs.cache-hit != 'true'",
        "      - name: Install cargo-audit\n        if: steps.cache-cargo-audit.outputs.cache-hit != 'true'\n        continue-on-error: true",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &install_continue_true),
        "continue-on-error",
    );

    // (d) job-level `    continue-on-error: true` under `security-and-scripts:`
    let job_continue_true = base.replace(
        "  security-and-scripts:\n    runs-on: ubuntu-latest",
        "  security-and-scripts:\n    runs-on: ubuntu-latest\n    continue-on-error: true",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &job_continue_true),
        "continue-on-error",
    );

    // (e) `shell: sh {0}` on the `Security audit` step
    let audit_custom_shell = base.replace(
        "      - name: Security audit\n        run: cargo audit --deny warnings",
        "      - name: Security audit\n        shell: sh {0}\n        run: cargo audit --deny warnings",
    );
    assert_panics_with(
        || assert_security_audit_workflow_invariants(synthetic_path, &audit_custom_shell),
        "shell:",
    );
}

fn collect_uses_refs(content: &str) -> Vec<String> {
    content
        .lines()
        .filter_map(|raw_line| {
            let trimmed = raw_line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                return None;
            }
            let rest = trimmed
                .strip_prefix("uses:")
                .or_else(|| trimmed.strip_prefix("- uses:"))?;
            let value = rest
                .split('#')
                .next()
                .unwrap_or("")
                .trim()
                .trim_matches(|c| c == '"' || c == '\'');
            if value.is_empty() {
                None
            } else {
                Some(value.to_owned())
            }
        })
        .collect()
}

#[test]
fn ci_parity_workflows_pin_verified_cache_and_download_artifact_shas() {
    let root = repo_root();
    let ci_path = root.join(".github/workflows/ci.yml");
    let release_path = root.join(".github/workflows/release.yml");

    let ci_content = fs::read_to_string(&ci_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", ci_path.display()));
    let release_content = fs::read_to_string(&release_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", release_path.display()));

    let expected_cache_ref = "actions/cache@0057852bfaa89a56745cba8c7296529d2fc39830";
    let expected_download_ref =
        "actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093";

    for (label, content) in [
        ("LF", ci_content.replace("\r\n", "\n")),
        (
            "CRLF",
            ci_content.replace("\r\n", "\n").replace('\n', "\r\n"),
        ),
    ] {
        let cache_refs: Vec<String> = collect_uses_refs(&content)
            .into_iter()
            .filter(|r| r.starts_with("actions/cache@"))
            .collect();
        assert!(
            !cache_refs.is_empty(),
            "{} ({label}): expected at least one `actions/cache@` reference",
            ci_path.display()
        );
        for reference in &cache_refs {
            assert_eq!(
                reference,
                expected_cache_ref,
                "{} ({label}): unexpected `actions/cache` ref `{reference}`",
                ci_path.display()
            );
        }
    }

    for (label, content) in [
        ("LF", release_content.replace("\r\n", "\n")),
        (
            "CRLF",
            release_content.replace("\r\n", "\n").replace('\n', "\r\n"),
        ),
    ] {
        let download_refs: Vec<String> = collect_uses_refs(&content)
            .into_iter()
            .filter(|r| r.starts_with("actions/download-artifact@"))
            .collect();
        assert!(
            !download_refs.is_empty(),
            "{} ({label}): expected at least one `actions/download-artifact@` reference",
            release_path.display()
        );
        for reference in &download_refs {
            assert_eq!(
                reference,
                expected_download_ref,
                "{} ({label}): unexpected `actions/download-artifact` ref `{reference}`",
                release_path.display()
            );
        }
    }
}

fn assert_ci_schedule_cron_avoids_top_of_hour(workflow_path: &Path, content: &str) {
    let mut in_on = false;
    let mut schedule_indent: Option<usize> = None;
    let mut cron_count = 0usize;

    for (idx, raw_line) in content.lines().enumerate() {
        let without_comment = raw_line.split('#').next().unwrap_or("");
        let trimmed = without_comment.trim();
        if trimmed.is_empty() {
            continue;
        }

        let indent = raw_line
            .bytes()
            .take_while(|b| *b == b' ' || *b == b'\t')
            .count();

        if indent == 0 {
            in_on = trimmed == "on:";
            schedule_indent = None;
            continue;
        }

        if !in_on {
            continue;
        }

        if let Some(sched_indent) = schedule_indent {
            if indent <= sched_indent {
                schedule_indent = None;
            } else {
                let Some(rest) = trimmed.strip_prefix("- cron:") else {
                    continue;
                };
                cron_count += 1;
                let raw_expr = rest.trim();
                let expr = if raw_expr.len() >= 2
                    && ((raw_expr.starts_with('"') && raw_expr.ends_with('"'))
                        || (raw_expr.starts_with('\'') && raw_expr.ends_with('\'')))
                {
                    &raw_expr[1..raw_expr.len() - 1]
                } else {
                    raw_expr
                };
                let fields: Vec<&str> = expr.split_whitespace().collect();
                assert_eq!(
                    fields.len(),
                    5,
                    "{}:{}: schedule cron `{expr}` must have exactly 5 whitespace-separated fields",
                    workflow_path.display(),
                    idx + 1
                );
                let minute = fields[0].parse::<u8>().ok();
                assert!(
                    minute.is_some_and(|m| (1..=59).contains(&m)),
                    "{}:{}: schedule cron `{expr}` minute field `{}` must be an integer in 1..=59 (avoids top-of-hour / every-minute triggers)",
                    workflow_path.display(),
                    idx + 1,
                    fields[0]
                );
                continue;
            }
        }

        if trimmed == "schedule:" {
            schedule_indent = Some(indent);
        }
    }

    assert!(
        cron_count > 0,
        "{}: expected at least one `on.schedule` `- cron:` entry",
        workflow_path.display()
    );
}

#[test]
fn ci_parity_schedule_cron_check_rejects_top_of_hour_or_missing_schedule() {
    let synthetic_path = Path::new("synthetic-ci.yml");

    let top_of_hour = [
        "name: CI",
        "on:",
        "  schedule:",
        "    - cron: \"0 6 * * 1\"",
        "",
    ]
    .join("\n");
    assert_panics_with(
        || assert_ci_schedule_cron_avoids_top_of_hour(synthetic_path, &top_of_hour),
        "must be an integer in 1..=59",
    );

    let every_minute = [
        "name: CI",
        "on:",
        "  schedule:",
        "    - cron: \"* 6 * * 1\"",
        "",
    ]
    .join("\n");
    assert_panics_with(
        || assert_ci_schedule_cron_avoids_top_of_hour(synthetic_path, &every_minute),
        "must be an integer in 1..=59",
    );

    let missing_schedule = [
        "name: CI",
        "on:",
        "  push:",
        "    branches:",
        "      - main",
        "",
    ]
    .join("\n");
    assert_panics_with(
        || assert_ci_schedule_cron_avoids_top_of_hour(synthetic_path, &missing_schedule),
        "expected at least one `on.schedule` `- cron:` entry",
    );

    let valid_crlf = [
        "name: CI",
        "on:",
        "  # Weekly staggered schedule",
        "  schedule:",
        "    - cron: \"37 11 * * 1\" # off-peak Monday",
        "",
    ]
    .join("\r\n");
    assert_ci_schedule_cron_avoids_top_of_hour(synthetic_path, &valid_crlf);
}

fn assert_ci_default_branch_is_main(workflow_path: &Path, content: &str) {
    let mut in_on = false;
    let mut push_indent: Option<usize> = None;
    let mut branches_indent: Option<usize> = None;
    let mut branches: Vec<String> = Vec::new();

    for raw_line in content.lines() {
        let without_comment = raw_line.split('#').next().unwrap_or("");
        let trimmed = without_comment.trim();
        if trimmed.is_empty() {
            continue;
        }

        let indent = raw_line
            .bytes()
            .take_while(|b| *b == b' ' || *b == b'\t')
            .count();

        if indent == 0 {
            in_on = trimmed == "on:";
            push_indent = None;
            branches_indent = None;
            continue;
        }

        if !in_on {
            continue;
        }

        if let Some(p_indent) = push_indent {
            if indent <= p_indent {
                push_indent = None;
                branches_indent = None;
            }
        }

        if let Some(b_indent) = branches_indent {
            if indent <= b_indent {
                branches_indent = None;
            } else if let Some(item) = trimmed.strip_prefix('-') {
                let branch = item.trim().trim_matches(|c| c == '"' || c == '\'');
                if !branch.is_empty() {
                    branches.push(branch.to_owned());
                }
                continue;
            }
        }

        if push_indent.is_none() {
            if trimmed == "push:" {
                push_indent = Some(indent);
            }
            continue;
        }

        if let Some(inline) = trimmed.strip_prefix("branches:") {
            let inline = inline.trim();
            if inline.starts_with('[') && inline.ends_with(']') {
                let inner = &inline[1..inline.len() - 1];
                for part in inner.split(',') {
                    let branch = part.trim().trim_matches(|c| c == '"' || c == '\'');
                    if !branch.is_empty() {
                        branches.push(branch.to_owned());
                    }
                }
            } else if inline.is_empty() {
                branches_indent = Some(indent);
            }
        }
    }

    assert!(
        !branches.iter().any(|b| b == "master"),
        "{}: `on.push.branches` must not include `master`; found {:?}",
        workflow_path.display(),
        branches
    );
    assert!(
        branches.iter().any(|b| b == "main"),
        "{}: `on.push.branches` must include `main`; found {:?}",
        workflow_path.display(),
        branches
    );
}

#[derive(Default)]
struct PublishStep {
    name: Option<String>,
    uses: Option<String>,
    shell: Option<String>,
    run_body: String,
    with_entries: Vec<(String, String)>,
}

fn parse_publish_steps(content: &str) -> Vec<PublishStep> {
    let mut in_jobs = false;
    let mut in_publish = false;
    let mut steps_indent: Option<usize> = None;
    let mut step_item_indent: Option<usize> = None;
    let mut in_with_indent: Option<usize> = None;
    let mut run_block_indent: Option<usize> = None;
    let mut run_body_base_indent: Option<usize> = None;
    let mut steps: Vec<PublishStep> = Vec::new();

    for raw_line in content.lines() {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        let indent = line
            .bytes()
            .take_while(|b| *b == b' ' || *b == b'\t')
            .count();

        if let Some(run_indent) = run_block_indent {
            if line.trim().is_empty() {
                if let Some(step) = steps.last_mut() {
                    step.run_body.push('\n');
                }
                continue;
            }
            if indent > run_indent {
                let base = *run_body_base_indent.get_or_insert(indent);
                let slice_start = base.min(indent);
                if let Some(step) = steps.last_mut() {
                    step.run_body.push_str(&line[slice_start..]);
                    step.run_body.push('\n');
                }
                continue;
            }
            run_block_indent = None;
            run_body_base_indent = None;
        }

        let without_comment = line.split('#').next().unwrap_or("");
        let trimmed = without_comment.trim();
        if trimmed.is_empty() {
            continue;
        }

        if indent == 0 {
            in_jobs = trimmed == "jobs:";
            in_publish = false;
            steps_indent = None;
            step_item_indent = None;
            in_with_indent = None;
            continue;
        }

        if !in_jobs {
            continue;
        }

        let is_job_header = line.starts_with("  ")
            && line
                .as_bytes()
                .get(2)
                .is_some_and(|b| !b.is_ascii_whitespace());
        if is_job_header {
            in_publish = trimmed == "publish:";
            steps_indent = None;
            step_item_indent = None;
            in_with_indent = None;
            continue;
        }

        if !in_publish {
            continue;
        }

        if let Some(s_indent) = steps_indent {
            if indent <= s_indent {
                steps_indent = None;
                step_item_indent = None;
                in_with_indent = None;
                continue;
            }
        } else {
            if trimmed == "steps:" {
                steps_indent = Some(indent);
            }
            continue;
        }

        if let Some(w_indent) = in_with_indent {
            if indent <= w_indent {
                in_with_indent = None;
            }
        }

        let is_new_step =
            trimmed.starts_with("- ") && step_item_indent.is_none_or(|expected| indent == expected);
        if is_new_step {
            step_item_indent = Some(indent);
            in_with_indent = None;
            steps.push(PublishStep::default());
            let rest = trimmed[2..].trim();
            if let Some(val) = rest.strip_prefix("name:") {
                if let Some(step) = steps.last_mut() {
                    step.name = Some(
                        val.trim()
                            .trim_matches(|c| c == '"' || c == '\'')
                            .to_owned(),
                    );
                }
            } else if let Some(val) = rest.strip_prefix("uses:") {
                if let Some(step) = steps.last_mut() {
                    step.uses = Some(
                        val.trim()
                            .trim_matches(|c| c == '"' || c == '\'')
                            .to_owned(),
                    );
                }
            }
            continue;
        }

        let Some(step) = steps.last_mut() else {
            continue;
        };

        if in_with_indent.is_some() {
            if let Some((k, v)) = trimmed.split_once(':') {
                let key = k.trim().to_owned();
                let val = v.trim().trim_matches(|c| c == '"' || c == '\'').to_owned();
                step.with_entries.push((key, val));
            }
            continue;
        }

        if let Some(val) = trimmed.strip_prefix("name:") {
            step.name = Some(
                val.trim()
                    .trim_matches(|c| c == '"' || c == '\'')
                    .to_owned(),
            );
        } else if let Some(val) = trimmed.strip_prefix("uses:") {
            step.uses = Some(
                val.trim()
                    .trim_matches(|c| c == '"' || c == '\'')
                    .to_owned(),
            );
        } else if let Some(val) = trimmed.strip_prefix("shell:") {
            step.shell = Some(
                val.trim()
                    .trim_matches(|c| c == '"' || c == '\'')
                    .to_owned(),
            );
        } else if trimmed == "with:" {
            in_with_indent = Some(indent);
        } else if let Some(val) = trimmed.strip_prefix("run:") {
            let val = val.trim();
            if val.starts_with('|') || val.starts_with('>') {
                run_block_indent = Some(indent);
                run_body_base_indent = None;
            } else {
                step.run_body.push_str(val);
                step.run_body.push('\n');
            }
        }
    }

    steps
}

fn is_pinned_action_ref(uses: &str, expected_action: &str) -> bool {
    let Some((action, sha)) = uses.rsplit_once('@') else {
        return false;
    };
    action == expected_action
        && sha.len() == 40
        && sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn assert_release_notes_workflow_invariants(workflow_path: &Path, content: &str) {
    let steps = parse_publish_steps(content);
    assert!(
        !steps.is_empty(),
        "{}: `publish` job must define steps",
        workflow_path.display()
    );

    let checkout_idx = steps
        .iter()
        .position(|s| {
            s.uses
                .as_deref()
                .is_some_and(|u| is_pinned_action_ref(u, "actions/checkout"))
        })
        .unwrap_or_else(|| {
            panic!(
                "{}: `publish` job must include a 40-char SHA-pinned `actions/checkout` step",
                workflow_path.display()
            )
        });

    let extract_idx = steps
        .iter()
        .position(|s| {
            s.shell.as_deref() == Some("bash")
                && s.run_body.contains("awk")
                && s.run_body.contains("CHANGELOG.md")
                && s.run_body.contains("${RUNNER_TEMP}/release-notes.md")
        })
        .unwrap_or_else(|| {
            panic!(
                "{}: `publish` job must include a `bash` step invoking `awk` on `CHANGELOG.md` and writing `${{RUNNER_TEMP}}/release-notes.md`",
                workflow_path.display()
            )
        });

    let publish_idx = steps
        .iter()
        .position(|s| {
            s.uses
                .as_deref()
                .is_some_and(|u| is_pinned_action_ref(u, "softprops/action-gh-release"))
        })
        .unwrap_or_else(|| {
            panic!(
                "{}: `publish` job must include a 40-char SHA-pinned `softprops/action-gh-release` step",
                workflow_path.display()
            )
        });

    assert!(
        checkout_idx < extract_idx,
        "{}: `actions/checkout` must run before the CHANGELOG.md extraction step",
        workflow_path.display()
    );
    assert!(
        extract_idx < publish_idx,
        "{}: CHANGELOG.md extraction step must run before `softprops/action-gh-release`",
        workflow_path.display()
    );

    let publish_step = &steps[publish_idx];
    let body_path = publish_step
        .with_entries
        .iter()
        .find(|(k, _)| k == "body_path")
        .map(|(_, v)| v.as_str())
        .unwrap_or_else(|| {
            panic!(
                "{}: `softprops/action-gh-release` must set `body_path: ${{{{ runner.temp }}}}/release-notes.md`",
                workflow_path.display()
            )
        });
    assert_eq!(
        body_path,
        "${{ runner.temp }}/release-notes.md",
        "{}: unexpected `body_path` value `{body_path}`",
        workflow_path.display()
    );

    let files = publish_step
        .with_entries
        .iter()
        .find(|(k, _)| k == "files")
        .map(|(_, v)| v.as_str());
    assert_eq!(
        files,
        Some("dist/*"),
        "{}: `softprops/action-gh-release` must set `files: dist/*`",
        workflow_path.display()
    );

    assert!(
        !publish_step
            .with_entries
            .iter()
            .any(|(k, _)| k == "generate_release_notes"),
        "{}: `softprops/action-gh-release` must not set `generate_release_notes`",
        workflow_path.display()
    );
}

#[test]
fn ci_parity_ci_default_branch_check_enforces_main_only() {
    let synthetic_path = Path::new("synthetic-ci.yml");

    let valid_lf = [
        "name: CI",
        "on:",
        "  push:",
        "    branches:",
        "      - main # default branch",
        "  pull_request:",
        "",
    ]
    .join("\n");
    assert_ci_default_branch_is_main(synthetic_path, &valid_lf);

    let valid_crlf = valid_lf.replace('\n', "\r\n");
    assert_ci_default_branch_is_main(synthetic_path, &valid_crlf);

    let with_master = [
        "name: CI",
        "on:",
        "  push:",
        "    branches:",
        "      - master",
        "      - main",
        "",
    ]
    .join("\n");
    assert_panics_with(
        || assert_ci_default_branch_is_main(synthetic_path, &with_master),
        "must not include `master`",
    );

    let missing_main = [
        "name: CI",
        "on:",
        "  push:",
        "    branches:",
        "      - develop",
        "",
    ]
    .join("\n");
    assert_panics_with(
        || assert_ci_default_branch_is_main(synthetic_path, &missing_main),
        "must include `main`",
    );
}

#[test]
fn ci_parity_release_notes_workflow_check_enforces_checkout_extract_and_body_path() {
    let root = repo_root();
    let release_path = root.join(".github/workflows/release.yml");
    let real_content = fs::read_to_string(&release_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", release_path.display()));
    let real_lf = real_content.replace("\r\n", "\n");
    let real_crlf = real_lf.replace('\n', "\r\n");

    assert_release_notes_workflow_invariants(&release_path, &real_lf);
    assert_release_notes_workflow_invariants(&release_path, &real_crlf);

    let synthetic_path = Path::new("synthetic-release.yml");
    let valid_publish = [
        "name: Release",
        "jobs:",
        "  publish:",
        "    runs-on: ubuntu-latest",
        "    steps:",
        "      - name: Checkout",
        "        uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
        "      - name: Extract release notes from CHANGELOG.md",
        "        shell: bash",
        "        run: |",
        "          NOTES_FILE=\"${RUNNER_TEMP}/release-notes.md\"",
        "          awk '1' CHANGELOG.md > \"$NOTES_FILE\"",
        "      - name: Publish GitHub Release",
        "        uses: softprops/action-gh-release@da05d552573ad5aba039eaac05058a918a7bf631 # v2.2.2",
        "        with:",
        "          body_path: ${{ runner.temp }}/release-notes.md",
        "          files: dist/*",
        "",
    ]
    .join("\n");
    assert_release_notes_workflow_invariants(synthetic_path, &valid_publish);

    // (a) missing actions/checkout in publish
    let missing_checkout = valid_publish.replace(
        "      - name: Checkout\n        uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2\n",
        "",
    );
    assert_panics_with(
        || assert_release_notes_workflow_invariants(synthetic_path, &missing_checkout),
        "actions/checkout",
    );

    // (b) missing body_path
    let missing_body_path = valid_publish.replace(
        "          body_path: ${{ runner.temp }}/release-notes.md\n",
        "",
    );
    assert_panics_with(
        || assert_release_notes_workflow_invariants(synthetic_path, &missing_body_path),
        "body_path",
    );

    // (c) generate_release_notes: true set
    let with_generate_notes = valid_publish.replace(
        "          files: dist/*",
        "          files: dist/*\n          generate_release_notes: true",
    );
    assert_panics_with(
        || assert_release_notes_workflow_invariants(synthetic_path, &with_generate_notes),
        "generate_release_notes",
    );

    // (d) extract step placed after publish step
    let reordered = [
        "name: Release",
        "jobs:",
        "  publish:",
        "    runs-on: ubuntu-latest",
        "    steps:",
        "      - name: Checkout",
        "        uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
        "      - name: Publish GitHub Release",
        "        uses: softprops/action-gh-release@da05d552573ad5aba039eaac05058a918a7bf631 # v2.2.2",
        "        with:",
        "          body_path: ${{ runner.temp }}/release-notes.md",
        "          files: dist/*",
        "      - name: Extract release notes from CHANGELOG.md",
        "        shell: bash",
        "        run: |",
        "          NOTES_FILE=\"${RUNNER_TEMP}/release-notes.md\"",
        "          awk '1' CHANGELOG.md > \"$NOTES_FILE\"",
        "",
    ]
    .join("\n");
    assert_panics_with(
        || assert_release_notes_workflow_invariants(synthetic_path, &reordered),
        "must run before `softprops/action-gh-release`",
    );
}

#[cfg(unix)]
#[test]
fn ci_parity_release_changelog_extractor_matches_tags_and_rejects_missing() {
    let root = repo_root();
    let release_path = root.join(".github/workflows/release.yml");
    let release_content = fs::read_to_string(&release_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", release_path.display()));

    let steps = parse_publish_steps(&release_content);
    let extract_step = steps
        .iter()
        .find(|s| s.name.as_deref() == Some("Extract release notes from CHANGELOG.md"))
        .expect("release.yml must define `Extract release notes from CHANGELOG.md` step");
    assert_eq!(extract_step.shell.as_deref(), Some("bash"));
    let script = extract_step.run_body.trim();
    assert!(
        !script.is_empty(),
        "extracted release-notes script must not be empty"
    );

    let run_extractor =
        |work_dir: &Path, ref_name: &str| -> (std::process::Output, Option<String>) {
            let runner_temp = tempfile::tempdir().expect("create runner temp dir");
            let output = Command::new("bash")
                .arg("-c")
                .arg(script)
                .current_dir(work_dir)
                .env("GITHUB_REF_NAME", ref_name)
                .env("RUNNER_TEMP", runner_temp.path())
                .output()
                .expect("failed to execute release-notes extractor via bash");
            let notes_path = runner_temp.path().join("release-notes.md");
            let notes = fs::read_to_string(notes_path).ok();
            (output, notes)
        };

    // 1. Real repository CHANGELOG.md for current package version, v0.1.1, and v0.1.0
    let pkg_tag = format!("v{}", env!("CARGO_PKG_VERSION"));
    for tag in [pkg_tag.as_str(), "v0.1.1", "v0.1.0"] {
        let (output, notes) = run_extractor(&root, tag);
        assert!(
            output.status.success(),
            "extractor failed for real CHANGELOG.md tag `{tag}`: stderr={}",
            String::from_utf8_lossy(&output.stderr)
        );
        let body = notes.expect("release-notes.md must be written");
        assert!(
            !body.trim().is_empty(),
            "extracted body for `{tag}` must be non-empty"
        );
        assert!(
            !body.starts_with('\n') && !body.ends_with("\n\n"),
            "extracted body for `{tag}` must trim leading/trailing blank lines"
        );
        for line in body.lines() {
            assert!(
                !(line.starts_with('[') && line.contains("]:")),
                "extracted body for `{tag}` must exclude link-reference lines, found: `{line}`"
            );
        }
    }

    // 2. Synthetic CRLF CHANGELOG.md + v0.1.0 vs 0.1.0-rc.1 + literal dot + bottom link exclusion
    let synthetic_dir = tempfile::tempdir().expect("create synthetic changelog dir");
    let synthetic_changelog = [
        "# Changelog",
        "",
        "## [0X1Y0] - 2026-01-01",
        "",
        "- Regex wildcard trap line",
        "",
        "## [0.1.0-rc.1] - 2026-01-02",
        "",
        "- Release candidate notes",
        "",
        "## [0.1.0] - 2026-01-03",
        "",
        "",
        "### Added",
        "",
        "- Stable 0.1.0 feature",
        "",
        "",
        "## [0.0.1] - 2026-01-01",
        "   \t  ",
        "",
        "[0.1.1]: https://example.com/compare/v0.1.0...v0.1.1",
        "[0.1.0]: https://example.com/releases/tag/v0.1.0",
        "",
    ]
    .join("\r\n");
    fs::write(
        synthetic_dir.path().join("CHANGELOG.md"),
        synthetic_changelog,
    )
    .expect("write synthetic CHANGELOG.md");

    let (ok_out, ok_notes) = run_extractor(synthetic_dir.path(), "v0.1.0");
    assert!(
        ok_out.status.success(),
        "extractor failed for synthetic CRLF v0.1.0: stderr={}",
        String::from_utf8_lossy(&ok_out.stderr)
    );
    let body = ok_notes.expect("release-notes.md must be written for synthetic v0.1.0");
    assert!(!body.contains('\r'), "extracted notes must strip CR bytes");
    assert_eq!(body, "### Added\n\n- Stable 0.1.0 feature\n");
    assert!(!body.contains("Regex wildcard trap"));
    assert!(!body.contains("Release candidate notes"));
    assert!(!body.contains("[0.1.1]:"));

    // 3. Missing tag v9.9.9 must fail non-zero
    let (missing_out, _) = run_extractor(synthetic_dir.path(), "v9.9.9");
    assert!(
        !missing_out.status.success(),
        "extractor must fail non-zero for missing tag v9.9.9"
    );

    // 4. Empty / whitespace-only section v0.0.1 must fail non-zero
    let (empty_out, _) = run_extractor(synthetic_dir.path(), "v0.0.1");
    assert!(
        !empty_out.status.success(),
        "extractor must fail non-zero for empty section v0.0.1"
    );

    // 5. Missing CHANGELOG.md must fail non-zero
    let empty_dir = tempfile::tempdir().expect("create empty dir");
    let (no_file_out, _) = run_extractor(empty_dir.path(), "v0.1.0");
    assert!(
        !no_file_out.status.success(),
        "extractor must fail non-zero when CHANGELOG.md is missing"
    );
}

fn collect_files_with_extension(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    let entries =
        fs::read_dir(dir).unwrap_or_else(|e| panic!("failed to read dir {}: {e}", dir.display()));
    for entry in entries {
        let entry = entry.unwrap_or_else(|e| panic!("failed to read dir entry: {e}"));
        let path = entry.path();
        if path.is_dir() {
            collect_files_with_extension(&path, ext, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some(ext) {
            out.push(path);
        }
    }
}

fn find_banned_editor_tokens<'a>(content: &'a str, banned: &[&str]) -> Vec<(usize, &'a str)> {
    let mut hits = Vec::new();
    for (idx, line) in content.lines().enumerate() {
        for token in line.split(|c: char| !c.is_alphanumeric() && c != '_') {
            if !token.is_empty() && banned.iter().any(|b| token.eq_ignore_ascii_case(b)) {
                hits.push((idx + 1, token));
            }
        }
    }
    hits
}

#[test]
fn ci_parity_no_banned_editor_references_in_src_workflows_or_user_docs() {
    let banned: [&str; 3] = [
        concat!('v', 'i'),
        concat!('v', 'i', 'm'),
        concat!('n', 'v', 'i', 'm'),
    ];

    // Self-check: scanner flags standalone banned tokens (case-insensitively, including
    // inside quotes/punctuation/whitespace) while ignoring words containing those substrings.
    let positive_sample = format!(
        "fallback to {} if unset\nEDITOR=\"{}\"\ntry ({})\n",
        banned[0],
        banned[1].to_ascii_uppercase(),
        banned[2]
    );
    let positive_hits = find_banned_editor_tokens(&positive_sample, &banned);
    assert_eq!(
        positive_hits.len(),
        3,
        "scanner must detect all 3 standalone banned tokens, got: {positive_hits:?}"
    );
    assert_eq!(positive_hits[0].0, 1);
    assert_eq!(positive_hits[1].0, 2);
    assert_eq!(positive_hits[2].0, 3);

    let negative_sample = format!(
        "via view visible environment provide visual_mode my_{}_mode {}_helper",
        banned[0], banned[1]
    );
    let negative_hits = find_banned_editor_tokens(&negative_sample, &banned);
    assert!(
        negative_hits.is_empty(),
        "scanner must ignore ordinary words and underscore-joined identifiers, got: {negative_hits:?}"
    );

    let root = repo_root();
    let mut files_to_scan: Vec<PathBuf> = Vec::new();

    let mut src_files = Vec::new();
    collect_files_with_extension(&root.join("src"), "rs", &mut src_files);
    assert!(
        !src_files.is_empty(),
        "expected at least one .rs file under src/"
    );
    files_to_scan.extend(src_files);

    files_to_scan.push(root.join("README.md"));
    files_to_scan.push(root.join("CHANGELOG.md"));

    let mut workflow_files = Vec::new();
    collect_files_with_extension(&root.join(".github/workflows"), "yml", &mut workflow_files);
    assert!(
        !workflow_files.is_empty(),
        "expected at least one .yml file under .github/workflows/"
    );
    files_to_scan.extend(workflow_files);

    let excluded_audit_report = root.join("docs").join("codebase-audit-report.md");
    let mut doc_files = Vec::new();
    collect_files_with_extension(&root.join("docs"), "md", &mut doc_files);
    doc_files.retain(|p| p != &excluded_audit_report);
    assert!(
        !doc_files.is_empty(),
        "expected at least one user-facing .md file under docs/"
    );
    files_to_scan.extend(doc_files);

    files_to_scan.sort();

    let mut violations = Vec::new();
    for path in &files_to_scan {
        let content = fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
        let rel = path.strip_prefix(&root).unwrap_or(path);
        for (line_no, token) in find_banned_editor_tokens(&content, &banned) {
            violations.push(format!("{}:{}: `{}`", rel.display(), line_no, token));
        }
    }

    assert!(
        violations.is_empty(),
        "banned editor references found in src/, workflows, or user-facing docs:\n{}",
        violations.join("\n")
    );
}
