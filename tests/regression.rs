use std::fs;
use std::path::Path;
use std::process::Command as ProcessCommand;

use clap::Parser;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::Terminal;
use rocket_bench::adapter::{
    reconcile_status_batch, sync_pull_project, AdapterConfig, AdaptersFile, CommandSpec,
    ExportFormat, PullStatusResponse, PulledComponentStatus,
};
use rocket_bench::audit::{audit_project, compute_card_status, FindingKind};
use rocket_bench::cli::Cli;
use rocket_bench::error::RbError;
use rocket_bench::model::{
    CardStatus, Component, ComponentKind, Connection, EdgeKind, ExternalTaskRef, FeatureItem,
    GridConfig, GridPos, Project, ProjectConfig, TaskStatus,
};
use rocket_bench::storage;
use rocket_bench::theme;
use rocket_bench::tui::app::{App, InputMode};
use rocket_bench::tui::canvas::ZoomLevel;
use rocket_bench::tui::ui::{column_layout, render};

#[cfg(windows)]
fn encode_powershell_utf16le_base64(script: &str) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut bytes = Vec::with_capacity(script.len() * 2);
    for unit in script.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }

    let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0];
        let b1 = chunk.get(1).copied().unwrap_or(0);
        let b2 = chunk.get(2).copied().unwrap_or(0);

        encoded.push(ALPHABET[(b0 >> 2) as usize] as char);
        encoded.push(ALPHABET[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if chunk.len() > 1 {
            encoded.push(ALPHABET[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            encoded.push('=');
        }
        if chunk.len() > 2 {
            encoded.push(ALPHABET[(b2 & 0x3f) as usize] as char);
        } else {
            encoded.push('=');
        }
    }
    encoded
}

#[cfg(unix)]
fn mock_echo_command(response_json: &str) -> CommandSpec {
    CommandSpec {
        program: "sh".to_string(),
        args: vec![
            "-c".to_string(),
            r#"cat >/dev/null; printf '%s' "$1""#.to_string(),
            "_".to_string(),
            response_json.to_string(),
        ],
    }
}

#[cfg(windows)]
fn mock_echo_command(response_json: &str) -> CommandSpec {
    let escaped_json = response_json.replace('\'', "''");
    let script =
        format!("[Console]::In.ReadToEnd() | Out-Null; [Console]::Out.Write('{escaped_json}')");
    CommandSpec {
        program: "powershell".to_string(),
        args: vec![
            "-NoProfile".to_string(),
            "-NonInteractive".to_string(),
            "-EncodedCommand".to_string(),
            encode_powershell_utf16le_base64(&script),
        ],
    }
}

fn write_mock_pull_adapters_toml(adapters_path: &Path, pull_json: &str) {
    let adapters_file = AdaptersFile {
        adapters: vec![AdapterConfig {
            name: "mock_tracker".to_string(),
            export_format: ExportFormat::Json,
            push_component_cmd: None,
            push_feature_cmd: None,
            pull_status_cmd: Some(mock_echo_command(pull_json)),
        }],
    };
    let toml_content = toml::to_string_pretty(&adapters_file).expect("serialize adapters.toml");
    fs::write(adapters_path, toml_content).expect("write mock adapters.toml");
}

fn assert_no_tmp_files_recursive(dir: &Path) {
    for entry in fs::read_dir(dir).expect("read directory") {
        let entry = entry.expect("directory entry");
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        assert!(
            !name.contains(".tmp"),
            "unexpected leftover temp file: {}",
            path.display()
        );
        if path.is_dir() {
            assert_no_tmp_files_recursive(&path);
        }
    }
}

fn sample_component(id: &str, name: &str, position: GridPos) -> Component {
    Component {
        id: id.to_string(),
        name: name.to_string(),
        kind: ComponentKind::ServiceCore,
        parent_id: None,
        description: format!("{name} description"),
        relative_path: None,
        position,
        tags: Vec::new(),
        tech_stack: Vec::new(),
        files: Vec::new(),
        flags: Vec::new(),
        features: Vec::new(),
        external_tasks: Vec::new(),
        markdown_body: format!("# {name}\n"),
    }
}

#[test]
fn regression_storage_and_theme_reject_path_traversal_and_invalid_ids() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    storage::init_workspace(
        dir.path(),
        "Security Suite",
        "Path and ID regression checks",
    )
    .expect("init workspace");

    let overlong_id = "a".repeat(65);
    let invalid_ids: [&str; 7] = [
        "",
        "../escape",
        "a/b",
        "a\\b",
        "-lead",
        "Upper",
        overlong_id.as_str(),
    ];

    for bad_id in invalid_ids {
        assert!(
            storage::validate_component_id(bad_id).is_err(),
            "validate_component_id must reject {bad_id:?}"
        );
        let bad_component = sample_component(bad_id, "Bad Component", GridPos { col: 0, row: 0 });
        assert!(
            storage::save_component(dir.path(), &bad_component).is_err(),
            "save_component must reject {bad_id:?}"
        );
        assert!(
            storage::delete_component(dir.path(), bad_id).is_err(),
            "delete_component must reject {bad_id:?}"
        );
    }

    let themes_dir = dir.path().join(".rocket").join("themes");
    fs::create_dir_all(&themes_dir).expect("create themes dir");
    let invalid_themes = ["../evil", "nested/theme", ""];
    for bad_theme in invalid_themes {
        assert!(
            theme::validate_theme_name(bad_theme).is_err(),
            "validate_theme_name must reject {bad_theme:?}"
        );
        assert!(
            theme::resolve_theme(bad_theme, std::slice::from_ref(&themes_dir)).is_err(),
            "resolve_theme must reject {bad_theme:?}"
        );
    }

    let valid_id = "valid_id-1";
    assert!(storage::validate_component_id(valid_id).is_ok());
    let valid_component = sample_component(valid_id, "Valid Component", GridPos { col: 0, row: 0 });
    storage::save_component(dir.path(), &valid_component).expect("save valid component");

    let components_dir = dir
        .path()
        .join(storage::ROCKET_DIR)
        .join(storage::COMPONENTS_DIR);
    assert!(components_dir.join("valid_id-1.toml").is_file());
    assert!(components_dir.join("valid_id-1.md").is_file());

    // Confirm no files were written outside .rocket/components/ (such as root/escape.toml).
    let root_entries: Vec<String> = fs::read_dir(dir.path())
        .expect("read workspace root")
        .map(|entry| {
            entry
                .expect("root entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(root_entries, vec![storage::ROCKET_DIR.to_string()]);
    assert!(!dir.path().join("escape.toml").exists());
    assert!(!dir
        .path()
        .join(storage::ROCKET_DIR)
        .join("escape.toml")
        .exists());
}

#[test]
fn regression_storage_atomic_save_leaves_no_temp_files_and_preserves_markdown() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    storage::init_workspace(dir.path(), "Atomic Save Suite", "Atomic write checks")
        .expect("init workspace");

    let mut comp = sample_component("core_engine", "Core Engine", GridPos { col: 1, row: 1 });
    comp.description = "Initial description".to_string();
    comp.markdown_body = "# Core Engine\nVersion 1 notes.\n".to_string();
    storage::save_component(dir.path(), &comp).expect("first save");

    comp.description = "Updated description".to_string();
    comp.markdown_body = "# Core Engine\nVersion 2 notes by testuser@example.com.\n".to_string();
    storage::save_component(dir.path(), &comp).expect("second save");

    let reloaded = storage::load_project(dir.path()).expect("reload project");
    let loaded_comp = reloaded
        .component("core_engine")
        .expect("reloaded component present");
    assert_eq!(loaded_comp.description, "Updated description");
    assert_eq!(
        loaded_comp.markdown_body,
        "# Core Engine\nVersion 2 notes by testuser@example.com.\n"
    );

    assert_no_tmp_files_recursive(&dir.path().join(storage::ROCKET_DIR));

    storage::delete_component(dir.path(), "core_engine").expect("delete component");
    let components_dir = dir
        .path()
        .join(storage::ROCKET_DIR)
        .join(storage::COMPONENTS_DIR);
    assert!(!components_dir.join("core_engine.toml").exists());
    assert!(!components_dir.join("core_engine.md").exists());

    let second_delete = storage::delete_component(dir.path(), "core_engine");
    assert!(
        matches!(second_delete, Err(RbError::NotFound(_))),
        "expected Err(RbError::NotFound(_)) on second delete, got {second_delete:?}"
    );
}

#[test]
fn regression_audit_detects_grid_overlap_out_of_bounds_self_edge_and_hierarchy_drift() {
    let parent = sample_component("parent_svc", "Parent Service", GridPos { col: 1, row: 1 });
    let collider = sample_component(
        "collider_svc",
        "Collider Service",
        GridPos { col: 1, row: 1 },
    );
    let oob = sample_component(
        "oob_svc",
        "Out Of Bounds Service",
        GridPos { col: 9, row: 0 },
    );
    let mut drift_child =
        sample_component("child_svc", "Child Service", GridPos { col: 2, row: 1 });
    drift_child.parent_id = Some("parent_svc".to_string());

    let project = Project {
        config: ProjectConfig {
            name: "Audit Regression".to_string(),
            description: "Audit invariant check".to_string(),
            theme: "crt_amber".to_string(),
            active_adapters: Vec::new(),
            grid: GridConfig { cols: 4, rows: 4 },
            connections: vec![
                Connection {
                    from: "parent_svc".to_string(),
                    to: "parent_svc".to_string(),
                    kind: EdgeKind::DependsOn,
                    label: Some("self".to_string()),
                },
                Connection {
                    from: "parent_svc".to_string(),
                    to: "ghost_component".to_string(),
                    kind: EdgeKind::DataFlow,
                    label: None,
                },
            ],
        },
        components: vec![parent, collider, oob, drift_child],
    };

    let findings = audit_project(&project);

    let invalid_grid_count = findings
        .iter()
        .filter(|f| f.kind == FindingKind::InvalidGrid)
        .count();
    assert!(
        invalid_grid_count >= 2,
        "expected both overlap and out-of-bounds InvalidGrid findings, got {findings:?}"
    );
    assert!(
        findings
            .iter()
            .any(|f| f.kind == FindingKind::SelfConnection),
        "expected SelfConnection finding, got {findings:?}"
    );
    assert!(
        findings
            .iter()
            .any(|f| f.kind == FindingKind::DanglingConnection),
        "expected DanglingConnection finding, got {findings:?}"
    );
    assert!(
        findings
            .iter()
            .any(|f| f.kind == FindingKind::HierarchyDrift),
        "expected HierarchyDrift finding, got {findings:?}"
    );
}

#[test]
fn regression_cli_auto_pull_defaults_false_and_version_flag_succeeds() {
    let default_cli =
        Cli::try_parse_from(["rktb", "--path", "/tmp/example"]).expect("parse default CLI args");
    assert!(!default_cli.auto_pull);

    let opt_in_cli = Cli::try_parse_from(["rktb", "--path", "/tmp/example", "--auto-pull"])
        .expect("parse CLI args with --auto-pull");
    assert!(opt_in_cli.auto_pull);

    let output = ProcessCommand::new(env!("CARGO_BIN_EXE_rktb"))
        .arg("--version")
        .output()
        .expect("execute rktb --version");
    assert!(
        output.status.success(),
        "rktb --version failed: {:?}",
        output.status
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("rktb"),
        "expected stdout to contain 'rktb', got: {stdout:?}"
    );
    assert!(
        stdout.contains(env!("CARGO_PKG_VERSION")),
        "expected stdout to contain package version {}, got: {stdout:?}",
        env!("CARGO_PKG_VERSION")
    );
}

#[test]
fn regression_sync_reconcile_prunes_stale_tasks_dedups_and_links_unique_features() {
    let mut alpha = sample_component("alpha", "Alpha", GridPos { col: 0, row: 0 });
    alpha.external_tasks = vec![
        ExternalTaskRef {
            external_id: "T-1".to_string(),
            title: "Original T-1".to_string(),
            status: TaskStatus::Pending,
        },
        ExternalTaskRef {
            external_id: "T-2".to_string(),
            title: "Stale T-2".to_string(),
            status: TaskStatus::InProgress,
        },
    ];
    alpha.features = vec![
        FeatureItem {
            id: "F-1".to_string(),
            title: "Unique Feature".to_string(),
            pushed: false,
            external_id: None,
        },
        FeatureItem {
            id: "F-2".to_string(),
            title: "Shared Title".to_string(),
            pushed: false,
            external_id: None,
        },
    ];

    let mut beta = sample_component("beta", "Beta", GridPos { col: 1, row: 0 });
    beta.external_tasks = vec![ExternalTaskRef {
        external_id: "T-9".to_string(),
        title: "Untouched Beta Task".to_string(),
        status: TaskStatus::InProgress,
    }];

    let mut project = Project {
        config: ProjectConfig {
            name: "Reconcile Suite".to_string(),
            description: "Multi-adapter reconcile invariants".to_string(),
            theme: "crt_amber".to_string(),
            active_adapters: Vec::new(),
            grid: GridConfig::default(),
            connections: Vec::new(),
        },
        components: vec![alpha, beta],
    };

    let response_one = PullStatusResponse {
        components: vec![PulledComponentStatus {
            component_id: "alpha".to_string(),
            tasks: vec![
                ExternalTaskRef {
                    external_id: "T-1".to_string(),
                    title: "First Adapter T-1".to_string(),
                    status: TaskStatus::InProgress,
                },
                ExternalTaskRef {
                    external_id: "T-3".to_string(),
                    title: "Unique Feature".to_string(),
                    status: TaskStatus::Pending,
                },
                ExternalTaskRef {
                    external_id: "T-4".to_string(),
                    title: "Shared Title".to_string(),
                    status: TaskStatus::Pending,
                },
            ],
        }],
    };

    let response_two = PullStatusResponse {
        components: vec![PulledComponentStatus {
            component_id: "alpha".to_string(),
            tasks: vec![
                ExternalTaskRef {
                    external_id: "T-1".to_string(),
                    title: "Second Adapter T-1".to_string(),
                    status: TaskStatus::Complete,
                },
                ExternalTaskRef {
                    external_id: "T-5".to_string(),
                    title: "Shared Title".to_string(),
                    status: TaskStatus::InProgress,
                },
            ],
        }],
    };

    let summary = reconcile_status_batch(&mut project, &[response_one, response_two]);
    assert_eq!(summary.components_updated, 1);
    assert_eq!(summary.tasks_synced, 4);
    assert_eq!(summary.features_linked, 1);

    let alpha_after = project.component("alpha").expect("alpha present");
    assert!(
        !alpha_after
            .external_tasks
            .iter()
            .any(|t| t.external_id == "T-2"),
        "stale task T-2 must be pruned"
    );
    let t1_matches: Vec<&ExternalTaskRef> = alpha_after
        .external_tasks
        .iter()
        .filter(|t| t.external_id == "T-1")
        .collect();
    assert_eq!(
        t1_matches.len(),
        1,
        "T-1 must be deduplicated across adapters"
    );
    assert_eq!(t1_matches[0].title, "Second Adapter T-1");
    assert_eq!(t1_matches[0].status, TaskStatus::Complete);

    let unique_feat = alpha_after
        .features
        .iter()
        .find(|f| f.id == "F-1")
        .expect("F-1 present");
    assert!(unique_feat.pushed);
    assert_eq!(unique_feat.external_id.as_deref(), Some("T-3"));

    let ambiguous_feat = alpha_after
        .features
        .iter()
        .find(|f| f.id == "F-2")
        .expect("F-2 present");
    assert!(!ambiguous_feat.pushed);
    assert!(ambiguous_feat.external_id.is_none());

    let beta_after = project.component("beta").expect("beta present");
    assert_eq!(beta_after.external_tasks.len(), 1);
    assert_eq!(beta_after.external_tasks[0].external_id, "T-9");
}

#[test]
fn regression_sync_pull_persists_updates_and_preserves_markdown_on_disk() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    let mut project =
        storage::init_workspace(dir.path(), "Sync Persist Suite", "Disk persistence checks")
            .expect("init workspace");

    project.config.active_adapters = vec!["mock_tracker".to_string()];
    storage::save_project_config(dir.path(), &project.config).expect("save project config");

    let custom_markdown = "# API Core\nOwned by testuser@example.com\n";
    let mut api_core = sample_component("api_core", "API Core", GridPos { col: 0, row: 0 });
    api_core.markdown_body = custom_markdown.to_string();
    storage::save_component(dir.path(), &api_core).expect("save api_core");
    project.components.push(api_core);

    let adapters_path = dir.path().join("adapters.toml");
    let pull_json = r#"{"components":[{"component_id":"api_core","tasks":[{"external_id":"TASK-200","title":"Ship API Core","status":"complete"}]}]}"#;
    write_mock_pull_adapters_toml(&adapters_path, pull_json);

    let report =
        sync_pull_project(&mut project, dir.path(), &adapters_path, None).expect("sync pull");
    assert_eq!(report.adapters_count, 1);
    assert_eq!(report.components_updated, 1);
    assert_eq!(report.tasks_synced, 1);

    let reloaded = storage::load_project(dir.path()).expect("reload project after sync pull");
    let reloaded_api = reloaded
        .component("api_core")
        .expect("reloaded api_core present");
    assert_eq!(reloaded_api.external_tasks.len(), 1);
    assert_eq!(reloaded_api.external_tasks[0].external_id, "TASK-200");
    assert_eq!(reloaded_api.external_tasks[0].status, TaskStatus::Complete);
    assert_eq!(compute_card_status(reloaded_api), CardStatus::Complete);
    assert_eq!(reloaded_api.markdown_body, custom_markdown);
}

fn tui_key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn tui_type_text(app: &mut App, text: &str) {
    for ch in text.chars() {
        app.handle_key(tui_key(KeyCode::Char(ch)));
    }
}

fn render_tui_app(app: &mut App, width: u16, height: u16) -> Buffer {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).expect("create test terminal");
    terminal
        .draw(|frame| render(frame, app))
        .expect("draw frame");
    terminal.backend().buffer().clone()
}

fn buffer_to_string(buffer: &Buffer) -> String {
    let mut text = String::new();
    for y in 0..buffer.area.height {
        for x in 0..buffer.area.width {
            text.push_str(buffer[(x, y)].symbol());
        }
        text.push('\n');
    }
    text
}

fn rect_to_string(buffer: &Buffer, rect: Rect) -> String {
    let mut text = String::new();
    let max_x = rect.x.saturating_add(rect.width).min(buffer.area.width);
    let max_y = rect.y.saturating_add(rect.height).min(buffer.area.height);
    for y in rect.y..max_y {
        for x in rect.x..max_x {
            text.push_str(buffer[(x, y)].symbol());
        }
        text.push('\n');
    }
    text
}

fn select_component_by_id(app: &mut App, id: &str) {
    let visible_len = app.visible_component_indices().len();
    assert!(
        visible_len > 0,
        "expected visible component '{id}', but component list is empty"
    );
    let target_idx = app
        .visible_component_indices()
        .iter()
        .position(|&idx| app.project.components.get(idx).is_some_and(|c| c.id == id))
        .unwrap_or_else(|| panic!("expected visible component '{id}'"));

    let nav_key = if target_idx >= app.selected_index {
        KeyCode::Down
    } else {
        KeyCode::Up
    };

    for _ in 0..visible_len {
        if app.selected_component().is_some_and(|c| c.id == id) {
            return;
        }
        app.handle_key(tui_key(nav_key));
    }

    assert_eq!(
        app.selected_component().map(|c| c.id.as_str()),
        Some(id),
        "failed to navigate to visible component '{id}' via key events"
    );
}

#[test]
fn regression_tui_contains_edge_stays_synced_on_subcomponent_create_and_parent_delete() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    let mut project = storage::init_workspace(
        dir.path(),
        "Hierarchy Regression",
        "Contains edge synchronization checks",
    )
    .expect("init workspace");

    let parent = sample_component("parent_svc", "Parent Service", GridPos { col: 0, row: 0 });
    storage::save_component(dir.path(), &parent).expect("save parent_svc");
    project.components.push(parent);

    let mut app = App::new(
        dir.path().to_path_buf(),
        project,
        theme::default_theme().expect("load default theme"),
    );
    select_component_by_id(&mut app, "parent_svc");

    app.handle_key(tui_key(KeyCode::Char('a')));
    tui_type_text(&mut app, "child_svc");
    app.handle_key(tui_key(KeyCode::Tab));
    tui_type_text(&mut app, "Child Service");
    app.handle_key(tui_key(KeyCode::Enter));

    assert!(app.modal.is_none(), "sub-component modal should close");
    assert_eq!(
        app.project
            .component("child_svc")
            .and_then(|c| c.parent_id.as_deref()),
        Some("parent_svc")
    );
    assert!(
        app.project.config.connections.iter().any(|c| {
            c.from == "parent_svc" && c.to == "child_svc" && c.kind == EdgeKind::Contains
        }),
        "expected Contains edge from parent_svc to child_svc"
    );
    let create_findings = audit_project(&app.project);
    assert!(
        !create_findings
            .iter()
            .any(|f| f.kind == FindingKind::HierarchyDrift),
        "unexpected HierarchyDrift after sub-component creation: {create_findings:?}"
    );

    let reloaded_after_create = storage::load_project(dir.path()).expect("reload after create");
    assert_eq!(
        reloaded_after_create
            .component("child_svc")
            .and_then(|c| c.parent_id.as_deref()),
        Some("parent_svc")
    );
    assert!(reloaded_after_create
        .config
        .connections
        .iter()
        .any(|c| c.from == "parent_svc" && c.to == "child_svc" && c.kind == EdgeKind::Contains));

    select_component_by_id(&mut app, "parent_svc");
    app.handle_key(tui_key(KeyCode::Char('d')));
    app.handle_key(tui_key(KeyCode::Enter));

    assert!(app.modal.is_none(), "confirm-delete modal should close");
    assert!(app.project.component("parent_svc").is_none());
    let child_after_delete = app
        .project
        .component("child_svc")
        .expect("child_svc should remain after parent deletion");
    assert!(
        child_after_delete.parent_id.is_none(),
        "child_svc parent_id must be cleared when parent is deleted"
    );
    assert!(
        !app.project.config.connections.iter().any(|c| {
            c.from == "parent_svc" && c.to == "child_svc" && c.kind == EdgeKind::Contains
        }),
        "Contains edge must be removed when parent is deleted"
    );

    let delete_findings = audit_project(&app.project);
    assert!(
        !delete_findings.iter().any(|f| matches!(
            f.kind,
            FindingKind::HierarchyDrift
                | FindingKind::InvalidParent
                | FindingKind::DanglingConnection
        )),
        "unexpected audit findings after parent deletion: {delete_findings:?}"
    );

    let reloaded_after_delete = storage::load_project(dir.path()).expect("reload after delete");
    assert!(reloaded_after_delete.component("parent_svc").is_none());
    assert_eq!(
        reloaded_after_delete
            .component("child_svc")
            .and_then(|c| c.parent_id.as_deref()),
        None
    );
    assert!(!reloaded_after_delete
        .config
        .connections
        .iter()
        .any(|c| c.from == "parent_svc" || c.to == "parent_svc"));
}

#[test]
fn regression_tui_edit_connection_label_accepts_brackets_and_persists() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    let mut project = storage::init_workspace(
        dir.path(),
        "Edit Connection Regression",
        "Bracket input in connection label",
    )
    .expect("init workspace");

    let alpha = sample_component("alpha", "Alpha", GridPos { col: 0, row: 0 });
    let beta = sample_component("beta", "Beta", GridPos { col: 1, row: 0 });
    let gamma = sample_component("gamma", "Gamma", GridPos { col: 2, row: 0 });
    for comp in [&alpha, &beta, &gamma] {
        storage::save_component(dir.path(), comp).expect("save component");
    }
    project.components = vec![alpha, beta, gamma];
    project.config.connections = vec![
        Connection {
            from: "alpha".to_string(),
            to: "beta".to_string(),
            kind: EdgeKind::DependsOn,
            label: None,
        },
        Connection {
            from: "alpha".to_string(),
            to: "gamma".to_string(),
            kind: EdgeKind::DataFlow,
            label: None,
        },
    ];
    storage::save_project_config(dir.path(), &project.config).expect("save project config");

    let mut app = App::new(
        dir.path().to_path_buf(),
        project,
        theme::default_theme().expect("load default theme"),
    );
    select_component_by_id(&mut app, "alpha");

    app.handle_key(tui_key(KeyCode::Char('E')));
    assert!(app.modal.is_some(), "EditConnection modal should open");
    app.handle_key(tui_key(KeyCode::Tab));
    tui_type_text(&mut app, "[v2]");

    let buf = render_tui_app(&mut app, 80, 24);
    let rendered = buffer_to_string(&buf);
    assert!(
        rendered.contains("[v2]"),
        "expected rendered EditConnection modal to contain '[v2]', got:\n{rendered}"
    );

    app.handle_key(tui_key(KeyCode::Enter));
    assert!(app.modal.is_none(), "EditConnection modal should submit");

    let reloaded = storage::load_project(dir.path()).expect("reload project from disk");
    let updated_conn = reloaded
        .config
        .connections
        .iter()
        .find(|c| c.from == "alpha" && c.to == "beta")
        .expect("alpha -> beta connection present");
    assert_eq!(updated_conn.label, Some("[v2]".to_string()));
}

#[test]
fn regression_tui_unicode_wide_chars_and_control_chars_render_without_panic() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    let mut project = storage::init_workspace(
        dir.path(),
        "Unicode & Control Regression",
        "Wide characters and terminal escape sanitization",
    )
    .expect("init workspace");

    let mut comp = sample_component(
        "unicode_svc",
        "日本語テスト 🚀 \x1b[31mred\x1b[0m\tinfo",
        GridPos { col: 0, row: 0 },
    );
    comp.description = format!("日本語テスト \x1b[31mred\x1b[0m\tinfo {}", "x".repeat(120));
    comp.markdown_body =
        "# 日本語テスト 🚀\n\x1b[31mred\x1b[0m\tinfo for testuser@example.com\n".to_string();
    storage::save_component(dir.path(), &comp).expect("save unicode_svc");
    project.components.push(comp);

    let mut app = App::new(
        dir.path().to_path_buf(),
        project,
        theme::default_theme().expect("load default theme"),
    );

    for (width, height) in [(120_u16, 36_u16), (80_u16, 24_u16)] {
        let body_area = Rect::new(0, 3, width, height.saturating_sub(4));
        let cols = column_layout(body_area);
        for rect in cols {
            assert!(
                rect.x.saturating_add(rect.width) <= width,
                "column rect {rect:?} exceeds width {width}"
            );
            assert!(
                rect.y.saturating_add(rect.height) <= height,
                "column rect {rect:?} exceeds height {height}"
            );
        }
        assert!(
            cols[0].x.saturating_add(cols[0].width) <= cols[1].x
                && cols[1].x.saturating_add(cols[1].width) <= cols[2].x,
            "column rects overlap: {cols:?}"
        );

        for zoom in [ZoomLevel::Compact, ZoomLevel::Normal, ZoomLevel::Expanded] {
            app.viewport.zoom = zoom;
            let buf = render_tui_app(&mut app, width, height);
            let rendered = buffer_to_string(&buf);
            assert!(
                !rendered.contains('\x1b'),
                "rendered buffer at {width}x{height} ({zoom:?}) must not contain raw ESC bytes"
            );
        }
    }
}

#[test]
fn regression_tui_narrow_terminal_renders_cleanly_with_help_and_footer() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    let mut project = storage::init_workspace(
        dir.path(),
        "Narrow Terminal Regression",
        "80x24 and 40x16 layout and help modal checks",
    )
    .expect("init workspace");

    let comps = [
        sample_component("comp_a", "Component A", GridPos { col: 0, row: 0 }),
        sample_component("comp_b", "Component B", GridPos { col: 1, row: 0 }),
        sample_component("comp_c", "Component C", GridPos { col: 0, row: 1 }),
    ];
    for comp in &comps {
        storage::save_component(dir.path(), comp).expect("save component");
    }
    project.components.extend(comps);

    let mut app = App::new(
        dir.path().to_path_buf(),
        project,
        theme::default_theme().expect("load default theme"),
    );

    let buf_80x24 = render_tui_app(&mut app, 80, 24);
    let utility_row = rect_to_string(&buf_80x24, Rect::new(0, 0, 80, 1));
    assert!(
        utility_row.contains("? help"),
        "expected '? help' in 80x24 top utility row, got: {utility_row:?}"
    );
    let footer_row = rect_to_string(&buf_80x24, Rect::new(0, 23, 80, 1));
    assert!(
        footer_row.contains("quit"),
        "expected 'quit' in 80x24 footer row, got: {footer_row:?}"
    );

    app.handle_key(tui_key(KeyCode::Char('?')));
    assert!(app.modal.is_some(), "help modal should be open");
    assert_eq!(app.mode, InputMode::Modal);

    let help_buf_80x24 = render_tui_app(&mut app, 80, 24);
    let help_text = buffer_to_string(&help_buf_80x24);
    assert!(
        help_text.contains("Keyboard Help"),
        "expected 'Keyboard Help' title in 80x24 help modal"
    );
    assert!(
        help_text.contains("Close"),
        "expected close hint in 80x24 help modal, got:\n{help_text}"
    );

    let _help_buf_40x16 = render_tui_app(&mut app, 40, 16);

    app.handle_key(tui_key(KeyCode::Esc));
    assert!(app.modal.is_none(), "help modal should close on Esc");
    assert_eq!(app.mode, InputMode::Navigate);

    let _normal_buf_40x16 = render_tui_app(&mut app, 40, 16);
}

#[test]
fn regression_tui_editor_handoff_sets_pending_and_reloads_updated_markdown() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    let mut project = storage::init_workspace(
        dir.path(),
        "Editor Reload Regression",
        "External editor handoff and markdown reload checks",
    )
    .expect("init workspace");

    let doc_comp = sample_component("doc_comp", "Doc Component", GridPos { col: 0, row: 0 });
    storage::save_component(dir.path(), &doc_comp).expect("save doc_comp");
    project.components.push(doc_comp);

    let mut app = App::new(
        dir.path().to_path_buf(),
        project,
        theme::default_theme().expect("load default theme"),
    );
    select_component_by_id(&mut app, "doc_comp");

    app.handle_key(tui_key(KeyCode::Char('v')));
    assert_eq!(
        app.pending_editor_component,
        Some("doc_comp".to_string()),
        "pressing 'v' must set pending_editor_component"
    );

    let updated_markdown = "# Updated Spec\n日本語 notes for testuser@example.com\n";
    let md_path = dir
        .path()
        .join(storage::ROCKET_DIR)
        .join(storage::COMPONENTS_DIR)
        .join("doc_comp.md");
    fs::write(&md_path, updated_markdown).expect("write updated markdown file");

    app.reload_component_markdown("doc_comp")
        .expect("reload_component_markdown should succeed");
    assert_eq!(
        app.project
            .component("doc_comp")
            .expect("doc_comp present")
            .markdown_body,
        updated_markdown
    );

    let _initial_buf = render_tui_app(&mut app, 80, 24);
    let max_scroll = app.last_detail_max_scroll.unwrap_or(0);
    app.handle_key(tui_key(KeyCode::Tab));
    app.handle_key(tui_key(KeyCode::Tab));
    for _ in 0..max_scroll {
        app.handle_key(tui_key(KeyCode::Down));
    }

    let buf = render_tui_app(&mut app, 80, 24);
    let cols = column_layout(Rect::new(0, 3, 80, 20));
    let detail_pane = rect_to_string(&buf, cols[2]);
    assert!(
        detail_pane.contains("Updated Spec"),
        "expected 'Updated Spec' in right detail column, got:\n{detail_pane}"
    );
}
