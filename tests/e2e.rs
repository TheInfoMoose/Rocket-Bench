use std::collections::HashSet;
use std::fs;
use std::path::Path;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};
use ratatui::Terminal;
use rocket_bench::adapter::{AdapterConfig, AdaptersFile, CommandSpec, ExportFormat};
use rocket_bench::archetype::scaffold_component;
use rocket_bench::cli::{execute_command, Command, ExportKind};
use rocket_bench::model::{
    ComponentKind, Connection, EdgeKind, ExternalTaskRef, FeatureItem, GridConfig, GridPos,
    TaskStatus,
};
use rocket_bench::storage;
use rocket_bench::theme::{default_theme, DEFAULT_CRT_AMBER_RON};
use rocket_bench::tui::app::{App, FocusColumn, InputMode, ListFilter};
use rocket_bench::tui::canvas::ZoomLevel;
use rocket_bench::tui::ui::{column_layout, column_layout_for, render};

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

fn render_app(app: &mut App, width: u16, height: u16) -> Buffer {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).expect("create test terminal");
    terminal
        .draw(|frame| render(frame, app))
        .expect("draw frame");
    terminal.backend().buffer().clone()
}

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

#[cfg(unix)]
fn mock_log_and_echo_command(log_path: &Path, response_json: &str) -> CommandSpec {
    CommandSpec {
        program: "sh".to_string(),
        args: vec![
            "-c".to_string(),
            r#"cat >> "$1" && printf '%s' "$2""#.to_string(),
            "_".to_string(),
            log_path.display().to_string(),
            response_json.to_string(),
        ],
    }
}

#[cfg(windows)]
fn mock_log_and_echo_command(log_path: &Path, response_json: &str) -> CommandSpec {
    let escaped_path = log_path.display().to_string().replace('\'', "''");
    let escaped_json = response_json.replace('\'', "''");
    let script = format!(
        "$data = [Console]::In.ReadToEnd(); [System.IO.File]::AppendAllText('{escaped_path}', $data, (New-Object System.Text.UTF8Encoding($false))); [Console]::Out.Write('{escaped_json}')"
    );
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

fn write_mock_adapters_toml(adapters_path: &Path, pull_json: &str) {
    let adapters_file = AdaptersFile {
        adapters: vec![AdapterConfig {
            name: "mock_tracker".to_string(),
            export_format: ExportFormat::Json,
            push_component_cmd: Some(mock_echo_command(
                r#"{"external_id":"COMP-1","message":"pushed"}"#,
            )),
            push_feature_cmd: Some(mock_echo_command(
                r#"{"external_id":"EXT-101","message":"created"}"#,
            )),
            pull_status_cmd: Some(mock_echo_command(pull_json)),
        }],
    };
    let toml_content = toml::to_string_pretty(&adapters_file).expect("serialize adapters.toml");
    fs::write(adapters_path, toml_content).expect("write mock adapters.toml");
}

#[test]
fn e2e_cli_lifecycle_and_mock_adapter_roundtrip() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    let adapters_path = dir.path().join("adapters.toml");

    // 1. Init workspace via CLI
    let init_out = execute_command(
        dir.path(),
        &adapters_path,
        Command::Init {
            name: "apollo-e2e".to_string(),
            description: "End-to-end plan for testuser@example.com".to_string(),
        },
    )
    .expect("init workspace");
    assert_eq!(init_out.exit_code, 0);
    assert!(init_out.stdout.contains("apollo-e2e"));

    // 2. Scaffold and save components (`view_box` with an unpushed feature, `data_stream` as a gap)
    let mut view_box = scaffold_component(
        "view_box",
        "View Box",
        ComponentKind::UiView,
        GridPos { col: 0, row: 0 },
    );
    view_box.features.push(FeatureItem {
        id: "view_box_f1".to_string(),
        title: "Define layout and container bounds".to_string(),
        pushed: false,
        external_id: None,
    });
    view_box.relative_path = Some("src/view_box.rs".to_string());
    storage::save_component(dir.path(), &view_box).expect("save view_box");

    let mut data_stream = scaffold_component(
        "data_stream",
        "Data Stream",
        ComponentKind::DataStream,
        GridPos { col: 1, row: 0 },
    );
    data_stream.features.clear();
    data_stream.relative_path = Some("src/data_stream.rs".to_string());
    storage::save_component(dir.path(), &data_stream).expect("save data_stream");

    let mut project = storage::load_project(dir.path()).expect("load project");
    project.config.active_adapters = vec!["mock_tracker".to_string()];
    project.config.connections.push(Connection {
        from: "view_box".to_string(),
        to: "data_stream".to_string(),
        kind: EdgeKind::DataFlow,
        label: Some("telemetry".to_string()),
    });
    storage::save_project_config(dir.path(), &project.config).expect("save project config");

    // 3. Audit --strict exits non-zero while `data_stream` is a gap
    let audit_before = execute_command(
        dir.path(),
        &adapters_path,
        Command::Audit {
            strict: true,
            fail_on_warnings: false,
        },
    )
    .expect("run strict audit before sync");
    assert_eq!(audit_before.exit_code, 1);
    assert!(audit_before.stdout.contains("data_stream"));

    // 4. Export Manifest, Roadmap, and Json formats
    let manifest_out = execute_command(
        dir.path(),
        &adapters_path,
        Command::Export {
            format: ExportKind::Manifest,
            component: Some("view_box".to_string()),
        },
    )
    .expect("export manifest");
    assert_eq!(manifest_out.exit_code, 0);
    assert!(manifest_out.stdout.contains("id = \"view_box\""));
    assert!(manifest_out
        .stdout
        .contains("component_type = \"ui_crate\""));
    assert!(manifest_out.stdout.contains("target = \"data_stream\""));

    let roadmap_out = execute_command(
        dir.path(),
        &adapters_path,
        Command::Export {
            format: ExportKind::Roadmap,
            component: None,
        },
    )
    .expect("export roadmap");
    assert_eq!(roadmap_out.exit_code, 0);
    assert!(roadmap_out
        .stdout
        .contains("# apollo-e2e — Blueprint Roadmap"));
    assert!(roadmap_out.stdout.contains("View Box"));
    assert!(roadmap_out.stdout.contains("Data Stream"));

    let json_out = execute_command(
        dir.path(),
        &adapters_path,
        Command::Export {
            format: ExportKind::Json,
            component: None,
        },
    )
    .expect("export json");
    assert_eq!(json_out.exit_code, 0);
    let parsed_json: serde_json::Value =
        serde_json::from_str(&json_out.stdout).expect("parse exported json");
    assert_eq!(parsed_json["config"]["name"], "apollo-e2e");
    assert_eq!(
        parsed_json["components"]
            .as_array()
            .expect("components array")
            .len(),
        2
    );
    assert_eq!(
        parsed_json["config"]["connections"]
            .as_array()
            .expect("connections array")
            .len(),
        1
    );

    // 5. Configure mock `sh` adapter and run Push -> Pull
    let pull_json = r#"{"components":[{"component_id":"view_box","tasks":[{"external_id":"EXT-101","title":"Define layout and container bounds","status":"complete"}]},{"component_id":"data_stream","tasks":[{"external_id":"EXT-202","title":"Ingest telemetry from 192.0.2.10","status":"complete"}]}]}"#;
    write_mock_adapters_toml(&adapters_path, pull_json);

    let push_out = execute_command(
        dir.path(),
        &adapters_path,
        Command::Push {
            component: None,
            adapter: None,
        },
    )
    .expect("run push");
    assert_eq!(push_out.exit_code, 0);
    assert!(push_out.stdout.contains("1 feature(s)"));

    let after_push = storage::load_project(dir.path()).expect("load project after push");
    let pushed_view_box = after_push.component("view_box").expect("view_box exists");
    assert!(pushed_view_box.features[0].pushed);
    assert_eq!(
        pushed_view_box.features[0].external_id.as_deref(),
        Some("EXT-101")
    );

    let pull_out = execute_command(dir.path(), &adapters_path, Command::Pull { adapter: None })
        .expect("run pull");
    assert_eq!(pull_out.exit_code, 0);
    assert!(pull_out.stdout.contains("2 component(s) updated"));

    let after_pull = storage::load_project(dir.path()).expect("load project after pull");
    let synced_view_box = after_pull.component("view_box").expect("view_box exists");
    assert_eq!(synced_view_box.external_tasks.len(), 1);
    assert_eq!(
        synced_view_box.external_tasks[0].status,
        TaskStatus::Complete
    );
    let synced_stream = after_pull
        .component("data_stream")
        .expect("data_stream exists");
    assert_eq!(synced_stream.external_tasks.len(), 1);
    assert_eq!(synced_stream.external_tasks[0].status, TaskStatus::Complete);

    // 6. Audit --strict exits 0 now that all gaps are closed and features pushed
    let audit_after = execute_command(
        dir.path(),
        &adapters_path,
        Command::Audit {
            strict: true,
            fail_on_warnings: false,
        },
    )
    .expect("run strict audit after sync");
    assert_eq!(audit_after.exit_code, 0);
    assert!(audit_after.stdout.contains("No audit findings."));
}

#[test]
fn e2e_tui_live_sync_and_complete_green_border_snapshot() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    let adapters_path = dir.path().join("adapters.toml");

    storage::init_workspace(dir.path(), "mercury-tui", "Live TUI sync test")
        .expect("init workspace");

    let mut view_box = scaffold_component(
        "view_box",
        "View Box",
        ComponentKind::UiView,
        GridPos { col: 0, row: 0 },
    );
    view_box.features.push(FeatureItem {
        id: "view_box_f1".to_string(),
        title: "Define layout and container bounds".to_string(),
        pushed: false,
        external_id: None,
    });
    storage::save_component(dir.path(), &view_box).expect("save view_box");

    let mut data_stream = scaffold_component(
        "data_stream",
        "Data Stream",
        ComponentKind::DataStream,
        GridPos { col: 1, row: 0 },
    );
    data_stream.features.push(FeatureItem {
        id: "data_stream_f1".to_string(),
        title: "Define payload schema and framing".to_string(),
        pushed: false,
        external_id: None,
    });
    storage::save_component(dir.path(), &data_stream).expect("save data_stream");

    let mut project = storage::load_project(dir.path()).expect("load project");
    project.config.active_adapters = vec!["mock_tracker".to_string()];
    project.config.connections.push(Connection {
        from: "view_box".to_string(),
        to: "data_stream".to_string(),
        kind: EdgeKind::DataFlow,
        label: None,
    });
    storage::save_project_config(dir.path(), &project.config).expect("save config");

    let pull_json = r#"{"components":[{"component_id":"view_box","tasks":[{"external_id":"EXT-301","title":"Define layout and container bounds","status":"complete"}]},{"component_id":"data_stream","tasks":[{"external_id":"EXT-302","title":"Define payload schema and framing","status":"complete"}]}]}"#;
    write_mock_adapters_toml(&adapters_path, pull_json);

    let reloaded = storage::load_project(dir.path()).expect("reload project");
    let theme = default_theme().expect("load default theme");
    let mut app = App::new(dir.path().to_path_buf(), reloaded, theme);

    let sync_msg = app.sync_pull(&adapters_path).expect("sync_pull succeeds");
    assert!(sync_msg.contains("2 component(s) updated"));
    assert_eq!(app.gap_count(), 0);

    let buffer = render_app(&mut app, 140, 40);
    let snapshot = buffer_to_string(&buffer);

    assert!(snapshot.contains("View Box"));
    assert!(snapshot.contains("Data Stream"));
    assert!(snapshot.contains("Tasks 1/1"));
    assert!(snapshot.contains('>'));
    assert!(snapshot.contains("GAPS: 0"));

    let complete_rgb = app.theme.palette.status_complete;
    assert!(complete_rgb.g > complete_rgb.r);
    let expected_color = Color::Rgb(complete_rgb.r, complete_rgb.g, complete_rgb.b);
    let border_symbols = ["┌", "┐", "└", "┘", "─", "│", "╔", "╗", "╚", "╝", "═", "║"];

    let has_complete_green_border = (0..buffer.area.height).any(|y| {
        (0..buffer.area.width).any(|x| {
            let cell = &buffer[(x, y)];
            border_symbols.contains(&cell.symbol()) && cell.fg == expected_color
        })
    });
    assert!(
        has_complete_green_border,
        "expected at least one completed card border cell with status_complete color {expected_color:?}"
    );
}

#[test]
fn e2e_tui_viewport_panning_theme_switch_and_help_overlay() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    let theme_dir = tempfile::tempdir().expect("create custom theme tempdir");

    storage::init_workspace(dir.path(), "gemini-ui", "Interactive TUI workflow test")
        .expect("init workspace");

    let origin = scaffold_component(
        "origin_hub",
        "Origin Hub",
        ComponentKind::ServiceCore,
        GridPos { col: 0, row: 0 },
    );
    storage::save_component(dir.path(), &origin).expect("save origin_hub");

    let remote = scaffold_component(
        "remote_relay",
        "Remote Relay",
        ComponentKind::DataStream,
        GridPos { col: 4, row: 2 },
    );
    storage::save_component(dir.path(), &remote).expect("save remote_relay");

    // Write custom `.ron` theme with distinct background/foreground RGB
    let custom_ron = DEFAULT_CRT_AMBER_RON
        .replace("\"crt_amber\"", "\"cobalt_test\"")
        .replace(
            "background: (r: 10, g: 10, b: 8)",
            "background: (r: 12, g: 24, b: 48)",
        )
        .replace(
            "foreground: (r: 255, g: 176, b: 0)",
            "foreground: (r: 180, g: 220, b: 255)",
        );
    fs::write(theme_dir.path().join("cobalt_test.ron"), custom_ron)
        .expect("write custom cobalt_test.ron");

    let project = storage::load_project(dir.path()).expect("load project");
    let theme = default_theme().expect("load default theme");
    let mut app = App::new(dir.path().to_path_buf(), project, theme);
    app.theme_dirs = vec![theme_dir.path().to_path_buf()];

    // 1. Select off-screen component at (col: 4, row: 2) and verify viewport panning
    let remote_idx = app
        .project
        .components
        .iter()
        .position(|c| c.id == "remote_relay")
        .expect("remote_relay index");
    app.selected_index = remote_idx;
    assert_eq!(app.viewport.scroll_col, 0);
    assert_eq!(app.viewport.scroll_row, 0);

    let panned_buffer = render_app(&mut app, 120, 35);
    let panned_text = buffer_to_string(&panned_buffer);
    assert!(
        app.viewport.scroll_col > 0 || app.viewport.scroll_row > 0,
        "expected viewport to pan to off-screen component"
    );
    assert!(panned_text.contains("Remote Relay"));

    // 2. Press 't' to open theme switcher, select `cobalt_test`, apply with Enter
    app.handle_key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE));
    let switcher_text = buffer_to_string(&render_app(&mut app, 120, 35));
    assert!(switcher_text.contains("Switch Theme"));
    assert!(switcher_text.contains("cobalt_test"));

    // Available themes are sorted: ["cobalt_test", "crt_amber"]; initial selection is "crt_amber" (1)
    app.handle_key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
    app.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));

    assert_eq!(app.project.config.theme, "cobalt_test");
    assert_eq!(app.theme.name, "cobalt_test");

    // Verify theme persistence in `.rocket/project.toml`
    let persisted = storage::load_project(dir.path()).expect("reload persisted project");
    assert_eq!(persisted.config.theme, "cobalt_test");

    // Verify rendered buffer uses the new theme's background and foreground RGB colors
    let themed_buffer = render_app(&mut app, 120, 35);
    let expected_bg = Color::Rgb(12, 24, 48);
    let expected_fg = Color::Rgb(180, 220, 255);
    let has_new_bg = (0..themed_buffer.area.height)
        .any(|y| (0..themed_buffer.area.width).any(|x| themed_buffer[(x, y)].bg == expected_bg));
    let has_new_fg = (0..themed_buffer.area.height)
        .any(|y| (0..themed_buffer.area.width).any(|x| themed_buffer[(x, y)].fg == expected_fg));
    assert!(
        has_new_bg,
        "expected buffer to contain new theme background"
    );
    assert!(
        has_new_fg,
        "expected buffer to contain new theme foreground"
    );

    // 3. Press '?' to open Keyboard Help overlay and verify rendered keybinding docs
    app.handle_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE));
    let help_text = buffer_to_string(&render_app(&mut app, 120, 35));
    assert!(help_text.contains("Keyboard Help"));
    assert!(help_text.contains("Tab / Shift+Tab"));
    assert!(help_text.contains("Switch RON theme"));
    assert!(help_text.contains("Pull status from active adapters"));

    // Close help overlay
    app.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(app.modal.is_none());
}

#[test]
fn e2e_multi_adapter_feature_push_cli_and_tui() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    let adapters_path = dir.path().join("adapters.toml");
    let log_a = dir.path().join("tracker_a.log");
    let log_b = dir.path().join("tracker_b.log");

    storage::init_workspace(
        dir.path(),
        "gemini-multi",
        "Multi-adapter push verification for testuser@example.com",
    )
    .expect("init workspace");

    let mut cli_comp = scaffold_component(
        "cli_svc",
        "CLI Service",
        ComponentKind::ServiceCore,
        GridPos { col: 0, row: 0 },
    );
    cli_comp.features.push(FeatureItem {
        id: "cli_svc_f1".to_string(),
        title: "Define domain API and error contracts".to_string(),
        pushed: false,
        external_id: None,
    });
    storage::save_component(dir.path(), &cli_comp).expect("save cli_svc");

    let mut tui_comp = scaffold_component(
        "tui_view",
        "TUI View",
        ComponentKind::UiView,
        GridPos { col: 1, row: 0 },
    );
    tui_comp.features.push(FeatureItem {
        id: "tui_view_f1".to_string(),
        title: "Define layout and container bounds".to_string(),
        pushed: false,
        external_id: None,
    });
    storage::save_component(dir.path(), &tui_comp).expect("save tui_view");

    let mut project = storage::load_project(dir.path()).expect("load project");
    project.config.active_adapters = vec!["tracker_a".to_string(), "tracker_b".to_string()];
    storage::save_project_config(dir.path(), &project.config).expect("save project config");

    let adapters_file = AdaptersFile {
        adapters: vec![
            AdapterConfig {
                name: "tracker_a".to_string(),
                export_format: ExportFormat::Json,
                push_component_cmd: None,
                push_feature_cmd: Some(mock_log_and_echo_command(
                    &log_a,
                    r#"{"external_id":"A-100","message":"ok"}"#,
                )),
                pull_status_cmd: None,
            },
            AdapterConfig {
                name: "tracker_b".to_string(),
                export_format: ExportFormat::Json,
                push_component_cmd: None,
                push_feature_cmd: Some(mock_log_and_echo_command(
                    &log_b,
                    r#"{"external_id":"B-200","message":"ok"}"#,
                )),
                pull_status_cmd: None,
            },
        ],
    };
    fs::write(
        &adapters_path,
        toml::to_string_pretty(&adapters_file).expect("serialize adapters.toml"),
    )
    .expect("write adapters.toml");

    // 1. CLI push on `cli_svc`
    let cli_out = execute_command(
        dir.path(),
        &adapters_path,
        Command::Push {
            component: Some("cli_svc".to_string()),
            adapter: None,
        },
    )
    .expect("CLI multi-adapter push succeeds");
    assert_eq!(cli_out.exit_code, 0);
    assert!(cli_out.stdout.contains("2 feature(s) across 2 adapter(s)"));

    let log_a_after_cli = fs::read_to_string(&log_a).expect("read tracker_a log after CLI");
    let log_b_after_cli = fs::read_to_string(&log_b).expect("read tracker_b log after CLI");
    assert!(log_a_after_cli.contains("cli_svc_f1"));
    assert!(log_b_after_cli.contains("cli_svc_f1"));

    let after_cli = storage::load_project(dir.path()).expect("reload project after CLI push");
    let persisted_cli = after_cli.component("cli_svc").expect("cli_svc exists");
    assert!(persisted_cli.features[0].pushed);
    assert_eq!(
        persisted_cli.features[0].external_id.as_deref(),
        Some("A-100")
    );

    // 2. TUI push on `tui_view`
    let theme = default_theme().expect("load default theme");
    let mut app = App::new(dir.path().to_path_buf(), after_cli, theme);
    let tui_idx = app
        .project
        .components
        .iter()
        .position(|c| c.id == "tui_view")
        .expect("tui_view index");
    app.selected_index = tui_idx;

    let tui_summary = app
        .sync_push_selected(&adapters_path)
        .expect("TUI multi-adapter push succeeds");
    assert!(tui_summary.contains("2 feature(s) across 2 adapter(s)"));

    let log_a_after_tui = fs::read_to_string(&log_a).expect("read tracker_a log after TUI");
    let log_b_after_tui = fs::read_to_string(&log_b).expect("read tracker_b log after TUI");
    assert!(log_a_after_tui.contains("tui_view_f1"));
    assert!(log_b_after_tui.contains("tui_view_f1"));

    let after_tui = storage::load_project(dir.path()).expect("reload project after TUI push");
    let persisted_tui = after_tui.component("tui_view").expect("tui_view exists");
    assert!(persisted_tui.features[0].pushed);
    assert_eq!(
        persisted_tui.features[0].external_id.as_deref(),
        Some("A-100")
    );
}

#[test]
fn e2e_help_overlay_80x24_shows_close_footer_hint() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    storage::init_workspace(dir.path(), "help-80x24", "80x24 help modal test")
        .expect("init workspace");
    let project = storage::load_project(dir.path()).expect("load project");
    let theme = default_theme().expect("load default theme");
    let mut app = App::new(dir.path().to_path_buf(), project, theme);

    app.handle_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE));
    let snapshot = buffer_to_string(&render_app(&mut app, 80, 24));
    assert!(
        snapshot.contains("[Esc/?/Enter/q] Close"),
        "expected help overlay footer hint to be visible at 80x24, got:\n{snapshot}"
    );
}

#[test]
fn e2e_tui_delete_connection_and_component_persists_to_disk() {
    use rocket_bench::audit::{audit_project, FindingKind};

    let dir = tempfile::tempdir().expect("create workspace tempdir");
    storage::init_workspace(
        dir.path(),
        "delete-e2e",
        "Delete component and connection E2E for testuser@example.com",
    )
    .expect("init workspace");

    let alpha = scaffold_component(
        "alpha_core",
        "Alpha Core",
        ComponentKind::ServiceCore,
        GridPos { col: 0, row: 0 },
    );
    let beta = scaffold_component(
        "beta_stream",
        "Beta Stream",
        ComponentKind::DataStream,
        GridPos { col: 1, row: 0 },
    );
    let gamma = scaffold_component(
        "gamma_view",
        "Gamma View",
        ComponentKind::UiView,
        GridPos { col: 2, row: 0 },
    );
    storage::save_component(dir.path(), &alpha).expect("save alpha_core");
    storage::save_component(dir.path(), &beta).expect("save beta_stream");
    storage::save_component(dir.path(), &gamma).expect("save gamma_view");

    let mut project = storage::load_project(dir.path()).expect("load project");
    project.config.connections = vec![
        Connection {
            from: "alpha_core".to_string(),
            to: "beta_stream".to_string(),
            kind: EdgeKind::DependsOn,
            label: None,
        },
        Connection {
            from: "beta_stream".to_string(),
            to: "gamma_view".to_string(),
            kind: EdgeKind::DataFlow,
            label: Some("events".to_string()),
        },
        Connection {
            from: "gamma_view".to_string(),
            to: "alpha_core".to_string(),
            kind: EdgeKind::Renders,
            label: None,
        },
    ];
    storage::save_project_config(dir.path(), &project.config).expect("save project config");

    let loaded_init = storage::load_project(dir.path()).expect("reload project");
    let theme = default_theme().expect("load default theme");
    let mut app = App::new(dir.path().to_path_buf(), loaded_init, theme);

    // 1. Press 'D' + 'y' on alpha_core to delete outgoing connection alpha_core -> beta_stream
    app.handle_key(KeyEvent::new(KeyCode::Char('D'), KeyModifiers::NONE));
    let confirm_conn_snap = buffer_to_string(&render_app(&mut app, 120, 35));
    assert!(confirm_conn_snap.contains("Delete Connection"));
    assert!(confirm_conn_snap.contains("alpha_core -> beta_stream"));
    app.handle_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));

    let after_conn_delete = storage::load_project(dir.path()).expect("reload after conn delete");
    assert_eq!(after_conn_delete.config.connections.len(), 2);
    assert!(!after_conn_delete
        .config
        .connections
        .iter()
        .any(|c| c.from == "alpha_core" && c.to == "beta_stream"));
    assert!(!audit_project(&after_conn_delete)
        .iter()
        .any(|f| f.kind == FindingKind::DanglingConnection));

    // 2. Press 'd' + 'n' on alpha_core to cancel component deletion
    app.handle_key(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE));
    let confirm_comp_snap = buffer_to_string(&render_app(&mut app, 120, 35));
    assert!(confirm_comp_snap.contains("Delete Component"));
    assert!(confirm_comp_snap.contains("Alpha Core"));
    app.handle_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE));

    let after_cancel = storage::load_project(dir.path()).expect("reload after cancel");
    assert!(after_cancel.component("alpha_core").is_some());
    assert_eq!(after_cancel.components.len(), 3);
    assert_eq!(after_cancel.config.connections.len(), 2);
    assert!(!audit_project(&after_cancel)
        .iter()
        .any(|f| f.kind == FindingKind::DanglingConnection));

    // 3. Select beta_stream (has incident edge beta_stream -> gamma_view) and press 'd' + 'y'
    let beta_idx = app
        .project
        .components
        .iter()
        .position(|c| c.id == "beta_stream")
        .expect("beta_stream index");
    app.selected_index = beta_idx;
    app.handle_key(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE));
    app.handle_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));

    let after_comp_delete = storage::load_project(dir.path()).expect("reload after comp delete");
    assert!(after_comp_delete.component("beta_stream").is_none());
    assert_eq!(after_comp_delete.components.len(), 2);
    assert_eq!(after_comp_delete.config.connections.len(), 1);
    assert_eq!(after_comp_delete.config.connections[0].from, "gamma_view");
    assert_eq!(after_comp_delete.config.connections[0].to, "alpha_core");
    assert!(!audit_project(&after_comp_delete)
        .iter()
        .any(|f| f.kind == FindingKind::DanglingConnection));
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn type_text(app: &mut App, text: &str) {
    for ch in text.chars() {
        app.handle_key(key(KeyCode::Char(ch)));
    }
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
        app.handle_key(key(nav_key));
    }

    assert_eq!(
        app.selected_component().map(|c| c.id.as_str()),
        Some(id),
        "failed to navigate to visible component '{id}' via key events"
    );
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

#[test]
fn e2e_sub_component_creation_expand_collapse_and_collision_shifting() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    storage::init_workspace(
        dir.path(),
        "apollo-subcomp",
        "Sub-component hierarchy E2E for testuser@example.com",
    )
    .expect("init workspace");

    let api_gateway = scaffold_component(
        "api_gateway",
        "API Gateway",
        ComponentKind::Interface,
        GridPos { col: 0, row: 0 },
    );
    let auth_svc = scaffold_component(
        "auth_svc",
        "Auth Svc",
        ComponentKind::Logic,
        GridPos { col: 1, row: 0 },
    );
    storage::save_component(dir.path(), &api_gateway).expect("save api_gateway");
    storage::save_component(dir.path(), &auth_svc).expect("save auth_svc");

    let project = storage::load_project(dir.path()).expect("load project");
    let theme = default_theme().expect("load default theme");
    let mut app = App::new(dir.path().to_path_buf(), project, theme);

    // 1. Create sub-component `rate_limiter` under `api_gateway` using `a`
    select_component_by_id(&mut app, "api_gateway");
    app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut app, "rate_limiter");
    app.handle_key(key(KeyCode::Tab));
    type_text(&mut app, "Rate Limiter");
    app.handle_key(key(KeyCode::Enter));
    assert!(app.modal.is_none());

    let after_create = storage::load_project(dir.path()).expect("reload after sub-comp create");
    let rate_limiter = after_create
        .component("rate_limiter")
        .expect("rate_limiter persisted on disk");
    let persisted_gateway = after_create
        .component("api_gateway")
        .expect("api_gateway persisted");
    let persisted_auth = after_create
        .component("auth_svc")
        .expect("auth_svc persisted");

    assert_eq!(rate_limiter.parent_id.as_deref(), Some("api_gateway"));
    assert_ne!(rate_limiter.position, persisted_gateway.position);
    assert_ne!(rate_limiter.position, persisted_auth.position);
    let rate_pos = rate_limiter.position;

    let canvas_rect = column_layout(Rect::new(0, 3, 140, 36))[1];
    let expanded_buf = render_app(&mut app, 140, 40);
    let expanded_canvas = rect_to_string(&expanded_buf, canvas_rect);
    assert!(
        expanded_canvas.contains("Rate Li"),
        "expected rate_limiter visible on canvas:\n{expanded_canvas}"
    );
    assert!(
        expanded_canvas.contains("[-1]"),
        "expected [-1] badge on api_gateway:\n{expanded_canvas}"
    );

    // 2. Collapse `api_gateway` via Space
    select_component_by_id(&mut app, "api_gateway");
    app.handle_key(key(KeyCode::Char(' ')));

    let visible_ids_collapsed: Vec<&str> = app
        .visible_component_indices()
        .into_iter()
        .filter_map(|idx| app.project.components.get(idx).map(|c| c.id.as_str()))
        .collect();
    assert!(!visible_ids_collapsed.contains(&"rate_limiter"));

    let collapsed_buf = render_app(&mut app, 140, 40);
    let collapsed_canvas = rect_to_string(&collapsed_buf, canvas_rect);
    assert!(
        collapsed_canvas.contains("[+1]"),
        "expected [+1] badge on collapsed api_gateway:\n{collapsed_canvas}"
    );
    assert!(!collapsed_canvas.contains("Rate Li"));

    // 3. Seed collision by moving `auth_svc` onto `rate_limiter`'s hidden GridPos on disk and reloading
    let mut colliding_auth = persisted_auth.clone();
    colliding_auth.position = rate_pos;
    storage::save_component(dir.path(), &colliding_auth).expect("save colliding auth_svc");

    let reloaded_project = storage::load_project(dir.path()).expect("reload colliding project");
    let theme2 = default_theme().expect("load default theme");
    let mut app2 = App::new(dir.path().to_path_buf(), reloaded_project, theme2);

    // Expand `api_gateway` via Space and verify collision shifting
    select_component_by_id(&mut app2, "api_gateway");
    app2.handle_key(key(KeyCode::Char(' ')));

    let visible_indices_after = app2.visible_component_indices();
    let visible_ids_after: Vec<&str> = visible_indices_after
        .iter()
        .filter_map(|&idx| app2.project.components.get(idx).map(|c| c.id.as_str()))
        .collect();
    assert!(visible_ids_after.contains(&"rate_limiter"));
    assert!(visible_ids_after.contains(&"auth_svc"));

    let visible_positions: HashSet<GridPos> = visible_indices_after
        .iter()
        .filter_map(|&idx| app2.project.components.get(idx).map(|c| c.position))
        .collect();
    assert_eq!(
        visible_positions.len(),
        visible_indices_after.len(),
        "no two visible components should share a GridPos after expand"
    );

    let after_expand = storage::load_project(dir.path()).expect("reload after expand shift");
    let final_rate = after_expand
        .component("rate_limiter")
        .expect("rate_limiter exists");
    let final_auth = after_expand.component("auth_svc").expect("auth_svc exists");
    let final_gw = after_expand
        .component("api_gateway")
        .expect("api_gateway exists");

    assert_eq!(final_rate.parent_id.as_deref(), Some("api_gateway"));
    assert_eq!(final_rate.position, rate_pos);
    assert_ne!(final_auth.position, final_rate.position);
    assert_ne!(final_auth.position, final_gw.position);
}

#[test]
fn e2e_edge_contains_ingestion_mutable_archetype_and_connect_semantics() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    storage::init_workspace(
        dir.path(),
        "gemini-semantics",
        "Edge contains & archetype mutation E2E for testuser@example.com",
    )
    .expect("init workspace");

    let custom_desc = "Primary web client for example.com".to_string();
    let custom_body = "## Custom Notes\n\nKeep this blueprint body intact.\n".to_string();

    let mut frontend = scaffold_component(
        "frontend",
        "Frontend",
        ComponentKind::Concept,
        GridPos { col: 0, row: 0 },
    );
    frontend.description = custom_desc.clone();
    frontend.markdown_body = custom_body.clone();
    let backend = scaffold_component(
        "backend",
        "Backend",
        ComponentKind::Concept,
        GridPos { col: 1, row: 0 },
    );
    let widget_lib = scaffold_component(
        "widget_lib",
        "Widget Lib",
        ComponentKind::Concept,
        GridPos { col: 2, row: 0 },
    );
    storage::save_component(dir.path(), &frontend).expect("save frontend");
    storage::save_component(dir.path(), &backend).expect("save backend");
    storage::save_component(dir.path(), &widget_lib).expect("save widget_lib");

    let project = storage::load_project(dir.path()).expect("load project");
    let theme = default_theme().expect("load default theme");
    let mut app = App::new(dir.path().to_path_buf(), project, theme);

    // 1. Drive `c` on `frontend`, navigate to `backend`, confirm with Enter
    select_component_by_id(&mut app, "frontend");
    app.handle_key(key(KeyCode::Char('c')));
    assert!(
        app.status_message.contains("depends on <target>"),
        "unexpected connect prompt: {}",
        app.status_message
    );

    let mut steps = 0;
    while app.selected_component().map(|c| c.id.as_str()) != Some("backend") {
        app.handle_key(key(KeyCode::Down));
        steps += 1;
        assert!(steps <= 10, "failed to navigate to backend");
    }
    app.handle_key(key(KeyCode::Enter));
    assert!(
        app.status_message.contains("frontend depends on backend"),
        "unexpected connect confirmation: {}",
        app.status_message
    );

    let after_connect = storage::load_project(dir.path()).expect("reload after connect");
    assert!(after_connect
        .config
        .connections
        .iter()
        .any(|c| { c.from == "frontend" && c.to == "backend" && c.kind == EdgeKind::DependsOn }));

    // 2. Reselect `frontend` and delete `frontend -> backend` via `D` + `y`
    select_component_by_id(&mut app, "frontend");
    app.handle_key(key(KeyCode::Char('D')));
    app.handle_key(key(KeyCode::Char('y')));
    let after_del_conn = storage::load_project(dir.path()).expect("reload after delete conn");
    assert!(after_del_conn.config.connections.is_empty());

    // 3. Drive `e` on `frontend`: change archetype to Interface and add sub-component
    select_component_by_id(&mut app, "frontend");
    app.handle_key(key(KeyCode::Char('e')));
    // Field 0 (Name) -> Tab -> Field 1 (Archetype: Concept -> Right -> Interface)
    app.handle_key(key(KeyCode::Tab));
    app.handle_key(key(KeyCode::Right));
    // Field 1 -> Tab x5 -> Field 6 (Add Sub-component)
    for _ in 0..5 {
        app.handle_key(key(KeyCode::Tab));
    }
    type_text(&mut app, "Nav Header");
    app.handle_key(key(KeyCode::Enter));
    assert!(app.modal.is_none());

    let after_edit = storage::load_project(dir.path()).expect("reload after edit component");
    let edited_frontend = after_edit
        .component("frontend")
        .expect("frontend still exists");
    assert_eq!(edited_frontend.kind, ComponentKind::Interface);
    assert_eq!(edited_frontend.description, custom_desc);
    assert_eq!(edited_frontend.markdown_body, custom_body);
    let nav_header = after_edit
        .component("nav_header")
        .expect("new sub-component nav_header persisted");
    assert_eq!(nav_header.parent_id.as_deref(), Some("frontend"));

    // 4. Reselect `frontend`, connect `frontend -> widget_lib`, then edit edge via `E` to Contains
    select_component_by_id(&mut app, "frontend");
    app.handle_key(key(KeyCode::Char('c')));
    steps = 0;
    while app.selected_component().map(|c| c.id.as_str()) != Some("widget_lib") {
        app.handle_key(key(KeyCode::Down));
        steps += 1;
        assert!(steps <= 10, "failed to navigate to widget_lib");
    }
    app.handle_key(key(KeyCode::Enter));

    select_component_by_id(&mut app, "frontend");
    app.handle_key(key(KeyCode::Char('E')));
    // frontend has two outgoing edges: frontend -> nav_header (Contains), frontend -> widget_lib (DependsOn)
    app.handle_key(key(KeyCode::Char(']')));
    // EDGE_KINDS: DependsOn(0) -> DataFlow(1) -> Renders(2) -> Invokes(3) -> Contains(4)
    for _ in 0..4 {
        app.handle_key(key(KeyCode::Right));
    }
    app.handle_key(key(KeyCode::Enter));
    assert!(app.modal.is_none());

    let after_contains = storage::load_project(dir.path()).expect("reload after Contains edge");
    assert_eq!(
        after_contains
            .component("widget_lib")
            .expect("widget_lib exists")
            .parent_id
            .as_deref(),
        Some("frontend")
    );

    // 5. Drive `E` again on `frontend` to change Contains back to DependsOn and verify detachment
    select_component_by_id(&mut app, "frontend");
    app.handle_key(key(KeyCode::Char('E')));
    app.handle_key(key(KeyCode::Char(']')));
    for _ in 0..4 {
        app.handle_key(key(KeyCode::Left));
    }
    app.handle_key(key(KeyCode::Enter));
    assert!(app.modal.is_none());

    let after_detach = storage::load_project(dir.path()).expect("reload after DependsOn edge");
    assert_eq!(
        after_detach
            .component("widget_lib")
            .expect("widget_lib exists")
            .parent_id,
        None
    );
}

#[test]
fn e2e_canvas_zoom_levels_and_compact_4x4_capacity() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    storage::init_workspace(
        dir.path(),
        "zoom-4x4",
        "Zoom levels and 4x4 compact capacity E2E for testuser@example.com",
    )
    .expect("init workspace");

    let mut short_names = Vec::new();
    for row in 0..4u16 {
        for col in 0..4u16 {
            let id = format!("c{row}{col}");
            let name = format!("C{row}{col}");
            let comp = scaffold_component(&id, &name, ComponentKind::Concept, GridPos { col, row });
            storage::save_component(dir.path(), &comp).expect("save grid component");
            short_names.push(name);
        }
    }

    let project = storage::load_project(dir.path()).expect("load project");
    let theme = default_theme().expect("load default theme");
    let mut app = App::new(dir.path().to_path_buf(), project, theme);

    assert_eq!(app.viewport.zoom, ZoomLevel::Compact);

    let canvas_rect = column_layout(Rect::new(0, 3, 140, 36))[1];
    let compact_buf = render_app(&mut app, 140, 40);
    let compact_canvas = rect_to_string(&compact_buf, canvas_rect);
    assert!(
        compact_canvas.contains("[Compact]"),
        "expected [Compact] in canvas title:\n{compact_canvas}"
    );
    for name in &short_names {
        assert!(
            compact_canvas.contains(name.as_str()),
            "expected card '{name}' inside 4x4 Compact canvas rect:\n{compact_canvas}"
        );
    }

    // Focus Canvas before zooming in via `+` -> Normal
    app.handle_key(key(KeyCode::Tab));
    assert_eq!(app.focus, FocusColumn::Canvas);
    app.handle_key(key(KeyCode::Char('+')));
    assert_eq!(app.viewport.zoom, ZoomLevel::Normal);
    let normal_canvas = rect_to_string(&render_app(&mut app, 140, 40), canvas_rect);
    assert!(
        normal_canvas.contains("[Normal]"),
        "expected [Normal] in canvas title:\n{normal_canvas}"
    );

    // Zoom in via `=` -> Expanded
    app.handle_key(key(KeyCode::Char('=')));
    assert_eq!(app.viewport.zoom, ZoomLevel::Expanded);
    let expanded_canvas = rect_to_string(&render_app(&mut app, 140, 40), canvas_rect);
    assert!(
        expanded_canvas.contains("[Expanded]"),
        "expected [Expanded] in canvas title:\n{expanded_canvas}"
    );

    // Return to List focus for linear selection of col-3 card `c03`, then back to Canvas
    app.handle_key(key(KeyCode::BackTab));
    assert_eq!(app.focus, FocusColumn::List);
    select_component_by_id(&mut app, "c03");
    let _ = render_app(&mut app, 140, 40);
    assert!(
        app.viewport.scroll_col > 0,
        "expected viewport.scroll_col > 0 after selecting col-3 card in Expanded zoom, got {}",
        app.viewport.scroll_col
    );

    // Focus Canvas and zoom out twice via `-` -> Compact
    app.handle_key(key(KeyCode::Tab));
    assert_eq!(app.focus, FocusColumn::Canvas);
    app.handle_key(key(KeyCode::Char('-')));
    app.handle_key(key(KeyCode::Char('-')));
    assert_eq!(app.viewport.zoom, ZoomLevel::Compact);
    let back_compact_buf = render_app(&mut app, 140, 40);
    let back_compact_canvas = rect_to_string(&back_compact_buf, canvas_rect);
    assert!(
        back_compact_canvas.contains("[Compact]"),
        "expected [Compact] after zooming back out:\n{back_compact_canvas}"
    );
    assert_eq!(
        app.viewport.scroll_col, 0,
        "expected zoom-out to Compact to pull viewport.scroll_col back to 0"
    );
    for name in ["C00", "C01", "C02", "C03"] {
        assert!(
            back_compact_canvas.contains(name),
            "expected row-0 card '{name}' visible in Compact canvas rect after zoom-out:\n{back_compact_canvas}"
        );
    }

    // Inspect bottom footer row (y = 39) for underlined hotkey cells and absence of legacy brackets
    let footer_row = rect_to_string(&back_compact_buf, Rect::new(0, 39, 140, 1));
    assert!(
        !footer_row.contains("[v] Edit MD"),
        "legacy '[v] Edit MD' bracketed hint should not appear in footer: {footer_row}"
    );
    let underlined_cells = (0..140u16)
        .filter(|&x| {
            back_compact_buf[(x, 39)]
                .modifier
                .contains(Modifier::UNDERLINED)
        })
        .count();
    assert!(
        underlined_cells > 0,
        "expected underlined mnemonic hotkey cells in bottom footer row (y = 39)"
    );
}

#[test]
fn e2e_top_center_default_placement_and_grid_expansion_persists() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    storage::init_workspace(
        dir.path(),
        "top-center-e2e",
        "Top-center default placement E2E for testuser@example.com",
    )
    .expect("init workspace");

    let mut cfg = storage::load_project(dir.path())
        .expect("load initial project")
        .config;
    cfg.grid = GridConfig { cols: 1, rows: 1 };
    storage::save_project_config(dir.path(), &cfg).expect("save 1x1 grid config");

    let project = storage::load_project(dir.path()).expect("load 1x1 project");
    assert_eq!(project.config.grid, GridConfig { cols: 1, rows: 1 });
    let theme = default_theme().expect("load default theme");
    let mut app = App::new(dir.path().to_path_buf(), project, theme);

    // Render once at 140x40 so last_canvas_capacity is populated
    let _ = render_app(&mut app, 140, 40);

    // Drive `n` to create top-level component `core_hub` beyond the saved 1x1 grid bounds
    app.handle_key(key(KeyCode::Char('n')));
    type_text(&mut app, "core_hub");
    app.handle_key(key(KeyCode::Tab));
    type_text(&mut app, "Core Hub");
    app.handle_key(key(KeyCode::Enter));
    assert!(app.modal.is_none());

    let core_hub = app
        .project
        .component("core_hub")
        .expect("core_hub created in app state");
    assert_eq!(core_hub.position.row, 0);
    assert!(
        core_hub.position.col > 0,
        "expected top-center placement with col > 0, got {:?}",
        core_hub.position
    );
    assert!(
        app.project.config.grid.cols > 1 || app.project.config.grid.rows > 1,
        "expected saved 1x1 grid to expand after creating core_hub at {:?}, got {:?}",
        core_hub.position,
        app.project.config.grid
    );
    assert!(
        app.project.config.grid.cols > core_hub.position.col,
        "expected grid.cols ({}) > core_hub.position.col ({})",
        app.project.config.grid.cols,
        core_hub.position.col
    );

    let reloaded = storage::load_project(dir.path()).expect("reload project from disk");
    let persisted = reloaded
        .component("core_hub")
        .expect("core_hub persisted on disk");
    assert_eq!(persisted.position, core_hub.position);
    assert_eq!(reloaded.config.grid, app.project.config.grid);
    assert!(
        reloaded.config.grid.cols > 1 || reloaded.config.grid.rows > 1,
        "expected expanded grid dimensions persisted on disk, got {:?}",
        reloaded.config.grid
    );
}

#[test]
fn e2e_vertical_scroll_and_minimum_4x4_compact_canvas() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    storage::init_workspace(
        dir.path(),
        "zoom-vert-4x4",
        "Vertical zoom scroll and 114x26 4x4 Compact capacity E2E for testuser@example.com",
    )
    .expect("init workspace");

    let mut short_names = Vec::new();
    for row in 0..4u16 {
        for col in 0..4u16 {
            let id = format!("c{row}{col}");
            let name = format!("C{row}{col}");
            let comp = scaffold_component(&id, &name, ComponentKind::Concept, GridPos { col, row });
            storage::save_component(dir.path(), &comp).expect("save grid component");
            short_names.push(name);
        }
    }

    let project = storage::load_project(dir.path()).expect("load project");
    let theme = default_theme().expect("load default theme");
    let mut app = App::new(dir.path().to_path_buf(), project, theme);

    assert_eq!(app.viewport.zoom, ZoomLevel::Compact);

    let wide_canvas_rect = column_layout(Rect::new(0, 3, 140, 36))[1];
    assert!(
        wide_canvas_rect.width * 100 / 140 >= 60,
        "expected canvas width >= 60% of 140 cols, got {}",
        wide_canvas_rect.width
    );

    // Render at minimum 114x26 terminal in Compact zoom and verify all 16 cards fit
    let min_canvas_rect = column_layout(Rect::new(0, 3, 114, 22))[1];
    let min_compact_buf = render_app(&mut app, 114, 26);
    let min_compact_canvas = rect_to_string(&min_compact_buf, min_canvas_rect);
    for name in &short_names {
        assert!(
            min_compact_canvas.contains(name.as_str()),
            "expected card '{name}' inside 114x26 Compact canvas rect:\n{min_compact_canvas}"
        );
    }

    // Focus Canvas and zoom in via `+` and `=` -> Expanded
    app.handle_key(key(KeyCode::Tab));
    assert_eq!(app.focus, FocusColumn::Canvas);
    app.handle_key(key(KeyCode::Char('+')));
    assert_eq!(app.viewport.zoom, ZoomLevel::Normal);
    app.handle_key(key(KeyCode::Char('=')));
    assert_eq!(app.viewport.zoom, ZoomLevel::Expanded);

    // Return to List focus for linear selection of row-3 card `c30` and render at 140x40
    app.handle_key(key(KeyCode::BackTab));
    assert_eq!(app.focus, FocusColumn::List);
    select_component_by_id(&mut app, "c30");
    let _ = render_app(&mut app, 140, 40);
    assert!(
        app.viewport.scroll_row > 0,
        "expected viewport.scroll_row > 0 after selecting row-3 card in Expanded zoom, got {}",
        app.viewport.scroll_row
    );

    // Focus Canvas and zoom out twice via `-` -> Compact and verify vertical scroll pullback
    app.handle_key(key(KeyCode::Tab));
    assert_eq!(app.focus, FocusColumn::Canvas);
    app.handle_key(key(KeyCode::Char('-')));
    app.handle_key(key(KeyCode::Char('-')));
    assert_eq!(app.viewport.zoom, ZoomLevel::Compact);

    let back_compact_buf = render_app(&mut app, 140, 40);
    let back_compact_canvas = rect_to_string(&back_compact_buf, wide_canvas_rect);
    assert_eq!(
        app.viewport.scroll_row, 0,
        "expected zoom-out to Compact to pull viewport.scroll_row back to 0"
    );
    for name in ["C00", "C10", "C20", "C30"] {
        assert!(
            back_compact_canvas.contains(name),
            "expected column-0 card '{name}' visible in Compact canvas rect after zoom-out:\n{back_compact_canvas}"
        );
    }
}

#[test]
fn e2e_help_modal_connect_direction_and_edit_edge_preview() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    storage::init_workspace(
        dir.path(),
        "rktb-e2e",
        "Help modal, connect direction, and edit edge preview E2E for testuser@example.com",
    )
    .expect("init workspace");

    let frontend = scaffold_component(
        "frontend",
        "Frontend",
        ComponentKind::Interface,
        GridPos { col: 0, row: 0 },
    );
    let backend = scaffold_component(
        "backend",
        "Backend",
        ComponentKind::Logic,
        GridPos { col: 1, row: 0 },
    );
    storage::save_component(dir.path(), &frontend).expect("save frontend");
    storage::save_component(dir.path(), &backend).expect("save backend");

    let project = storage::load_project(dir.path()).expect("load project");
    let theme = default_theme().expect("load default theme");
    let mut app = App::new(dir.path().to_path_buf(), project, theme);

    // Press `?` to open Keyboard Help modal and verify at 80x24 and 140x40
    app.handle_key(key(KeyCode::Char('?')));
    for (width, height) in [(80, 24), (140, 40)] {
        let rendered = buffer_to_string(&render_app(&mut app, width, height));
        for expected in [
            "Keyboard Help",
            "Connect (A depends on B)",
            "Zoom in",
            "Zoom out",
            "[Esc/?/Enter/q] Close",
        ] {
            assert!(
                rendered.contains(expected),
                "expected '{expected}' in Help modal at {width}x{height}:\n{rendered}"
            );
        }
    }

    // Press `?` again to close Help modal
    app.handle_key(key(KeyCode::Char('?')));
    assert!(app.modal.is_none());

    // Select `frontend`, press `c`, and verify rendered header prompt direction
    select_component_by_id(&mut app, "frontend");
    app.handle_key(key(KeyCode::Char('c')));
    let connect_buf = render_app(&mut app, 140, 40);
    let header_text = rect_to_string(&connect_buf, Rect::new(0, 0, 140, 3));
    assert!(
        header_text.contains("Frontend depends on <target>"),
        "expected connect header prompt to clarify direction:\n{header_text}"
    );

    // Navigate via real key events to `backend` and press Enter to confirm connection
    select_component_by_id(&mut app, "backend");
    app.handle_key(key(KeyCode::Enter));

    // Reselect `frontend`, press `E` to open Edit Connection modal, and verify edge preview
    select_component_by_id(&mut app, "frontend");
    app.handle_key(key(KeyCode::Char('E')));
    let edit_edge_rendered = buffer_to_string(&render_app(&mut app, 140, 40));
    assert!(
        edit_edge_rendered.contains("Edit Connection"),
        "expected 'Edit Connection' modal title:\n{edit_edge_rendered}"
    );
    assert!(
        edit_edge_rendered.contains("Edge: frontend depends on backend"),
        "expected 'Edge: frontend depends on backend' in Edit Connection modal:\n{edit_edge_rendered}"
    );

    // Press Esc to close Edit Connection modal
    app.handle_key(key(KeyCode::Esc));
    assert!(app.modal.is_none());
}

#[test]
fn e2e_binary_cli_subprocess_lifecycle_and_errors() {
    let bin = env!("CARGO_BIN_EXE_rktb");

    // a) --help exits 0 with expected CLI name/usage on stdout
    let help_out = std::process::Command::new(bin)
        .arg("--help")
        .output()
        .expect("run rktb --help");
    assert!(
        help_out.status.success(),
        "expected --help exit 0, got {:?}, stderr: {}",
        help_out.status,
        String::from_utf8_lossy(&help_out.stderr)
    );
    let help_stdout = String::from_utf8_lossy(&help_out.stdout);
    assert!(
        help_stdout.contains("Usage:") && help_stdout.contains("rktb"),
        "expected Usage and rktb in --help stdout:\n{help_stdout}"
    );

    // a2) --version exits 0 with binary name and package version on stdout
    let version_out = std::process::Command::new(bin)
        .arg("--version")
        .output()
        .expect("run rktb --version");
    assert!(
        version_out.status.success(),
        "expected --version exit 0, got {:?}, stderr: {}",
        version_out.status,
        String::from_utf8_lossy(&version_out.stderr)
    );
    let version_stdout = String::from_utf8_lossy(&version_out.stdout);
    assert!(
        version_stdout.contains("rktb") && version_stdout.contains(env!("CARGO_PKG_VERSION")),
        "expected rktb and version {} in --version stdout:\n{version_stdout}",
        env!("CARGO_PKG_VERSION")
    );

    // b) init, audit --strict (non-zero on incomplete workspace), and export --format json
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    let init_out = std::process::Command::new(bin)
        .arg("--path")
        .arg(dir.path())
        .args([
            "init",
            "--name",
            "subprocess-e2e",
            "--description",
            "Subprocess plan for testuser@example.com",
        ])
        .output()
        .expect("run rktb init");
    assert!(
        init_out.status.success(),
        "expected init exit 0, got {:?}, stderr: {}",
        init_out.status,
        String::from_utf8_lossy(&init_out.stderr)
    );
    let init_stdout = String::from_utf8_lossy(&init_out.stdout);
    assert!(
        init_stdout.contains("subprocess-e2e"),
        "expected project name in init stdout:\n{init_stdout}"
    );

    let mut incomplete = scaffold_component(
        "gap_node",
        "Gap Node",
        ComponentKind::DataStream,
        GridPos { col: 0, row: 0 },
    );
    incomplete.features.clear();
    storage::save_component(dir.path(), &incomplete).expect("save incomplete component");

    let audit_out = std::process::Command::new(bin)
        .arg("--path")
        .arg(dir.path())
        .args(["audit", "--strict"])
        .output()
        .expect("run rktb audit --strict");
    assert!(
        !audit_out.status.success(),
        "expected non-zero exit code for audit --strict on incomplete workspace"
    );
    let audit_stdout = String::from_utf8_lossy(&audit_out.stdout);
    assert!(
        audit_stdout.contains("[ERROR]"),
        "expected [ERROR] finding in audit --strict stdout:\n{audit_stdout}"
    );

    let export_out = std::process::Command::new(bin)
        .arg("--path")
        .arg(dir.path())
        .args(["export", "--format", "json"])
        .output()
        .expect("run rktb export --format json");
    assert!(
        export_out.status.success(),
        "expected export --format json exit 0, got {:?}, stderr: {}",
        export_out.status,
        String::from_utf8_lossy(&export_out.stderr)
    );
    let export_stdout = String::from_utf8_lossy(&export_out.stdout);
    let parsed_json: serde_json::Value =
        serde_json::from_str(&export_stdout).expect("export stdout should be valid JSON");
    assert_eq!(parsed_json["config"]["name"], "subprocess-e2e");

    // c) Running audit on an uninitialized temp directory exits non-zero and prints error: on stderr
    let uninit_dir = tempfile::tempdir().expect("create uninitialized tempdir");
    let uninit_out = std::process::Command::new(bin)
        .arg("--path")
        .arg(uninit_dir.path())
        .arg("audit")
        .output()
        .expect("run rktb audit on uninitialized dir");
    assert!(
        !uninit_out.status.success(),
        "expected non-zero exit code for audit on uninitialized dir"
    );
    let uninit_stderr = String::from_utf8_lossy(&uninit_out.stderr);
    assert!(
        uninit_stderr.contains("error:"),
        "expected 'error:' on stderr for uninitialized audit:\n{uninit_stderr}"
    );

    // d) Launching rktb --path <missing_dir> with RKTB_POLL_INTERVAL_SECS=abc warns and exits non-zero
    let missing_dir = uninit_dir.path().join("does_not_exist");
    let poll_out = std::process::Command::new(bin)
        .arg("--path")
        .arg(&missing_dir)
        .env("RKTB_POLL_INTERVAL_SECS", "abc")
        .output()
        .expect("run rktb with invalid RKTB_POLL_INTERVAL_SECS");
    assert!(
        !poll_out.status.success(),
        "expected non-zero exit code for missing dir"
    );
    let poll_stderr = String::from_utf8_lossy(&poll_out.stderr);
    assert!(
        poll_stderr.contains("warning: ignoring invalid RKTB_POLL_INTERVAL_SECS"),
        "expected RKTB_POLL_INTERVAL_SECS warning on stderr:\n{poll_stderr}"
    );
    assert!(
        poll_stderr.contains("error:"),
        "expected 'error:' on stderr for missing dir:\n{poll_stderr}"
    );
}

#[test]
fn encode_powershell_utf16le_base64_handles_json_quotes() {
    assert_eq!(encode_powershell_utf16le_base64(""), "");
    assert_eq!(encode_powershell_utf16le_base64("A"), "QQA=");
    assert_eq!(encode_powershell_utf16le_base64("AB"), "QQBCAA==");
    assert_eq!(encode_powershell_utf16le_base64("ABC"), "QQBCAEMA");

    let script = r#"[Console]::Out.Write('{"external_id":"EXT-101"}')"#;
    assert_eq!(
        encode_powershell_utf16le_base64(script),
        "WwBDAG8AbgBzAG8AbABlAF0AOgA6AE8AdQB0AC4AVwByAGkAdABlACgAJwB7ACIAZQB4AHQAZQByAG4AYQBsAF8AaQBkACIAOgAiAEUAWABUAC0AMQAwADEAIgB9ACcAKQA="
    );
}

#[test]
fn e2e_cli_binary_all_subcommands_and_adapter_roundtrip() {
    let bin = env!("CARGO_BIN_EXE_rktb");
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    let adapters_path = dir.path().join("adapters.toml");

    // 1. init via compiled binary
    let init_out = std::process::Command::new(bin)
        .arg("--path")
        .arg(dir.path())
        .args([
            "init",
            "--name",
            "cli-full-e2e",
            "--description",
            "Full CLI subprocess test for testuser@example.com",
        ])
        .output()
        .expect("run rktb init");
    assert!(
        init_out.status.success(),
        "expected init exit 0, got {:?}, stderr: {}",
        init_out.status,
        String::from_utf8_lossy(&init_out.stderr)
    );
    let init_stdout = String::from_utf8_lossy(&init_out.stdout);
    assert!(
        init_stdout.contains("cli-full-e2e"),
        "expected project name in init stdout:\n{init_stdout}"
    );

    // 2. Save two scaffolded components (one with an unpushed feature, one gap) and configure active_adapters
    let mut view_box = scaffold_component(
        "view_box",
        "View Box",
        ComponentKind::UiView,
        GridPos { col: 0, row: 0 },
    );
    view_box.features.push(FeatureItem {
        id: "view_box_f1".to_string(),
        title: "Define layout and container bounds".to_string(),
        pushed: false,
        external_id: None,
    });
    view_box.relative_path = Some("src/view_box.rs".to_string());
    storage::save_component(dir.path(), &view_box).expect("save view_box");

    let mut data_stream = scaffold_component(
        "data_stream",
        "Data Stream",
        ComponentKind::DataStream,
        GridPos { col: 1, row: 0 },
    );
    data_stream.features.clear();
    data_stream.relative_path = Some("src/data_stream.rs".to_string());
    storage::save_component(dir.path(), &data_stream).expect("save data_stream");

    let mut project = storage::load_project(dir.path()).expect("load project");
    project.config.active_adapters = vec!["mock_tracker".to_string()];
    project.config.connections.push(Connection {
        from: "view_box".to_string(),
        to: "data_stream".to_string(),
        kind: EdgeKind::DataFlow,
        label: Some("telemetry".to_string()),
    });
    storage::save_project_config(dir.path(), &project.config).expect("save project config");

    // 3. Non-strict audit exits 0 even when [ERROR] findings exist
    let audit_non_strict = std::process::Command::new(bin)
        .arg("--path")
        .arg(dir.path())
        .arg("audit")
        .output()
        .expect("run rktb audit");
    assert_eq!(
        audit_non_strict.status.code(),
        Some(0),
        "expected non-strict audit exit 0, got {:?}, stderr: {}",
        audit_non_strict.status,
        String::from_utf8_lossy(&audit_non_strict.stderr)
    );
    let audit_non_strict_stdout = String::from_utf8_lossy(&audit_non_strict.stdout);
    assert!(
        audit_non_strict_stdout.contains("[ERROR]"),
        "expected [ERROR] in non-strict audit stdout:\n{audit_non_strict_stdout}"
    );

    // 4. Strict audit exits 1 when [ERROR] findings exist
    let audit_strict_before = std::process::Command::new(bin)
        .arg("--path")
        .arg(dir.path())
        .args(["audit", "--strict"])
        .output()
        .expect("run rktb audit --strict");
    assert_eq!(
        audit_strict_before.status.code(),
        Some(1),
        "expected audit --strict exit 1, got {:?}",
        audit_strict_before.status
    );
    let audit_strict_before_stdout = String::from_utf8_lossy(&audit_strict_before.stdout);
    assert!(
        audit_strict_before_stdout.contains("[ERROR]"),
        "expected [ERROR] in audit --strict stdout:\n{audit_strict_before_stdout}"
    );

    // 5. Export manifest, roadmap, and json formats via compiled binary
    let manifest_out = std::process::Command::new(bin)
        .arg("--path")
        .arg(dir.path())
        .args(["export", "--format", "manifest", "--component", "view_box"])
        .output()
        .expect("run rktb export --format manifest");
    assert!(
        manifest_out.status.success(),
        "expected export manifest exit 0, got {:?}, stderr: {}",
        manifest_out.status,
        String::from_utf8_lossy(&manifest_out.stderr)
    );
    let manifest_stdout = String::from_utf8_lossy(&manifest_out.stdout);
    assert!(
        manifest_stdout.contains("id = \"view_box\""),
        "expected id = \"view_box\" in manifest stdout:\n{manifest_stdout}"
    );

    let roadmap_out = std::process::Command::new(bin)
        .arg("--path")
        .arg(dir.path())
        .args(["export", "--format", "roadmap"])
        .output()
        .expect("run rktb export --format roadmap");
    assert!(
        roadmap_out.status.success(),
        "expected export roadmap exit 0, got {:?}, stderr: {}",
        roadmap_out.status,
        String::from_utf8_lossy(&roadmap_out.stderr)
    );
    let roadmap_stdout = String::from_utf8_lossy(&roadmap_out.stdout);
    assert!(
        roadmap_stdout.contains("# cli-full-e2e — Blueprint Roadmap"),
        "expected roadmap title in stdout:\n{roadmap_stdout}"
    );

    let json_out = std::process::Command::new(bin)
        .arg("--path")
        .arg(dir.path())
        .args(["export", "--format", "json"])
        .output()
        .expect("run rktb export --format json");
    assert!(
        json_out.status.success(),
        "expected export json exit 0, got {:?}, stderr: {}",
        json_out.status,
        String::from_utf8_lossy(&json_out.stderr)
    );
    let json_stdout = String::from_utf8_lossy(&json_out.stdout);
    let parsed_json: serde_json::Value =
        serde_json::from_str(&json_stdout).expect("export json stdout should be valid JSON");
    assert_eq!(parsed_json["config"]["name"], "cli-full-e2e");

    // 6. Write mock adapters.toml and run push -> pull via compiled binary
    let pull_json = r#"{"components":[{"component_id":"view_box","tasks":[{"external_id":"EXT-101","title":"Define layout and container bounds","status":"complete"}]},{"component_id":"data_stream","tasks":[{"external_id":"EXT-202","title":"Ingest telemetry from 192.0.2.10","status":"complete"}]}]}"#;
    write_mock_adapters_toml(&adapters_path, pull_json);

    let push_out = std::process::Command::new(bin)
        .arg("--path")
        .arg(dir.path())
        .arg("--adapters-file")
        .arg(&adapters_path)
        .args([
            "push",
            "--component",
            "view_box",
            "--adapter",
            "mock_tracker",
        ])
        .output()
        .expect("run rktb push");
    assert!(
        push_out.status.success(),
        "expected push exit 0, got {:?}, stderr: {}",
        push_out.status,
        String::from_utf8_lossy(&push_out.stderr)
    );

    let after_push = storage::load_project(dir.path()).expect("load project after push");
    let pushed_view_box = after_push.component("view_box").expect("view_box exists");
    assert!(pushed_view_box.features[0].pushed);
    assert_eq!(
        pushed_view_box.features[0].external_id.as_deref(),
        Some("EXT-101")
    );

    let pull_out = std::process::Command::new(bin)
        .arg("--path")
        .arg(dir.path())
        .arg("--adapters-file")
        .arg(&adapters_path)
        .args(["pull", "--adapter", "mock_tracker"])
        .output()
        .expect("run rktb pull");
    assert!(
        pull_out.status.success(),
        "expected pull exit 0, got {:?}, stderr: {}",
        pull_out.status,
        String::from_utf8_lossy(&pull_out.stderr)
    );

    let after_pull = storage::load_project(dir.path()).expect("load project after pull");
    let synced_view_box = after_pull.component("view_box").expect("view_box exists");
    assert_eq!(synced_view_box.external_tasks.len(), 1);
    assert_eq!(
        synced_view_box.external_tasks[0].status,
        TaskStatus::Complete
    );
    let synced_stream = after_pull
        .component("data_stream")
        .expect("data_stream exists");
    assert_eq!(synced_stream.external_tasks.len(), 1);
    assert_eq!(synced_stream.external_tasks[0].status, TaskStatus::Complete);

    // 7. Final strict audit exits 0 with "No audit findings."
    let audit_strict_after = std::process::Command::new(bin)
        .arg("--path")
        .arg(dir.path())
        .args(["audit", "--strict"])
        .output()
        .expect("run final rktb audit --strict");
    assert_eq!(
        audit_strict_after.status.code(),
        Some(0),
        "expected final audit --strict exit 0, got {:?}, stderr: {}",
        audit_strict_after.status,
        String::from_utf8_lossy(&audit_strict_after.stderr)
    );
    let audit_strict_after_stdout = String::from_utf8_lossy(&audit_strict_after.stdout);
    assert!(
        audit_strict_after_stdout.contains("No audit findings."),
        "expected 'No audit findings.' in final audit stdout:\n{audit_strict_after_stdout}"
    );
}

#[test]
fn e2e_cli_binary_error_and_invalid_flag_exit_codes() {
    let bin = env!("CARGO_BIN_EXE_rktb");
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    let adapters_path = dir.path().join("adapters.toml");

    storage::init_workspace(
        dir.path(),
        "cli-error-e2e",
        "Error matrix test for testuser@example.com",
    )
    .expect("init workspace");
    let core_svc = scaffold_component(
        "core_svc",
        "Core Service",
        ComponentKind::ServiceCore,
        GridPos { col: 0, row: 0 },
    );
    storage::save_component(dir.path(), &core_svc).expect("save core_svc");

    let mut project = storage::load_project(dir.path()).expect("load project");
    project.config.active_adapters = vec!["mock_tracker".to_string()];
    storage::save_project_config(dir.path(), &project.config).expect("save project config");

    write_mock_adapters_toml(&adapters_path, r#"{"components":[]}"#);

    let missing_adapters_path = dir.path().join("does_not_exist_adapters.toml");
    let adapters_arg = adapters_path.to_string_lossy().into_owned();
    let missing_adapters_arg = missing_adapters_path.to_string_lossy().into_owned();

    let cases: [(&str, Vec<&str>); 7] = [
        (
            "duplicate init on initialized workspace",
            vec!["init", "--name", "cli-error-e2e"],
        ),
        (
            "export manifest missing --component",
            vec!["export", "--format", "manifest"],
        ),
        (
            "export roadmap with disallowed --component",
            vec!["export", "--format", "roadmap", "--component", "core_svc"],
        ),
        (
            "export json with disallowed --component",
            vec!["export", "--format", "json", "--component", "core_svc"],
        ),
        (
            "export manifest with unknown component",
            vec![
                "export",
                "--format",
                "manifest",
                "--component",
                "missing_id",
            ],
        ),
        (
            "push with unknown adapter name",
            vec![
                "--adapters-file",
                &adapters_arg,
                "push",
                "--adapter",
                "no_such_adapter",
            ],
        ),
        (
            "pull with missing adapters file",
            vec!["--adapters-file", &missing_adapters_arg, "pull"],
        ),
    ];

    for (label, args) in cases {
        let output = std::process::Command::new(bin)
            .arg("--path")
            .arg(dir.path())
            .args(&args)
            .output()
            .unwrap_or_else(|err| panic!("failed to run case '{label}': {err}"));
        assert_eq!(
            output.status.code(),
            Some(1),
            "expected exit code 1 for runtime error case '{label}', got {:?}, stdout: {}",
            output.status,
            String::from_utf8_lossy(&output.stdout)
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("error:"),
            "expected 'error:' on stderr for case '{label}', got:\n{stderr}"
        );
    }
}

#[test]
fn e2e_cli_clap_parse_errors_exit_with_code_2() {
    let bin = env!("CARGO_BIN_EXE_rktb");
    let cases: [(&str, Vec<&str>); 3] = [
        ("unknown flag", vec!["--no-such-flag"]),
        ("invalid enum value", vec!["export", "--format", "invalid"]),
        (
            "missing required option",
            vec!["component", "add", "--name", "Missing Id"],
        ),
    ];

    for (label, args) in cases {
        let output = std::process::Command::new(bin)
            .args(&args)
            .output()
            .unwrap_or_else(|err| panic!("failed to run clap parse error case '{label}': {err}"));
        assert_eq!(
            output.status.code(),
            Some(2),
            "expected exit code 2 for clap parse error case '{label}', got {:?}, stdout: {}",
            output.status,
            String::from_utf8_lossy(&output.stdout)
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !stderr.trim().is_empty() && (stderr.contains("error:") || stderr.contains("Usage:")),
            "expected non-empty clap diagnostics on stderr for case '{label}', got:\n{stderr}"
        );
    }
}

#[test]
fn e2e_tui_focus_cycling_canvas_navigation_and_detail_scrolling() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    storage::init_workspace(
        dir.path(),
        "tui-nav-scroll",
        "Interactive TUI navigation and scrolling E2E for testuser@example.com",
    )
    .expect("init workspace");

    let mut origin = scaffold_component(
        "alpha_origin",
        "Alpha Origin",
        ComponentKind::Interface,
        GridPos { col: 0, row: 0 },
    );
    let mut long_body = String::from("# Alpha Origin Blueprint\n\nOwner: testuser@example.com\n\n");
    for idx in 1..=35 {
        long_body.push_str(&format!(
            "Line {idx:02}: Telemetry pipeline contract for testuser@example.com at 192.0.2.10 verifying long wrapped markdown rendering across narrow and wide terminals.\n"
        ));
    }
    origin.markdown_body = long_body;

    let east = scaffold_component(
        "beta_east",
        "Beta East",
        ComponentKind::Logic,
        GridPos { col: 1, row: 0 },
    );
    let south = scaffold_component(
        "gamma_south",
        "Gamma South",
        ComponentKind::Data,
        GridPos { col: 0, row: 1 },
    );
    storage::save_component(dir.path(), &origin).expect("save alpha_origin");
    storage::save_component(dir.path(), &east).expect("save beta_east");
    storage::save_component(dir.path(), &south).expect("save gamma_south");

    let project = storage::load_project(dir.path()).expect("load project");
    let theme = default_theme().expect("load default theme");
    let mut app = App::new(dir.path().to_path_buf(), project, theme);

    // 1. Focus cycling: Tab cycles List -> Canvas -> Detail -> List, BackTab reverses.
    assert_eq!(app.focus, FocusColumn::List);
    app.handle_key(key(KeyCode::Tab));
    assert_eq!(app.focus, FocusColumn::Canvas);
    app.handle_key(key(KeyCode::Tab));
    assert_eq!(app.focus, FocusColumn::Detail);
    app.handle_key(key(KeyCode::Tab));
    assert_eq!(app.focus, FocusColumn::List);

    app.handle_key(key(KeyCode::BackTab));
    assert_eq!(app.focus, FocusColumn::Detail);
    app.handle_key(key(KeyCode::BackTab));
    assert_eq!(app.focus, FocusColumn::Canvas);
    app.handle_key(key(KeyCode::BackTab));
    assert_eq!(app.focus, FocusColumn::List);

    // 2. Spatial canvas navigation from (0,0) -> (1,0) via 'l', then back to (0,0) via 'h' and to (0,1) via 'j'.
    select_component_by_id(&mut app, "alpha_origin");
    app.handle_key(key(KeyCode::Tab));
    assert_eq!(app.focus, FocusColumn::Canvas);

    app.handle_key(key(KeyCode::Char('l')));
    assert_eq!(
        app.selected_component().map(|c| c.id.as_str()),
        Some("beta_east")
    );

    app.handle_key(key(KeyCode::Char('h')));
    assert_eq!(
        app.selected_component().map(|c| c.id.as_str()),
        Some("alpha_origin")
    );

    app.handle_key(key(KeyCode::Char('j')));
    assert_eq!(
        app.selected_component().map(|c| c.id.as_str()),
        Some("gamma_south")
    );

    // 3. Detail scrolling at both narrow (80x24) and wide (120x36) terminal sizes.
    app.handle_key(key(KeyCode::BackTab));
    assert_eq!(app.focus, FocusColumn::List);
    select_component_by_id(&mut app, "alpha_origin");
    app.handle_key(key(KeyCode::Tab));
    app.handle_key(key(KeyCode::Tab));
    assert_eq!(app.focus, FocusColumn::Detail);
    assert_eq!(app.detail_scroll, 0);

    for (width, height) in [(80u16, 24u16), (120u16, 36u16)] {
        let initial_buf = render_app(&mut app, width, height);
        let body_area = Rect::new(0, 3, width, height.saturating_sub(4));
        let cols = column_layout(body_area);
        let detail_rect = cols[2];
        assert!(detail_rect.x + detail_rect.width <= width);
        assert!(detail_rect.y + detail_rect.height <= height);

        let initial_detail = rect_to_string(&initial_buf, detail_rect);
        assert!(
            initial_detail.contains("Alpha Origin"),
            "expected detail header in {width}x{height} detail column:\n{initial_detail}"
        );

        let before_scroll = app.detail_scroll;
        for _ in 0..6 {
            app.handle_key(key(KeyCode::Char('j')));
        }
        assert!(
            app.detail_scroll > before_scroll,
            "expected detail_scroll to increase at {width}x{height} (before={before_scroll}, after={})",
            app.detail_scroll
        );
        let scrolled_down = app.detail_scroll;
        let scrolled_buf = render_app(&mut app, width, height);
        let scrolled_detail = rect_to_string(&scrolled_buf, detail_rect);
        let canvas_text = rect_to_string(&scrolled_buf, cols[1]);
        assert_ne!(
            scrolled_detail, initial_detail,
            "expected scrolled detail view to differ at {width}x{height}"
        );
        assert!(
            !canvas_text.contains("Telemetry pipeline contract"),
            "detail markdown must not overflow into canvas column at {width}x{height}:\n{canvas_text}"
        );

        app.handle_key(key(KeyCode::Char('k')));
        assert!(
            app.detail_scroll < scrolled_down,
            "expected detail_scroll to decrease on 'k' at {width}x{height} (was {scrolled_down}, now {})",
            app.detail_scroll
        );
        let _ = render_app(&mut app, width, height);

        // Reset scroll to 0 before checking next terminal size.
        while app.detail_scroll > 0 {
            app.handle_key(key(KeyCode::Char('k')));
        }
    }
}

#[test]
fn e2e_tui_move_card_mode_persists_and_gaps_filter_toggles_visibility() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    storage::init_workspace(
        dir.path(),
        "tui-move-filter",
        "Move card and gaps filter E2E for testuser@example.com",
    )
    .expect("init workspace");

    let mut done_svc = scaffold_component(
        "done_svc",
        "Done Svc",
        ComponentKind::Logic,
        GridPos { col: 0, row: 0 },
    );
    done_svc.external_tasks.push(ExternalTaskRef {
        external_id: "TASK-100".to_string(),
        title: "Completed delivery".to_string(),
        status: TaskStatus::Complete,
    });

    let gap_svc = scaffold_component(
        "gap_svc",
        "Gap Svc",
        ComponentKind::Data,
        GridPos { col: 1, row: 0 },
    );

    storage::save_component(dir.path(), &done_svc).expect("save done_svc");
    storage::save_component(dir.path(), &gap_svc).expect("save gap_svc");

    // Start with a tight 2x1 grid so moving gap_svc to (2,1) also exercises grid expansion.
    let mut initial_project = storage::load_project(dir.path()).expect("load initial project");
    initial_project.config.grid = GridConfig { cols: 2, rows: 1 };
    storage::save_project_config(dir.path(), &initial_project.config)
        .expect("save tight grid config");

    let project = storage::load_project(dir.path()).expect("load project");
    let theme = default_theme().expect("load default theme");
    let mut app = App::new(dir.path().to_path_buf(), project, theme);

    // Render once at 120x36 so canvas capacity allows moving beyond the initial 2x1 grid.
    let _ = render_app(&mut app, 120, 36);

    // 1. Move card mode: move gap_svc from (1,0) -> (2,1), persist to disk, and exit via Esc.
    select_component_by_id(&mut app, "gap_svc");
    app.handle_key(key(KeyCode::Char('m')));
    assert_eq!(app.mode, InputMode::MoveCard);

    app.handle_key(key(KeyCode::Right));
    app.handle_key(key(KeyCode::Down));
    assert_eq!(
        app.project.component("gap_svc").map(|c| c.position),
        Some(GridPos { col: 2, row: 1 })
    );
    assert!(app.project.config.grid.cols >= 3);
    assert!(app.project.config.grid.rows >= 2);

    let persisted = storage::load_project(dir.path()).expect("reload after move");
    assert_eq!(
        persisted.component("gap_svc").map(|c| c.position),
        Some(GridPos { col: 2, row: 1 })
    );
    assert!(persisted.config.grid.cols >= 3);
    assert!(persisted.config.grid.rows >= 2);

    app.handle_key(key(KeyCode::Esc));
    assert_eq!(app.mode, InputMode::Navigate);

    // 2. Gaps-only filter: toggle on with 'f', verify done_svc hidden and gap_svc visible, then toggle off.
    let left_rect = column_layout(Rect::new(0, 3, 120, 32))[0];

    app.handle_key(key(KeyCode::Char('f')));
    assert_eq!(app.filter, ListFilter::GapsOnly);
    let filtered_ids: Vec<&str> = app
        .visible_component_indices()
        .into_iter()
        .filter_map(|idx| app.project.components.get(idx).map(|c| c.id.as_str()))
        .collect();
    assert_eq!(filtered_ids, vec!["gap_svc"]);

    let filtered_buf = render_app(&mut app, 120, 36);
    let filtered_list = rect_to_string(&filtered_buf, left_rect);
    assert!(
        filtered_list.contains("Gap Svc"),
        "expected Gap Svc in filtered left list:\n{filtered_list}"
    );
    assert!(
        !filtered_list.contains("Done Svc"),
        "expected Done Svc hidden in filtered left list:\n{filtered_list}"
    );

    app.handle_key(key(KeyCode::Char('f')));
    assert_eq!(app.filter, ListFilter::All);
    let restored_ids: Vec<&str> = app
        .visible_component_indices()
        .into_iter()
        .filter_map(|idx| app.project.components.get(idx).map(|c| c.id.as_str()))
        .collect();
    assert!(restored_ids.contains(&"done_svc"));
    assert!(restored_ids.contains(&"gap_svc"));

    let restored_buf = render_app(&mut app, 120, 36);
    let restored_list = rect_to_string(&restored_buf, left_rect);
    assert!(
        restored_list.contains("Done Svc"),
        "expected Done Svc restored in left list:\n{restored_list}"
    );
    assert!(
        restored_list.contains("Gap Svc"),
        "expected Gap Svc still in left list:\n{restored_list}"
    );
}

#[test]
fn e2e_tui_sync_key_triggers_and_graceful_quit() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    storage::init_workspace(
        dir.path(),
        "sync-e2e",
        "Sync triggers and quit E2E for testuser@example.com",
    )
    .expect("init workspace");

    let nav_core = scaffold_component(
        "nav_core",
        "Nav Core",
        ComponentKind::Logic,
        GridPos { col: 0, row: 0 },
    );
    storage::save_component(dir.path(), &nav_core).expect("save nav_core");

    let project = storage::load_project(dir.path()).expect("load project");
    let theme = default_theme().expect("load default theme");
    let mut app = App::new(dir.path().to_path_buf(), project, theme);

    // 1. 'r' triggers pull sync status and renders in header at 80x24.
    app.handle_key(key(KeyCode::Char('r')));
    assert!(
        app.status_message
            .contains("Syncing status from active adapters..."),
        "unexpected status after 'r': {}",
        app.status_message
    );
    let narrow_buf = render_app(&mut app, 80, 24);
    let narrow_header = rect_to_string(&narrow_buf, Rect::new(0, 0, 80, 3));
    assert!(
        narrow_header.contains("Syncing status"),
        "expected sync status in 80x24 header:\n{narrow_header}"
    );

    // 2. 'S' also triggers pull sync status.
    app.status_message.clear();
    app.handle_key(key(KeyCode::Char('S')));
    assert!(
        app.status_message
            .contains("Syncing status from active adapters..."),
        "unexpected status after 'S': {}",
        app.status_message
    );

    // 3. 'p' on selected component triggers push status.
    app.handle_key(key(KeyCode::Char('p')));
    assert!(
        app.status_message
            .contains("Pushing Nav Core to active adapters..."),
        "unexpected status after 'p': {}",
        app.status_message
    );

    // 4. 'q' in Navigate mode sets should_quit = true.
    assert!(!app.should_quit);
    app.handle_key(key(KeyCode::Char('q')));
    assert!(app.should_quit);

    // 5. Empty workspace: 'p' sets no-component status; '?' opens help modal; Ctrl+C quits even with modal open.
    let empty_dir = tempfile::tempdir().expect("create empty workspace tempdir");
    storage::init_workspace(
        empty_dir.path(),
        "empty-e2e",
        "Empty workspace E2E for testuser@example.com",
    )
    .expect("init empty workspace");
    let empty_project = storage::load_project(empty_dir.path()).expect("load empty project");
    let theme2 = default_theme().expect("load default theme");
    let mut empty_app = App::new(empty_dir.path().to_path_buf(), empty_project, theme2);

    empty_app.handle_key(key(KeyCode::Char('p')));
    assert_eq!(empty_app.status_message, "No component selected to push");

    empty_app.handle_key(key(KeyCode::Char('?')));
    assert_eq!(empty_app.mode, InputMode::Modal);
    assert!(empty_app.modal.is_some());
    assert!(!empty_app.should_quit);

    empty_app.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
    assert!(empty_app.should_quit);
}

#[test]
fn e2e_focus_aware_column_width_scaling_and_canvas_zoom() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    storage::init_workspace(
        dir.path(),
        "rktb-scale-e2e",
        "Focus-aware column scaling and canvas zoom E2E for testuser@example.com",
    )
    .expect("init workspace");

    let core = scaffold_component(
        "nav_core",
        "Nav Core",
        ComponentKind::Logic,
        GridPos { col: 0, row: 0 },
    );
    storage::save_component(dir.path(), &core).expect("save nav_core");

    let project = storage::load_project(dir.path()).expect("load project");
    let theme = default_theme().expect("load default theme");
    let mut app = App::new(dir.path().to_path_buf(), project, theme);

    let key = |code: KeyCode| KeyEvent::new(code, KeyModifiers::NONE);

    // 1. Baseline render at 120x30
    let body_120 = Rect::new(0, 3, 120, 26);
    let base_cols = column_layout_for(body_120, 0, 0);
    let base_buf = render_app(&mut app, 120, 30);
    assert_eq!(app.focus, FocusColumn::List);
    assert_eq!(app.viewport.zoom, ZoomLevel::Compact);
    assert_eq!(base_buf[(base_cols[0].right() - 1, 3)].symbol(), "┐");
    assert_eq!(base_buf[(base_cols[1].x, 3)].symbol(), "┌");
    assert!(
        rect_to_string(&base_buf, base_cols[1]).contains("[Compact]"),
        "expected [Compact] in baseline canvas"
    );

    // 2. Widen Components column while on List focus (+ / +); Snap Grid stays [Compact]
    app.handle_key(key(KeyCode::Char('+')));
    app.handle_key(key(KeyCode::Char('+')));
    assert_eq!(app.viewport.zoom, ZoomLevel::Compact);
    assert!(app.list_width_delta > 0);
    let list_cols = column_layout_for(body_120, app.list_width_delta, app.detail_width_delta);
    assert!(
        list_cols[0].width > base_cols[0].width,
        "expected Components column to widen from {} to > {}, got {}",
        base_cols[0].width,
        base_cols[0].width,
        list_cols[0].width
    );
    let list_buf = render_app(&mut app, 120, 30);
    assert_eq!(list_buf[(list_cols[0].right() - 1, 3)].symbol(), "┐");
    assert_eq!(list_buf[(list_cols[1].x, 3)].symbol(), "┌");
    assert!(
        rect_to_string(&list_buf, list_cols[1]).contains("[Compact]"),
        "expected Snap Grid to stay [Compact] when scaling Components column"
    );

    // 3. Tab to Canvas and press + -> [Compact] transitions to [Normal] without altering side column widths
    app.handle_key(key(KeyCode::Tab));
    assert_eq!(app.focus, FocusColumn::Canvas);
    let saved_list_delta = app.list_width_delta;
    let saved_detail_delta = app.detail_width_delta;
    app.handle_key(key(KeyCode::Char('+')));
    assert_eq!(app.viewport.zoom, ZoomLevel::Normal);
    assert_eq!(app.list_width_delta, saved_list_delta);
    assert_eq!(app.detail_width_delta, saved_detail_delta);
    let canvas_buf = render_app(&mut app, 120, 30);
    assert_eq!(canvas_buf[(list_cols[0].right() - 1, 3)].symbol(), "┐");
    assert_eq!(canvas_buf[(list_cols[2].x, 3)].symbol(), "┌");
    assert!(
        rect_to_string(&canvas_buf, list_cols[1]).contains("[Normal]"),
        "expected Snap Grid to transition to [Normal] on Canvas +"
    );

    // 4. Tab to Detail, widen (+ / +) then narrow (-), verifying its rendered border moves accordingly
    app.handle_key(key(KeyCode::Tab));
    assert_eq!(app.focus, FocusColumn::Detail);
    app.handle_key(key(KeyCode::Char('+')));
    app.handle_key(key(KeyCode::Char('+')));
    assert_eq!(app.viewport.zoom, ZoomLevel::Normal);
    let wide_detail_cols =
        column_layout_for(body_120, app.list_width_delta, app.detail_width_delta);
    assert!(
        wide_detail_cols[2].width > list_cols[2].width,
        "expected Detail column to widen from {}, got {}",
        list_cols[2].width,
        wide_detail_cols[2].width
    );
    assert!(wide_detail_cols[2].x < list_cols[2].x);
    let wide_detail_buf = render_app(&mut app, 120, 30);
    assert_eq!(wide_detail_buf[(wide_detail_cols[2].x, 3)].symbol(), "┌");
    assert_eq!(
        wide_detail_buf[(wide_detail_cols[1].right() - 1, 3)].symbol(),
        "┐"
    );
    assert!(
        rect_to_string(&wide_detail_buf, wide_detail_cols[2]).contains("Component Details"),
        "expected Component Details title in widened Detail column"
    );

    app.handle_key(key(KeyCode::Char('-')));
    let narrow_detail_cols =
        column_layout_for(body_120, app.list_width_delta, app.detail_width_delta);
    assert!(
        narrow_detail_cols[2].width < wide_detail_cols[2].width,
        "expected Detail column to narrow from {}, got {}",
        wide_detail_cols[2].width,
        narrow_detail_cols[2].width
    );
    assert!(narrow_detail_cols[2].x > wide_detail_cols[2].x);
    let narrow_detail_buf = render_app(&mut app, 120, 30);
    assert_eq!(
        narrow_detail_buf[(narrow_detail_cols[2].x, 3)].symbol(),
        "┌"
    );

    // 5. Re-render at 60x24 to prove safe canvas-protected clamping on terminal shrink
    let body_60 = Rect::new(0, 3, 60, 20);
    let shrunk_cols = column_layout_for(body_60, app.list_width_delta, app.detail_width_delta);
    assert!(
        shrunk_cols[1].width >= 20,
        "expected canvas width >= MIN_CANVAS_WIDTH (20) at 60x24, got {}",
        shrunk_cols[1].width
    );
    assert_eq!(
        shrunk_cols[0].width + shrunk_cols[1].width + shrunk_cols[2].width,
        60
    );
    let shrunk_buf = render_app(&mut app, 60, 24);
    assert_eq!(shrunk_buf[(shrunk_cols[1].x, 3)].symbol(), "┌");
    assert_eq!(shrunk_buf[(shrunk_cols[2].x, 3)].symbol(), "┌");
}

#[test]
fn e2e_column_scaling_contention_post_shrink_and_status_parity() {
    let dir = tempfile::tempdir().expect("create workspace tempdir");
    storage::init_workspace(
        dir.path(),
        "rktb-contention-e2e",
        "Column scaling contention and post-shrink E2E for testuser@example.com",
    )
    .expect("init workspace");

    let core = scaffold_component(
        "nav_core",
        "Nav Core",
        ComponentKind::Logic,
        GridPos { col: 0, row: 0 },
    );
    storage::save_component(dir.path(), &core).expect("save nav_core");

    let key = |code: KeyCode| KeyEvent::new(code, KeyModifiers::NONE);
    let render_and_verify = |app: &mut App, w: u16, h: u16, expected_prefix: Option<&str>| {
        let buf = render_app(app, w, h);
        let body = Rect::new(0, 3, w, h - 4);
        let top_y = body.y;
        let side_y = body.y + 1;
        let cols = column_layout_for(body, app.list_width_delta, app.detail_width_delta);

        assert_eq!(cols[0].width + cols[1].width + cols[2].width, w);
        assert!(
            cols[1].width >= 20,
            "expected Snap Grid width >= 20 at {w}x{h}, got {}",
            cols[1].width
        );
        assert_eq!(buf[(cols[0].x, top_y)].symbol(), "┌");
        assert_eq!(buf[(cols[0].right() - 1, top_y)].symbol(), "┐");
        assert_eq!(buf[(cols[1].x, top_y)].symbol(), "┌");
        assert_eq!(buf[(cols[1].right() - 1, top_y)].symbol(), "┐");
        assert_eq!(buf[(cols[2].x, top_y)].symbol(), "┌");
        assert_eq!(buf[(cols[2].right() - 1, top_y)].symbol(), "┐");
        assert_eq!(buf[(cols[0].right() - 1, side_y)].symbol(), "│");
        assert_eq!(buf[(cols[2].x, side_y)].symbol(), "│");

        if let Some(prefix) = expected_prefix {
            let expected_w = if prefix == "Components" {
                cols[0].width
            } else {
                cols[2].width
            };
            assert_eq!(
                app.status_message,
                format!("{prefix} width: {expected_w} cols"),
                "status_message mismatch at {w}x{h}"
            );
        }
        cols
    };

    // 1. 80x24 contention: widen Components (List) to max, Tab to Detail, press '+' repeatedly
    let project = storage::load_project(dir.path()).expect("load project");
    let theme = default_theme().expect("load default theme");
    let mut app = App::new(dir.path().to_path_buf(), project, theme);

    render_and_verify(&mut app, 80, 24, None);
    assert_eq!(app.focus, FocusColumn::List);

    for _ in 0..8 {
        app.handle_key(key(KeyCode::Char('+')));
        render_and_verify(&mut app, 80, 24, Some("Components"));
    }
    let max_list_cols = render_and_verify(&mut app, 80, 24, Some("Components"));
    assert_eq!(
        [
            max_list_cols[0].width,
            max_list_cols[1].width,
            max_list_cols[2].width
        ],
        [40, 20, 20]
    );

    app.handle_key(key(KeyCode::Tab));
    app.handle_key(key(KeyCode::Tab));
    assert_eq!(app.focus, FocusColumn::Detail);

    let mut prev_detail = max_list_cols[2].width;
    for _ in 0..6 {
        app.handle_key(key(KeyCode::Char('+')));
        let cols = render_and_verify(&mut app, 80, 24, Some("Details"));
        assert!(
            cols[2].width >= prev_detail,
            "expected Detail width {} >= previous {}",
            cols[2].width,
            prev_detail
        );
        prev_detail = cols[2].width;
    }
    assert_eq!(prev_detail, 40);

    // 2. 140x36 -> 60x24 post-shrink: widen both List and Detail to max, shrink, then '+' and '-' on List
    let project2 = storage::load_project(dir.path()).expect("load project");
    let theme2 = default_theme().expect("load default theme");
    let mut resize_app = App::new(dir.path().to_path_buf(), project2, theme2);

    render_and_verify(&mut resize_app, 140, 36, None);
    for _ in 0..12 {
        resize_app.handle_key(key(KeyCode::Char('+')));
        render_and_verify(&mut resize_app, 140, 36, Some("Components"));
    }
    resize_app.handle_key(key(KeyCode::Tab));
    resize_app.handle_key(key(KeyCode::Tab));
    assert_eq!(resize_app.focus, FocusColumn::Detail);
    for _ in 0..12 {
        resize_app.handle_key(key(KeyCode::Char('+')));
        render_and_verify(&mut resize_app, 140, 36, Some("Details"));
    }
    resize_app.handle_key(key(KeyCode::Tab));
    assert_eq!(resize_app.focus, FocusColumn::List);

    let pre_shrink_cols = render_and_verify(&mut resize_app, 60, 24, None);
    assert_eq!(resize_app.last_body_width, Some(60));

    resize_app.handle_key(key(KeyCode::Char('+')));
    let after_plus_cols = render_and_verify(&mut resize_app, 60, 24, Some("Components"));
    assert!(
        after_plus_cols[0].width >= pre_shrink_cols[0].width,
        "expected post-shrink '+' List width {} >= {}",
        after_plus_cols[0].width,
        pre_shrink_cols[0].width
    );

    resize_app.handle_key(key(KeyCode::Char('-')));
    let after_minus_cols = render_and_verify(&mut resize_app, 60, 24, Some("Components"));
    assert_eq!(
        after_minus_cols[0].width,
        after_plus_cols[0].width - 4,
        "expected List width to shrink by 4 from {}, got {}",
        after_plus_cols[0].width,
        after_minus_cols[0].width
    );
    assert_eq!(
        after_minus_cols[2].width, after_plus_cols[2].width,
        "expected Detail width to remain unchanged at {}, got {}",
        after_plus_cols[2].width, after_minus_cols[2].width
    );
    assert!(
        after_minus_cols[1].width > after_plus_cols[1].width,
        "expected Snap Grid width to expand from {}, got {}",
        after_plus_cols[1].width,
        after_minus_cols[1].width
    );
}

#[test]
fn e2e_cli_component_connect_crud_and_audit_fail_on_warnings() {
    let bin = env!("CARGO_BIN_EXE_rktb");
    let dir = tempfile::tempdir().expect("create workspace tempdir");

    let run_rktb = |args: &[&str]| {
        std::process::Command::new(bin)
            .arg("--path")
            .arg(dir.path())
            .args(args)
            .output()
            .expect("run rktb command")
    };

    // 1. Initialize workspace
    let init_out = run_rktb(&[
        "init",
        "--name",
        "rktb-crud-e2e",
        "--description",
        "CLI CRUD E2E",
    ]);
    assert!(
        init_out.status.success(),
        "expected init exit 0, stderr: {}",
        String::from_utf8_lossy(&init_out.stderr)
    );

    // 2. Add core and worker (omitting --col/--row to verify automatic non-overlapping coordinates)
    let add_core = run_rktb(&[
        "component",
        "add",
        "--id",
        "core",
        "--name",
        "Core Service",
        "--kind",
        "logic",
        "--feature",
        "Core logic",
    ]);
    assert!(
        add_core.status.success(),
        "expected component add core exit 0, stderr: {}",
        String::from_utf8_lossy(&add_core.stderr)
    );

    let add_worker = run_rktb(&[
        "component",
        "add",
        "--id",
        "worker",
        "--name",
        "Worker",
        "--kind",
        "logic",
        "--parent",
        "core",
        "--feature",
        "Run jobs",
    ]);
    assert!(
        add_worker.status.success(),
        "expected component add worker exit 0, stderr: {}",
        String::from_utf8_lossy(&add_worker.stderr)
    );

    let proj_after_add = storage::load_project(dir.path()).expect("load project after add");
    let core_comp = proj_after_add
        .components
        .iter()
        .find(|c| c.id == "core")
        .expect("core component");
    let worker_comp = proj_after_add
        .components
        .iter()
        .find(|c| c.id == "worker")
        .expect("worker component");
    assert_ne!(
        core_comp.position, worker_comp.position,
        "expected automatic non-overlapping grid coordinates for core and worker"
    );
    assert_eq!(worker_comp.parent_id.as_deref(), Some("core"));

    // 3. audit --strict passes (only UnpushedFeatures [WARN]); audit --fail-on-warnings exits 1
    let audit_strict = run_rktb(&["audit", "--strict"]);
    assert!(
        audit_strict.status.success(),
        "expected audit --strict exit 0 with only warnings, stdout: {}, stderr: {}",
        String::from_utf8_lossy(&audit_strict.stdout),
        String::from_utf8_lossy(&audit_strict.stderr)
    );

    let audit_warn = run_rktb(&["audit", "--fail-on-warnings"]);
    assert_eq!(
        audit_warn.status.code(),
        Some(1),
        "expected audit --fail-on-warnings exit 1, stdout: {}, stderr: {}",
        String::from_utf8_lossy(&audit_warn.stdout),
        String::from_utf8_lossy(&audit_warn.stderr)
    );
    let audit_warn_stdout = String::from_utf8_lossy(&audit_warn.stdout);
    assert!(
        audit_warn_stdout.contains("[WARN]"),
        "expected [WARN] in audit --fail-on-warnings stdout:\n{audit_warn_stdout}"
    );

    // 4. Add ui, reparent worker to ui, connect ui->core (invokes) and core->worker (contains)
    let add_ui = run_rktb(&[
        "component",
        "add",
        "--id",
        "ui",
        "--name",
        "UI",
        "--kind",
        "interface",
        "--feature",
        "Render",
    ]);
    assert!(
        add_ui.status.success(),
        "expected component add ui exit 0, stderr: {}",
        String::from_utf8_lossy(&add_ui.stderr)
    );

    let edit_worker = run_rktb(&["component", "edit", "worker", "--parent", "ui"]);
    assert!(
        edit_worker.status.success(),
        "expected component edit worker exit 0, stderr: {}",
        String::from_utf8_lossy(&edit_worker.stderr)
    );

    let connect_invokes = run_rktb(&[
        "connect", "add", "--from", "ui", "--to", "core", "--kind", "invokes", "--label", "calls",
    ]);
    assert!(
        connect_invokes.status.success(),
        "expected connect add invokes exit 0, stderr: {}",
        String::from_utf8_lossy(&connect_invokes.stderr)
    );

    let connect_contains = run_rktb(&[
        "connect", "add", "--from", "core", "--to", "worker", "--kind", "contains",
    ]);
    assert!(
        connect_contains.status.success(),
        "expected connect add contains exit 0, stderr: {}",
        String::from_utf8_lossy(&connect_contains.stderr)
    );

    let proj_after_connect =
        storage::load_project(dir.path()).expect("load project after connect add");
    let worker_reparented = proj_after_connect
        .components
        .iter()
        .find(|c| c.id == "worker")
        .expect("worker component");
    assert_eq!(worker_reparented.parent_id.as_deref(), Some("core"));

    let audit_after_connect = run_rktb(&["audit", "--strict"]);
    assert!(
        audit_after_connect.status.success(),
        "expected audit --strict exit 0 after connect sync, stdout: {}, stderr: {}",
        String::from_utf8_lossy(&audit_after_connect.stdout),
        String::from_utf8_lossy(&audit_after_connect.stderr)
    );

    // 5. Corrupt hierarchy on disk (parent_id = Some("ui") without Contains edge) -> audit --strict fails; repair via connect add
    let mut drifted = scaffold_component(
        "drifted",
        "Drifted Child",
        ComponentKind::Logic,
        GridPos { col: 3, row: 0 },
    );
    drifted.parent_id = Some("ui".to_string());
    drifted.features.push(FeatureItem {
        id: "drifted_f1".to_string(),
        title: "Handle drifted work".to_string(),
        pushed: false,
        external_id: None,
    });
    storage::save_component(dir.path(), &drifted).expect("save drifted component");

    let audit_drift = run_rktb(&["audit", "--strict"]);
    assert_eq!(
        audit_drift.status.code(),
        Some(1),
        "expected audit --strict exit 1 on HierarchyDrift, stdout: {}",
        String::from_utf8_lossy(&audit_drift.stdout)
    );
    let audit_drift_stdout = String::from_utf8_lossy(&audit_drift.stdout);
    assert!(
        audit_drift_stdout.contains("[ERROR]"),
        "expected [ERROR] in audit --strict stdout on HierarchyDrift:\n{audit_drift_stdout}"
    );

    let repair_connect = run_rktb(&[
        "connect", "add", "--from", "ui", "--to", "drifted", "--kind", "contains",
    ]);
    assert!(
        repair_connect.status.success(),
        "expected repair connect add exit 0, stderr: {}",
        String::from_utf8_lossy(&repair_connect.stderr)
    );

    let audit_repaired = run_rktb(&["audit", "--strict"]);
    assert!(
        audit_repaired.status.success(),
        "expected audit --strict exit 0 after repair, stdout: {}, stderr: {}",
        String::from_utf8_lossy(&audit_repaired.stdout),
        String::from_utf8_lossy(&audit_repaired.stderr)
    );

    // 6. Remove invokes connection and remove core component -> worker detached, core files removed, audit --strict passes
    let remove_invokes = run_rktb(&[
        "connect", "remove", "--from", "ui", "--to", "core", "--kind", "invokes",
    ]);
    assert!(
        remove_invokes.status.success(),
        "expected connect remove exit 0, stderr: {}",
        String::from_utf8_lossy(&remove_invokes.stderr)
    );

    let remove_core = run_rktb(&["component", "remove", "core"]);
    assert!(
        remove_core.status.success(),
        "expected component remove core exit 0, stderr: {}",
        String::from_utf8_lossy(&remove_core.stderr)
    );

    assert!(
        !dir.path().join(".rocket/components/core.toml").exists(),
        "expected core.toml to be removed"
    );
    assert!(
        !dir.path().join(".rocket/components/core.md").exists(),
        "expected core.md to be removed"
    );

    let proj_final = storage::load_project(dir.path()).expect("load final project");
    let worker_final = proj_final
        .components
        .iter()
        .find(|c| c.id == "worker")
        .expect("worker component");
    assert_eq!(worker_final.parent_id, None);

    let audit_final = run_rktb(&["audit", "--strict"]);
    assert!(
        audit_final.status.success(),
        "expected final audit --strict exit 0, stdout: {}, stderr: {}",
        String::from_utf8_lossy(&audit_final.stdout),
        String::from_utf8_lossy(&audit_final.stderr)
    );
}
