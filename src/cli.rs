use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::adapter;
use crate::archetype;
use crate::audit::{self, FindingSeverity};
use crate::error::{RbError, RbResult};
use crate::export;
use crate::model::{
    Component, ComponentKind, Connection, EdgeKind, FeatureItem, GridConfig, GridPos, ProjectConfig,
};
use crate::storage;

#[derive(Debug, clap::Parser)]
#[command(
    name = "rktb",
    version,
    about = "Rocket Bench — retro-futuristic architecture planning TUI & CLI"
)]
pub struct Cli {
    #[arg(long, global = true, default_value = ".")]
    pub path: PathBuf,
    #[arg(long, global = true)]
    pub adapters_file: Option<PathBuf>,
    #[arg(long, global = true, default_value_t = false)]
    pub auto_pull: bool,
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum ExportKind {
    Manifest,
    Roadmap,
    Json,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
#[value(rename_all = "snake_case")]
pub enum ComponentKindArg {
    Concept,
    Interface,
    Logic,
    Data,
    Integration,
    UiView,
    DataStream,
    ServiceCore,
    CliTool,
    Storage,
    Custom,
}

impl From<ComponentKindArg> for ComponentKind {
    fn from(value: ComponentKindArg) -> Self {
        match value {
            ComponentKindArg::Concept => ComponentKind::Concept,
            ComponentKindArg::Interface => ComponentKind::Interface,
            ComponentKindArg::Logic => ComponentKind::Logic,
            ComponentKindArg::Data => ComponentKind::Data,
            ComponentKindArg::Integration => ComponentKind::Integration,
            ComponentKindArg::UiView => ComponentKind::UiView,
            ComponentKindArg::DataStream => ComponentKind::DataStream,
            ComponentKindArg::ServiceCore => ComponentKind::ServiceCore,
            ComponentKindArg::CliTool => ComponentKind::CliTool,
            ComponentKindArg::Storage => ComponentKind::Storage,
            ComponentKindArg::Custom => ComponentKind::Custom,
        }
    }
}

#[derive(Debug, clap::Subcommand)]
pub enum ComponentCommand {
    Add {
        #[arg(long)]
        id: String,
        #[arg(long)]
        name: String,
        #[arg(long, value_enum, default_value_t = ComponentKindArg::Concept)]
        kind: ComponentKindArg,
        #[arg(long)]
        parent: Option<String>,
        #[arg(long)]
        description: Option<String>,
        #[arg(long)]
        relative_path: Option<String>,
        #[arg(long)]
        col: Option<u16>,
        #[arg(long)]
        row: Option<u16>,
        #[arg(long)]
        tag: Vec<String>,
        #[arg(long)]
        tech: Vec<String>,
        #[arg(long)]
        file: Vec<String>,
        #[arg(long)]
        feature: Vec<String>,
    },
    Edit {
        id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long, value_enum)]
        kind: Option<ComponentKindArg>,
        #[arg(long, conflicts_with = "clear_parent")]
        parent: Option<String>,
        #[arg(long, conflicts_with = "parent")]
        clear_parent: bool,
        #[arg(long)]
        description: Option<String>,
        #[arg(long, conflicts_with = "clear_relative_path")]
        relative_path: Option<String>,
        #[arg(long, conflicts_with = "relative_path")]
        clear_relative_path: bool,
        #[arg(long)]
        col: Option<u16>,
        #[arg(long)]
        row: Option<u16>,
        #[arg(long)]
        add_feature: Vec<String>,
    },
    Remove {
        id: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
#[value(rename_all = "snake_case")]
pub enum EdgeKindArg {
    DependsOn,
    DataFlow,
    Renders,
    Invokes,
    Contains,
    Custom,
}

impl From<EdgeKindArg> for EdgeKind {
    fn from(value: EdgeKindArg) -> Self {
        match value {
            EdgeKindArg::DependsOn => EdgeKind::DependsOn,
            EdgeKindArg::DataFlow => EdgeKind::DataFlow,
            EdgeKindArg::Renders => EdgeKind::Renders,
            EdgeKindArg::Invokes => EdgeKind::Invokes,
            EdgeKindArg::Contains => EdgeKind::Contains,
            EdgeKindArg::Custom => EdgeKind::Custom,
        }
    }
}

#[derive(Debug, clap::Subcommand)]
pub enum ConnectCommand {
    Add {
        #[arg(long)]
        from: String,
        #[arg(long)]
        to: String,
        #[arg(long, value_enum, default_value_t = EdgeKindArg::DependsOn)]
        kind: EdgeKindArg,
        #[arg(long)]
        label: Option<String>,
    },
    Remove {
        #[arg(long)]
        from: String,
        #[arg(long)]
        to: String,
        #[arg(long, value_enum)]
        kind: Option<EdgeKindArg>,
    },
}

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    Init {
        #[arg(long)]
        name: String,
        #[arg(long, default_value = "")]
        description: String,
    },
    Audit {
        #[arg(long)]
        strict: bool,
        #[arg(long)]
        fail_on_warnings: bool,
    },
    Export {
        #[arg(long, value_enum)]
        format: ExportKind,
        #[arg(long)]
        component: Option<String>,
    },
    Push {
        #[arg(long)]
        component: Option<String>,
        #[arg(long)]
        adapter: Option<String>,
    },
    Pull {
        #[arg(long)]
        adapter: Option<String>,
    },
    Component {
        #[command(subcommand)]
        action: ComponentCommand,
    },
    Connect {
        #[command(subcommand)]
        action: ConnectCommand,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliOutput {
    pub stdout: String,
    pub exit_code: i32,
}

pub fn default_adapters_path_from_home(home: Option<&std::ffi::OsStr>) -> Option<PathBuf> {
    home.filter(|h| !h.is_empty())
        .map(|h| PathBuf::from(h).join(".config/rocket-bench/adapters.toml"))
}

pub fn default_adapters_path() -> Option<PathBuf> {
    default_adapters_path_from_home(std::env::var_os("HOME").as_deref())
}

pub fn execute_command(root: &Path, adapters_path: &Path, command: Command) -> RbResult<CliOutput> {
    match command {
        Command::Init { name, description } => {
            storage::init_workspace(root, &name, &description)?;
            Ok(CliOutput {
                stdout: format!(
                    "Initialized Rocket Bench workspace '{name}' in {}\n",
                    root.display()
                ),
                exit_code: 0,
            })
        }
        Command::Audit {
            strict,
            fail_on_warnings,
        } => {
            let project = storage::load_project(root)?;
            let findings = audit::audit_project(&project);

            let stdout = if findings.is_empty() {
                "No audit findings.\n".to_string()
            } else {
                let mut out = String::new();
                for finding in &findings {
                    let prefix = match finding.severity {
                        FindingSeverity::Error => "[ERROR]",
                        FindingSeverity::Warning => "[WARN]",
                    };
                    let _ = writeln!(out, "{prefix} {}", finding.message);
                }
                out
            };

            let has_error = findings
                .iter()
                .any(|finding| finding.severity == FindingSeverity::Error);
            let exit_code = if fail_on_warnings {
                i32::from(!findings.is_empty())
            } else if strict && has_error {
                1
            } else {
                0
            };

            Ok(CliOutput { stdout, exit_code })
        }
        Command::Export { format, component } => {
            let project = storage::load_project(root)?;
            let stdout = match format {
                ExportKind::Manifest => {
                    let id = component.ok_or_else(|| {
                        RbError::InvalidArgument(
                            "export --format manifest requires --component <id>".into(),
                        )
                    })?;
                    export::export_component_manifest_toml(&project, &id)?
                }
                ExportKind::Roadmap => {
                    if component.is_some() {
                        return Err(RbError::InvalidArgument(
                            "export --component is only supported with --format manifest".into(),
                        ));
                    }
                    export::export_roadmap_markdown(&project)
                }
                ExportKind::Json => {
                    if component.is_some() {
                        return Err(RbError::InvalidArgument(
                            "export --component is only supported with --format manifest".into(),
                        ));
                    }
                    export::export_project_json(&project)?
                }
            };

            Ok(CliOutput {
                stdout,
                exit_code: 0,
            })
        }
        Command::Push { component, adapter } => {
            let mut project = storage::load_project(root)?;
            let target_ids: Vec<String> = match component {
                Some(id) => vec![id],
                None => project.components.iter().map(|c| c.id.clone()).collect(),
            };

            let report = adapter::sync_push_project(
                &mut project,
                root,
                adapters_path,
                &target_ids,
                adapter.as_deref(),
            )?;

            let mut stdout = format!(
                "Pushed {} component(s) and {} feature(s) across {} adapter(s).\n",
                report.components_pushed, report.features_pushed, report.adapters_count
            );
            if let Some(details) = report.format_responses() {
                stdout.push_str("Adapter responses: ");
                stdout.push_str(&details);
                stdout.push('\n');
            }

            Ok(CliOutput {
                stdout,
                exit_code: 0,
            })
        }
        Command::Pull { adapter } => {
            let mut project = storage::load_project(root)?;
            let report =
                adapter::sync_pull_project(&mut project, root, adapters_path, adapter.as_deref())?;

            Ok(CliOutput {
                stdout: format!(
                    "Pulled status from {} adapter(s): {} component(s) updated, {} task(s) synced, {} feature(s) linked.\n",
                    report.adapters_count,
                    report.components_updated,
                    report.tasks_synced,
                    report.features_linked
                ),
                exit_code: 0,
            })
        }
        Command::Component { action } => execute_component_command(root, action),
        Command::Connect { action } => execute_connect_command(root, action),
    }
}

fn next_feature_id(comp: &Component) -> String {
    let mut n: usize = comp.features.len() + 1;
    loop {
        let candidate = format!("{}_f{n}", comp.id);
        if !comp.features.iter().any(|f| f.id == candidate) {
            return candidate;
        }
        n += 1;
    }
}

fn append_features(comp: &mut Component, titles: Vec<String>) -> RbResult<()> {
    for raw_title in titles {
        let title = raw_title.trim();
        if title.is_empty() {
            return Err(RbError::InvalidArgument(
                "feature title must not be blank".into(),
            ));
        }
        let next_id = next_feature_id(comp);
        comp.features.push(FeatureItem {
            id: next_id,
            title: title.to_string(),
            pushed: false,
            external_id: None,
        });
    }
    Ok(())
}

fn resolve_add_grid_pos(
    grid: &mut GridConfig,
    occupied: &HashSet<GridPos>,
    explicit_pos: Option<GridPos>,
    parent_pos: Option<GridPos>,
) -> RbResult<GridPos> {
    if let Some(pos) = explicit_pos {
        if occupied.contains(&pos) {
            return Err(RbError::Validation(format!(
                "grid position ({}, {}) is already occupied",
                pos.col, pos.row
            )));
        }
        let min_cols = pos
            .col
            .checked_add(1)
            .ok_or_else(|| RbError::Validation("grid column limit reached".into()))?;
        let min_rows = pos
            .row
            .checked_add(1)
            .ok_or_else(|| RbError::Validation("grid row limit reached".into()))?;
        grid.cols = grid.cols.max(min_cols);
        grid.rows = grid.rows.max(min_rows);
        return Ok(pos);
    }

    grid.cols = grid.cols.max(1);

    if let Some(p_pos) = parent_pos {
        let mut best: Option<(u32, u16, u16)> = None;
        for r in 0..grid.rows {
            for c in 0..grid.cols {
                let cand = GridPos { col: c, row: r };
                if !occupied.contains(&cand) {
                    let dist = u32::from(c.abs_diff(p_pos.col)) + u32::from(r.abs_diff(p_pos.row));
                    let key = (dist, r, c);
                    if best.is_none_or(|b| key < b) {
                        best = Some(key);
                    }
                }
            }
        }
        if let Some((_, row, col)) = best {
            return Ok(GridPos { col, row });
        }
        loop {
            let old_rows = grid.rows;
            grid.rows = old_rows
                .checked_add(1)
                .ok_or_else(|| RbError::Validation("grid row limit reached".into()))?;
            let mut best_col: Option<(u16, u16)> = None;
            for c in 0..grid.cols {
                let cand = GridPos {
                    col: c,
                    row: old_rows,
                };
                if !occupied.contains(&cand) {
                    let key = (c.abs_diff(p_pos.col), c);
                    if best_col.is_none_or(|b| key < b) {
                        best_col = Some(key);
                    }
                }
            }
            if let Some((_, col)) = best_col {
                return Ok(GridPos { col, row: old_rows });
            }
        }
    }

    for r in 0..grid.rows {
        for c in 0..grid.cols {
            let cand = GridPos { col: c, row: r };
            if !occupied.contains(&cand) {
                return Ok(cand);
            }
        }
    }

    loop {
        let old_rows = grid.rows;
        grid.rows = old_rows
            .checked_add(1)
            .ok_or_else(|| RbError::Validation("grid row limit reached".into()))?;
        for c in 0..grid.cols {
            let cand = GridPos {
                col: c,
                row: old_rows,
            };
            if !occupied.contains(&cand) {
                return Ok(cand);
            }
        }
    }
}

fn persist_component_add<FSaveComp, FSaveCfg, FDelComp>(
    root: &Path,
    comp: &Component,
    candidate_config: &ProjectConfig,
    config_changed: bool,
    mut save_component: FSaveComp,
    mut save_project_config: FSaveCfg,
    mut delete_component: FDelComp,
) -> RbResult<()>
where
    FSaveComp: FnMut(&Path, &Component) -> RbResult<()>,
    FSaveCfg: FnMut(&Path, &ProjectConfig) -> RbResult<()>,
    FDelComp: FnMut(&Path, &str) -> RbResult<()>,
{
    save_component(root, comp)?;
    if config_changed {
        if let Err(err) = save_project_config(root, candidate_config) {
            if let Err(rb_err) = delete_component(root, &comp.id) {
                return Err(RbError::Io {
                    path: root
                        .join(".rocket")
                        .join("components")
                        .join(format!("{}.toml", comp.id)),
                    source: std::io::Error::other(format!(
                        "failed to save project config after adding component {}: {err} (rollback failed: {rb_err})",
                        comp.id
                    )),
                });
            }
            return Err(err);
        }
    }
    Ok(())
}

fn persist_component_edit<FSaveComp, FSaveCfg>(
    root: &Path,
    previous: &Component,
    candidate: &Component,
    candidate_config: &ProjectConfig,
    config_changed: bool,
    mut save_component: FSaveComp,
    mut save_project_config: FSaveCfg,
) -> RbResult<()>
where
    FSaveComp: FnMut(&Path, &Component) -> RbResult<()>,
    FSaveCfg: FnMut(&Path, &ProjectConfig) -> RbResult<()>,
{
    save_component(root, candidate)?;
    if config_changed {
        if let Err(err) = save_project_config(root, candidate_config) {
            if let Err(rb_err) = save_component(root, previous) {
                return Err(RbError::Io {
                    path: root
                        .join(".rocket")
                        .join("components")
                        .join(format!("{}.toml", previous.id)),
                    source: std::io::Error::other(format!(
                        "failed to save project config after editing component {}: {err} (rollback failed: {rb_err})",
                        previous.id
                    )),
                });
            }
            return Err(err);
        }
    }
    Ok(())
}

fn persist_component_remove<FSaveComp, FSaveCfg, FDelComp>(
    root: &Path,
    id: &str,
    detached_children: &[(Component, Component)],
    config_update: Option<(&ProjectConfig, &ProjectConfig)>,
    mut save_component: FSaveComp,
    mut save_project_config: FSaveCfg,
    mut delete_component: FDelComp,
) -> RbResult<()>
where
    FSaveComp: FnMut(&Path, &Component) -> RbResult<()>,
    FSaveCfg: FnMut(&Path, &ProjectConfig) -> RbResult<()>,
    FDelComp: FnMut(&Path, &str) -> RbResult<()>,
{
    let mut written_children: Vec<usize> = Vec::new();
    for (idx, (_, detached)) in detached_children.iter().enumerate() {
        if let Err(err) = save_component(root, detached) {
            let mut rollback_errs = Vec::new();
            for prev_idx in written_children.into_iter().rev() {
                let previous = &detached_children[prev_idx].0;
                if let Err(rb_err) = save_component(root, previous) {
                    rollback_errs.push(format!("restore {}: {rb_err}", previous.id));
                }
            }
            if !rollback_errs.is_empty() {
                return Err(RbError::Io {
                    path: root.join(".rocket").join("components"),
                    source: std::io::Error::other(format!(
                        "failed to detach child component {}: {err} (rollback failed: {})",
                        detached.id,
                        rollback_errs.join("; ")
                    )),
                });
            }
            return Err(err);
        }
        written_children.push(idx);
    }

    if let Some((_, candidate_config)) = config_update {
        if let Err(err) = save_project_config(root, candidate_config) {
            let mut rollback_errs = Vec::new();
            for prev_idx in written_children.into_iter().rev() {
                let previous = &detached_children[prev_idx].0;
                if let Err(rb_err) = save_component(root, previous) {
                    rollback_errs.push(format!("restore {}: {rb_err}", previous.id));
                }
            }
            if !rollback_errs.is_empty() {
                return Err(RbError::Io {
                    path: root.join(".rocket").join("project.toml"),
                    source: std::io::Error::other(format!(
                        "failed to save project config while removing component {id}: {err} (rollback failed: {})",
                        rollback_errs.join("; ")
                    )),
                });
            }
            return Err(err);
        }
    }

    if let Err(err) = delete_component(root, id) {
        let mut rollback_errs = Vec::new();
        if let Some((original_config, _)) = config_update {
            if let Err(rb_err) = save_project_config(root, original_config) {
                rollback_errs.push(format!("restore config: {rb_err}"));
            }
        }
        for prev_idx in written_children.into_iter().rev() {
            let previous = &detached_children[prev_idx].0;
            if let Err(rb_err) = save_component(root, previous) {
                rollback_errs.push(format!("restore {}: {rb_err}", previous.id));
            }
        }
        if !rollback_errs.is_empty() {
            return Err(RbError::Io {
                path: root
                    .join(".rocket")
                    .join("components")
                    .join(format!("{id}.toml")),
                source: std::io::Error::other(format!(
                    "failed to delete component {id}: {err} (rollback failed: {})",
                    rollback_errs.join("; ")
                )),
            });
        }
        return Err(err);
    }

    Ok(())
}

fn execute_component_command(root: &Path, action: ComponentCommand) -> RbResult<CliOutput> {
    match action {
        ComponentCommand::Add {
            id,
            name,
            kind,
            parent,
            description,
            relative_path,
            col,
            row,
            tag,
            tech,
            file,
            feature,
        } => {
            storage::validate_component_id(&id)?;
            let trimmed_name = name.trim();
            if trimmed_name.is_empty() {
                return Err(RbError::InvalidArgument(
                    "component name must not be blank".into(),
                ));
            }

            let explicit_pos = match (col, row) {
                (Some(c), Some(r)) => Some(GridPos { col: c, row: r }),
                (None, None) => None,
                _ => {
                    return Err(RbError::InvalidArgument(
                        "--col and --row must be provided together".into(),
                    ));
                }
            };

            let project = storage::load_project(root)?;
            if project.component(&id).is_some() {
                return Err(RbError::AlreadyExists(format!("component '{id}'")));
            }

            let parent_pos = if let Some(ref pid) = parent {
                if pid == &id {
                    return Err(RbError::Validation(format!(
                        "component '{id}' cannot be its own parent"
                    )));
                }
                let p = project
                    .component(pid)
                    .ok_or_else(|| RbError::NotFound(format!("parent component '{pid}'")))?;
                Some(p.position)
            } else {
                None
            };

            let occupied: HashSet<GridPos> =
                project.components.iter().map(|c| c.position).collect();
            let mut candidate_config = project.config.clone();
            let pos = resolve_add_grid_pos(
                &mut candidate_config.grid,
                &occupied,
                explicit_pos,
                parent_pos,
            )?;

            let mut comp = if let Some(ref pid) = parent {
                let mut seen_contains = false;
                candidate_config.connections.retain(|c| {
                    if c.kind == EdgeKind::Contains && c.to == id {
                        if c.from == *pid && !seen_contains {
                            seen_contains = true;
                            true
                        } else {
                            false
                        }
                    } else {
                        true
                    }
                });
                if !seen_contains {
                    candidate_config.connections.push(Connection {
                        from: pid.clone(),
                        to: id.clone(),
                        kind: EdgeKind::Contains,
                        label: None,
                    });
                }
                archetype::scaffold_sub_component(&id, trimmed_name, kind.into(), pos, pid)
            } else {
                candidate_config
                    .connections
                    .retain(|c| !(c.kind == EdgeKind::Contains && c.to == id));
                archetype::scaffold_component(&id, trimmed_name, kind.into(), pos)
            };

            if let Some(desc) = description {
                comp.description = desc;
            }
            if let Some(rel) = relative_path {
                let trimmed = rel.trim();
                comp.relative_path = (!trimmed.is_empty()).then(|| trimmed.to_string());
            }
            let cleaned_tags: Vec<String> = tag
                .into_iter()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            if !cleaned_tags.is_empty() {
                comp.tags = cleaned_tags;
            }
            comp.tech_stack = tech
                .into_iter()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            comp.files = file
                .into_iter()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            append_features(&mut comp, feature)?;

            let config_changed = candidate_config != project.config;
            persist_component_add(
                root,
                &comp,
                &candidate_config,
                config_changed,
                storage::save_component,
                storage::save_project_config,
                storage::delete_component,
            )?;

            Ok(CliOutput {
                stdout: format!(
                    "Added component '{}' at ({}, {}).\n",
                    comp.id, comp.position.col, comp.position.row
                ),
                exit_code: 0,
            })
        }
        ComponentCommand::Edit {
            id,
            name,
            kind,
            parent,
            clear_parent,
            description,
            relative_path,
            clear_relative_path,
            col,
            row,
            add_feature,
        } => {
            storage::validate_component_id(&id)?;
            if parent.is_some() && clear_parent {
                return Err(RbError::InvalidArgument(
                    "--parent and --clear-parent cannot be used together".into(),
                ));
            }
            if relative_path.is_some() && clear_relative_path {
                return Err(RbError::InvalidArgument(
                    "--relative-path and --clear-relative-path cannot be used together".into(),
                ));
            }

            let project = storage::load_project(root)?;
            let existing = project
                .component(&id)
                .ok_or_else(|| RbError::NotFound(format!("component '{id}'")))?;
            let previous = existing.clone();
            let mut candidate = existing.clone();
            let mut candidate_config = project.config.clone();

            if let Some(raw_name) = name {
                let trimmed = raw_name.trim();
                if trimmed.is_empty() {
                    return Err(RbError::InvalidArgument(
                        "component name must not be blank".into(),
                    ));
                }
                candidate.name = trimmed.to_string();
            }

            match (col, row) {
                (Some(c), Some(r)) => {
                    let pos = GridPos { col: c, row: r };
                    let occupied_by_other = project
                        .components
                        .iter()
                        .any(|other| other.id != id && other.position == pos);
                    if occupied_by_other {
                        return Err(RbError::Validation(format!(
                            "grid position ({c}, {r}) is already occupied"
                        )));
                    }
                    let min_cols = c
                        .checked_add(1)
                        .ok_or_else(|| RbError::Validation("grid column limit reached".into()))?;
                    let min_rows = r
                        .checked_add(1)
                        .ok_or_else(|| RbError::Validation("grid row limit reached".into()))?;
                    candidate_config.grid.cols = candidate_config.grid.cols.max(min_cols);
                    candidate_config.grid.rows = candidate_config.grid.rows.max(min_rows);
                    candidate.position = pos;
                }
                (None, None) => {}
                _ => {
                    return Err(RbError::InvalidArgument(
                        "--col and --row must be provided together".into(),
                    ));
                }
            }

            append_features(&mut candidate, add_feature)?;

            if let Some(new_pid) = parent {
                if new_pid == id {
                    return Err(RbError::Validation(format!(
                        "component '{id}' cannot be its own parent"
                    )));
                }
                if project.component(&new_pid).is_none() {
                    return Err(RbError::NotFound(format!("parent component '{new_pid}'")));
                }

                let mut cursor: Option<&str> = Some(new_pid.as_str());
                let mut visited = HashSet::new();
                while let Some(curr_id) = cursor {
                    if curr_id == id {
                        return Err(RbError::Validation(format!(
                            "reparenting '{id}' under '{new_pid}' would create a parent cycle"
                        )));
                    }
                    if !visited.insert(curr_id) {
                        break;
                    }
                    cursor = project
                        .component(curr_id)
                        .and_then(|c| c.parent_id.as_deref());
                }

                candidate_config
                    .connections
                    .retain(|c| !(c.kind == EdgeKind::Contains && c.to == id && c.from != new_pid));
                let has_contains = candidate_config
                    .connections
                    .iter()
                    .any(|c| c.kind == EdgeKind::Contains && c.from == new_pid && c.to == id);
                if !has_contains {
                    candidate_config.connections.push(Connection {
                        from: new_pid.clone(),
                        to: id.clone(),
                        kind: EdgeKind::Contains,
                        label: None,
                    });
                }
                candidate.parent_id = Some(new_pid);
            } else if clear_parent {
                candidate_config
                    .connections
                    .retain(|c| !(c.kind == EdgeKind::Contains && c.to == id));
                candidate.parent_id = None;
            }

            if let Some(k) = kind {
                candidate.kind = k.into();
            }
            if let Some(desc) = description {
                candidate.description = desc;
            }
            if clear_relative_path {
                candidate.relative_path = None;
            } else if let Some(rel) = relative_path {
                let trimmed = rel.trim();
                candidate.relative_path = (!trimmed.is_empty()).then(|| trimmed.to_string());
            }

            let config_changed = candidate_config != project.config;
            persist_component_edit(
                root,
                &previous,
                &candidate,
                &candidate_config,
                config_changed,
                storage::save_component,
                storage::save_project_config,
            )?;

            Ok(CliOutput {
                stdout: format!("Updated component '{}'.\n", candidate.id),
                exit_code: 0,
            })
        }
        ComponentCommand::Remove { id } => {
            storage::validate_component_id(&id)?;
            let project = storage::load_project(root)?;
            if project.component(&id).is_none() {
                return Err(RbError::NotFound(format!("component '{id}'")));
            }

            let detached_children: Vec<(Component, Component)> = project
                .components
                .iter()
                .filter(|c| c.id != id && c.parent_id.as_deref() == Some(id.as_str()))
                .map(|c| {
                    let previous = c.clone();
                    let mut detached = previous.clone();
                    detached.parent_id = None;
                    (previous, detached)
                })
                .collect();

            let mut candidate_config = project.config.clone();
            candidate_config
                .connections
                .retain(|c| c.from != id && c.to != id);
            let config_changed = candidate_config != project.config;
            let config_update = config_changed.then_some((&project.config, &candidate_config));

            persist_component_remove(
                root,
                &id,
                &detached_children,
                config_update,
                storage::save_component,
                storage::save_project_config,
                storage::delete_component,
            )?;

            Ok(CliOutput {
                stdout: format!("Removed component '{id}'.\n"),
                exit_code: 0,
            })
        }
    }
}

fn execute_connect_command(root: &Path, action: ConnectCommand) -> RbResult<CliOutput> {
    match action {
        ConnectCommand::Add {
            from,
            to,
            kind,
            label,
        } => {
            storage::validate_component_id(&from)?;
            storage::validate_component_id(&to)?;

            if from == to {
                return Err(RbError::Validation(format!(
                    "component '{from}' cannot connect to itself"
                )));
            }

            let project = storage::load_project(root)?;
            if project.component(&from).is_none() {
                return Err(RbError::NotFound(format!("component '{from}'")));
            }
            let to_comp = project
                .component(&to)
                .ok_or_else(|| RbError::NotFound(format!("component '{to}'")))?;

            let edge_kind: EdgeKind = kind.into();
            if project
                .config
                .connections
                .iter()
                .any(|c| c.from == from && c.to == to && c.kind == edge_kind)
            {
                return Err(RbError::AlreadyExists(format!(
                    "connection {from} -> {to} ({edge_kind:?})"
                )));
            }

            let normalized_label = label.and_then(|raw| {
                let trimmed = raw.trim();
                (!trimmed.is_empty()).then(|| trimmed.to_string())
            });

            let mut candidate_config = project.config.clone();

            if edge_kind == EdgeKind::Contains {
                let mut cursor: Option<&str> = Some(from.as_str());
                let mut visited = HashSet::new();
                while let Some(curr_id) = cursor {
                    if curr_id == to {
                        return Err(RbError::Validation(format!(
                            "adding Contains connection {from} -> {to} would create a parent cycle"
                        )));
                    }
                    if !visited.insert(curr_id) {
                        break;
                    }
                    cursor = project
                        .component(curr_id)
                        .and_then(|c| c.parent_id.as_deref());
                }

                candidate_config
                    .connections
                    .retain(|c| !(c.kind == EdgeKind::Contains && c.to == to && c.from != from));
                candidate_config.connections.push(Connection {
                    from: from.clone(),
                    to: to.clone(),
                    kind: EdgeKind::Contains,
                    label: normalized_label,
                });

                let mut updated_to = to_comp.clone();
                updated_to.parent_id = Some(from.clone());

                storage::save_project_config(root, &candidate_config)?;
                if let Err(err) = storage::save_component(root, &updated_to) {
                    if let Err(rollback_err) = storage::save_project_config(root, &project.config) {
                        return Err(RbError::Io {
                            path: root.join(".rocket").join("project.toml"),
                            source: std::io::Error::other(format!(
                                "failed to save component {to}: {err} (rollback failed: {rollback_err})"
                            )),
                        });
                    }
                    return Err(err);
                }
            } else {
                candidate_config.connections.push(Connection {
                    from: from.clone(),
                    to: to.clone(),
                    kind: edge_kind,
                    label: normalized_label,
                });
                storage::save_project_config(root, &candidate_config)?;
            }

            Ok(CliOutput {
                stdout: format!("Added connection {from} -> {to}.\n"),
                exit_code: 0,
            })
        }
        ConnectCommand::Remove { from, to, kind } => {
            storage::validate_component_id(&from)?;
            storage::validate_component_id(&to)?;

            let project = storage::load_project(root)?;
            let filter_kind: Option<EdgeKind> = kind.map(Into::into);
            let mut candidate_config = project.config.clone();
            let mut removed_count: usize = 0;
            let mut removed_contains = false;

            candidate_config.connections.retain(|c| {
                let matches =
                    c.from == from && c.to == to && filter_kind.is_none_or(|k| c.kind == k);
                if matches {
                    removed_count += 1;
                    if c.kind == EdgeKind::Contains {
                        removed_contains = true;
                    }
                    false
                } else {
                    true
                }
            });

            if removed_count == 0 {
                return Err(RbError::NotFound(format!("connection {from} -> {to}")));
            }

            let updated_to = if removed_contains {
                project.component(&to).and_then(|c| {
                    if c.parent_id.as_deref() == Some(from.as_str()) {
                        let mut updated = c.clone();
                        updated.parent_id = None;
                        Some(updated)
                    } else {
                        None
                    }
                })
            } else {
                None
            };

            storage::save_project_config(root, &candidate_config)?;
            if let Some(ref updated_comp) = updated_to {
                if let Err(err) = storage::save_component(root, updated_comp) {
                    if let Err(rollback_err) = storage::save_project_config(root, &project.config) {
                        return Err(RbError::Io {
                            path: root.join(".rocket").join("project.toml"),
                            source: std::io::Error::other(format!(
                                "failed to save component {to}: {err} (rollback failed: {rollback_err})"
                            )),
                        });
                    }
                    return Err(err);
                }
            }

            Ok(CliOutput {
                stdout: format!("Removed {removed_count} connection(s) {from} -> {to}.\n"),
                exit_code: 0,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archetype::scaffold_component;
    use crate::model::{Component, ComponentKind, FeatureItem, GridPos};

    #[test]
    fn cli_init_and_export_roadmap() {
        let dir = tempfile::tempdir().expect("create tempdir");
        let adapters = dir.path().join("adapters.toml");

        let init_out = execute_command(
            dir.path(),
            &adapters,
            Command::Init {
                name: "apollo".into(),
                description: "Plan".into(),
            },
        )
        .expect("init workspace");
        assert_eq!(init_out.exit_code, 0);
        assert!(init_out
            .stdout
            .contains("Initialized Rocket Bench workspace 'apollo'"));

        let mut hud = scaffold_component("hud", "HUD", ComponentKind::UiView, GridPos::default());
        hud.features.push(FeatureItem {
            id: "hud_f1".to_string(),
            title: "Render status header".to_string(),
            pushed: false,
            external_id: None,
        });
        storage::save_component(dir.path(), &hud).expect("save hud component");

        let out = execute_command(
            dir.path(),
            &adapters,
            Command::Export {
                format: ExportKind::Roadmap,
                component: None,
            },
        )
        .expect("export roadmap");
        assert_eq!(out.exit_code, 0);
        assert!(out.stdout.contains("# apollo — Blueprint Roadmap"));
        assert!(out.stdout.contains("hud_f1"));
    }

    #[test]
    fn cli_audit_strict_exits_nonzero_on_gap() {
        let dir = tempfile::tempdir().expect("create tempdir");
        let adapters = dir.path().join("adapters.toml");

        execute_command(
            dir.path(),
            &adapters,
            Command::Init {
                name: "apollo".into(),
                description: "Plan".into(),
            },
        )
        .expect("init workspace");

        let view_box = Component {
            id: "view_box".to_string(),
            name: "View Box".to_string(),
            kind: ComponentKind::UiView,
            parent_id: None,
            description: String::new(),
            relative_path: None,
            position: GridPos::default(),
            tags: Vec::new(),
            tech_stack: Vec::new(),
            files: Vec::new(),
            flags: Vec::new(),
            features: Vec::new(),
            external_tasks: Vec::new(),
            markdown_body: String::new(),
        };
        storage::save_component(dir.path(), &view_box).expect("save view_box");

        let out = execute_command(
            dir.path(),
            &adapters,
            Command::Audit {
                strict: true,
                fail_on_warnings: false,
            },
        )
        .expect("audit workspace");
        assert_eq!(out.exit_code, 1);
        assert!(out.stdout.contains("view_box"));
    }

    #[cfg(unix)]
    #[test]
    fn cli_push_sends_unpushed_features_to_all_active_adapters() {
        let dir = tempfile::tempdir().expect("create tempdir");
        let adapters_path = dir.path().join("adapters.toml");
        let log_a = dir.path().join("tracker_a.log");
        let log_b = dir.path().join("tracker_b.log");

        execute_command(
            dir.path(),
            &adapters_path,
            Command::Init {
                name: "apollo".into(),
                description: "Multi-adapter CLI push test".into(),
            },
        )
        .expect("init workspace");

        let mut comp = scaffold_component("hud", "HUD", ComponentKind::UiView, GridPos::default());
        comp.features.push(FeatureItem {
            id: "hud_f1".to_string(),
            title: "Render status header".to_string(),
            pushed: false,
            external_id: None,
        });
        storage::save_component(dir.path(), &comp).expect("save hud component");

        let mut project = storage::load_project(dir.path()).expect("load project");
        project.config.active_adapters = vec!["tracker_a".to_string(), "tracker_b".to_string()];
        storage::save_project_config(dir.path(), &project.config).expect("save project config");

        let adapters_file = adapter::AdaptersFile {
            adapters: vec![
                adapter::AdapterConfig {
                    name: "tracker_a".to_string(),
                    export_format: adapter::ExportFormat::Json,
                    push_component_cmd: None,
                    push_feature_cmd: Some(adapter::CommandSpec {
                        program: "sh".to_string(),
                        args: vec![
                            "-c".to_string(),
                            format!(
                                "cat >> '{}' && printf '{{\"external_id\":\"A-101\"}}'",
                                log_a.display()
                            ),
                        ],
                    }),
                    pull_status_cmd: None,
                },
                adapter::AdapterConfig {
                    name: "tracker_b".to_string(),
                    export_format: adapter::ExportFormat::Json,
                    push_component_cmd: None,
                    push_feature_cmd: Some(adapter::CommandSpec {
                        program: "sh".to_string(),
                        args: vec![
                            "-c".to_string(),
                            format!(
                                "cat >> '{}' && printf '{{\"external_id\":\"B-202\"}}'",
                                log_b.display()
                            ),
                        ],
                    }),
                    pull_status_cmd: None,
                },
            ],
        };
        std::fs::write(
            &adapters_path,
            toml::to_string_pretty(&adapters_file).expect("serialize adapters.toml"),
        )
        .expect("write adapters.toml");

        let out = execute_command(
            dir.path(),
            &adapters_path,
            Command::Push {
                component: Some("hud".to_string()),
                adapter: None,
            },
        )
        .expect("push across two adapters");
        assert_eq!(out.exit_code, 0);
        assert!(out.stdout.contains("2 feature(s) across 2 adapter(s)"));

        let payload_a = std::fs::read_to_string(&log_a).expect("read tracker_a log");
        let payload_b = std::fs::read_to_string(&log_b).expect("read tracker_b log");
        assert!(payload_a.contains("hud_f1"));
        assert!(payload_b.contains("hud_f1"));

        let reloaded = storage::load_project(dir.path()).expect("reload project");
        let hud = reloaded.component("hud").expect("hud exists");
        assert!(hud.features[0].pushed);
        assert_eq!(hud.features[0].external_id.as_deref(), Some("A-101"));
    }

    #[test]
    fn default_adapters_path_uses_rocket_bench_config_dir() {
        let path = default_adapters_path();
        match std::env::var_os("HOME") {
            Some(home) if !home.is_empty() => {
                assert_eq!(
                    path,
                    Some(PathBuf::from(home).join(".config/rocket-bench/adapters.toml"))
                );
            }
            _ => {
                assert_eq!(path, None);
            }
        }
    }

    #[test]
    fn default_adapters_path_from_home_rejects_missing_or_empty_home() {
        use std::ffi::OsStr;

        assert_eq!(default_adapters_path_from_home(None), None);
        assert_eq!(default_adapters_path_from_home(Some(OsStr::new(""))), None);
        assert_eq!(
            default_adapters_path_from_home(Some(OsStr::new("/home/testuser"))),
            Some(PathBuf::from(
                "/home/testuser/.config/rocket-bench/adapters.toml"
            ))
        );
    }

    #[test]
    fn execute_command_pull_errors_when_adapters_path_empty() {
        let dir = tempfile::tempdir().expect("create tempdir");
        execute_command(
            dir.path(),
            Path::new(""),
            Command::Init {
                name: "apollo".into(),
                description: "Plan".into(),
            },
        )
        .expect("init workspace");

        let err = execute_command(dir.path(), Path::new(""), Command::Pull { adapter: None })
            .expect_err("pull without adapters path should fail");
        match err {
            RbError::InvalidArgument(msg) => assert!(
                msg.contains("--adapters-file"),
                "expected --adapters-file in error message, got: {msg}"
            ),
            other => panic!("expected RbError::InvalidArgument, got: {other:?}"),
        }
    }

    #[test]
    fn export_rejects_component_with_roadmap_or_json() {
        let dir = tempfile::tempdir().expect("create tempdir");
        let adapters = dir.path().join("adapters.toml");
        execute_command(
            dir.path(),
            &adapters,
            Command::Init {
                name: "apollo".into(),
                description: "Plan".into(),
            },
        )
        .expect("init workspace");

        let roadmap_err = execute_command(
            dir.path(),
            &adapters,
            Command::Export {
                format: ExportKind::Roadmap,
                component: Some("core".into()),
            },
        )
        .expect_err("roadmap export with --component should fail");
        assert!(
            matches!(roadmap_err, RbError::InvalidArgument(_)),
            "expected RbError::InvalidArgument, got: {roadmap_err:?}"
        );

        let json_err = execute_command(
            dir.path(),
            &adapters,
            Command::Export {
                format: ExportKind::Json,
                component: Some("core".into()),
            },
        )
        .expect_err("json export with --component should fail");
        assert!(
            matches!(json_err, RbError::InvalidArgument(_)),
            "expected RbError::InvalidArgument, got: {json_err:?}"
        );
    }

    #[test]
    fn export_manifest_requires_component_returns_invalid_argument() {
        let dir = tempfile::tempdir().expect("create tempdir");
        let adapters = dir.path().join("adapters.toml");
        execute_command(
            dir.path(),
            &adapters,
            Command::Init {
                name: "apollo".into(),
                description: "Plan".into(),
            },
        )
        .expect("init workspace");

        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Export {
                format: ExportKind::Manifest,
                component: None,
            },
        )
        .expect_err("manifest export without --component should fail");
        assert!(
            matches!(err, RbError::InvalidArgument(_)),
            "expected RbError::InvalidArgument, got: {err:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn cli_pull_push_adapter_override_and_nonstrict_audit() {
        let dir = tempfile::tempdir().expect("create tempdir");
        let adapters_path = dir.path().join("adapters.toml");
        let log_a = dir.path().join("tracker_a.log");
        let log_b = dir.path().join("tracker_b.log");

        execute_command(
            dir.path(),
            &adapters_path,
            Command::Init {
                name: "apollo".into(),
                description: "Adapter override and non-strict audit test".into(),
            },
        )
        .expect("init workspace");

        let mut hud = scaffold_component(
            "hud",
            "HUD",
            ComponentKind::UiView,
            GridPos { col: 0, row: 0 },
        );
        hud.features.push(FeatureItem {
            id: "hud_f1".to_string(),
            title: "Render status header".to_string(),
            pushed: false,
            external_id: None,
        });
        storage::save_component(dir.path(), &hud).expect("save hud component");

        let view_box = Component {
            id: "view_box".to_string(),
            name: "View Box".to_string(),
            kind: ComponentKind::UiView,
            parent_id: None,
            description: String::new(),
            relative_path: None,
            position: GridPos { col: 1, row: 0 },
            tags: Vec::new(),
            tech_stack: Vec::new(),
            files: Vec::new(),
            flags: Vec::new(),
            features: Vec::new(),
            external_tasks: Vec::new(),
            markdown_body: String::new(),
        };
        storage::save_component(dir.path(), &view_box).expect("save view_box");

        let mut project = storage::load_project(dir.path()).expect("load project");
        project.config.active_adapters = vec!["tracker_a".to_string()];
        storage::save_project_config(dir.path(), &project.config).expect("save project config");

        let pull_json = r#"{"components":[{"component_id":"hud","tasks":[{"external_id":"B-303","title":"Render status header","status":"in_progress"}]}]}"#;
        let adapters_file = adapter::AdaptersFile {
            adapters: vec![
                adapter::AdapterConfig {
                    name: "tracker_a".to_string(),
                    export_format: adapter::ExportFormat::Json,
                    push_component_cmd: None,
                    push_feature_cmd: Some(adapter::CommandSpec {
                        program: "sh".to_string(),
                        args: vec![
                            "-c".to_string(),
                            format!(
                                "cat >> '{}' && printf '{{\"external_id\":\"A-101\"}}'",
                                log_a.display()
                            ),
                        ],
                    }),
                    pull_status_cmd: Some(adapter::CommandSpec {
                        program: "sh".to_string(),
                        args: vec![
                            "-c".to_string(),
                            format!("echo pulled >> '{}' && printf '{{\"components\":[]}}'", log_a.display()),
                        ],
                    }),
                },
                adapter::AdapterConfig {
                    name: "tracker_b".to_string(),
                    export_format: adapter::ExportFormat::Json,
                    push_component_cmd: None,
                    push_feature_cmd: Some(adapter::CommandSpec {
                        program: "sh".to_string(),
                        args: vec![
                            "-c".to_string(),
                            format!(
                                "cat >> '{}' && printf '{{\"external_id\":\"B-303\",\"message\":\"queued\"}}'",
                                log_b.display()
                            ),
                        ],
                    }),
                    pull_status_cmd: Some(adapter::CommandSpec {
                        program: "sh".to_string(),
                        args: vec!["-c".to_string(), format!("printf '%s' '{pull_json}'")],
                    }),
                },
            ],
        };
        std::fs::write(
            &adapters_path,
            toml::to_string_pretty(&adapters_file).expect("serialize adapters.toml"),
        )
        .expect("write adapters.toml");

        let push_out = execute_command(
            dir.path(),
            &adapters_path,
            Command::Push {
                component: Some("hud".to_string()),
                adapter: Some("tracker_b".to_string()),
            },
        )
        .expect("push with adapter override");
        assert_eq!(push_out.exit_code, 0);
        assert!(push_out
            .stdout
            .contains("Pushed 0 component(s) and 1 feature(s) across 1 adapter(s)."));
        assert!(push_out.stdout.contains("Adapter responses: B-303: queued"));
        assert!(!log_a.exists());
        assert!(std::fs::read_to_string(&log_b)
            .expect("read tracker_b log")
            .contains("hud_f1"));

        let pull_out = execute_command(
            dir.path(),
            &adapters_path,
            Command::Pull {
                adapter: Some("tracker_b".to_string()),
            },
        )
        .expect("pull with adapter override");
        assert_eq!(pull_out.exit_code, 0);
        assert!(pull_out.stdout.contains(
            "Pulled status from 1 adapter(s): 1 component(s) updated, 1 task(s) synced, 1 feature(s) linked."
        ));
        assert!(!log_a.exists());

        let audit_out = execute_command(
            dir.path(),
            &adapters_path,
            Command::Audit {
                strict: false,
                fail_on_warnings: false,
            },
        )
        .expect("non-strict audit workspace");
        assert_eq!(audit_out.exit_code, 0);
        assert!(audit_out.stdout.contains("[ERROR]"));
        assert!(audit_out.stdout.contains("view_box"));
    }

    #[test]
    fn cli_audit_strict_fails_on_hierarchy_drift_and_fail_on_warnings_fails_on_warnings() {
        use crate::model::{Connection, EdgeKind};
        use clap::Parser as _;

        let tracked_component = |id: &str, name: &str, pos: GridPos| {
            let mut comp = scaffold_component(id, name, ComponentKind::UiView, pos);
            comp.features.push(FeatureItem {
                id: format!("{id}_f1"),
                title: format!("Tracked feature for {id}"),
                pushed: true,
                external_id: Some(format!("EXT-{id}")),
            });
            comp
        };

        // 1. Half-wired sub-component: parent_id set without Contains edge
        {
            let dir = tempfile::tempdir().expect("create tempdir");
            let adapters = dir.path().join("adapters.toml");
            storage::init_workspace(dir.path(), "drift-parent", "Parent-only drift")
                .expect("init workspace");

            let parent =
                tracked_component("parent_svc", "Parent Service", GridPos { col: 0, row: 0 });
            let mut child =
                tracked_component("child_svc", "Child Service", GridPos { col: 1, row: 0 });
            child.parent_id = Some("parent_svc".to_string());
            storage::save_component(dir.path(), &parent).expect("save parent");
            storage::save_component(dir.path(), &child).expect("save child");

            let non_strict = execute_command(
                dir.path(),
                &adapters,
                Command::Audit {
                    strict: false,
                    fail_on_warnings: false,
                },
            )
            .expect("audit non-strict parent drift");
            assert_eq!(non_strict.exit_code, 0);
            assert!(non_strict.stdout.contains("[ERROR]"));
            assert!(non_strict
                .stdout
                .contains("without matching Contains connection"));

            let strict = execute_command(
                dir.path(),
                &adapters,
                Command::Audit {
                    strict: true,
                    fail_on_warnings: false,
                },
            )
            .expect("audit strict parent drift");
            assert_eq!(strict.exit_code, 1);
            assert!(strict.stdout.contains("[ERROR]"));
            assert!(strict
                .stdout
                .contains("without matching Contains connection"));
        }

        // 2. Half-wired sub-component: Contains edge without parent_id
        {
            let dir = tempfile::tempdir().expect("create tempdir");
            let adapters = dir.path().join("adapters.toml");
            storage::init_workspace(dir.path(), "drift-edge", "Contains-only drift")
                .expect("init workspace");

            let parent =
                tracked_component("parent_svc", "Parent Service", GridPos { col: 0, row: 0 });
            let child = tracked_component("child_svc", "Child Service", GridPos { col: 1, row: 0 });
            storage::save_component(dir.path(), &parent).expect("save parent");
            storage::save_component(dir.path(), &child).expect("save child");

            let mut project = storage::load_project(dir.path()).expect("load project");
            project.config.connections.push(Connection {
                from: "parent_svc".to_string(),
                to: "child_svc".to_string(),
                kind: EdgeKind::Contains,
                label: None,
            });
            storage::save_project_config(dir.path(), &project.config).expect("save project config");

            let non_strict = execute_command(
                dir.path(),
                &adapters,
                Command::Audit {
                    strict: false,
                    fail_on_warnings: false,
                },
            )
            .expect("audit non-strict edge drift");
            assert_eq!(non_strict.exit_code, 0);
            assert!(non_strict.stdout.contains("[ERROR]"));
            assert!(non_strict.stdout.contains("does not match child parent_id"));

            let strict = execute_command(
                dir.path(),
                &adapters,
                Command::Audit {
                    strict: true,
                    fail_on_warnings: false,
                },
            )
            .expect("audit strict edge drift");
            assert_eq!(strict.exit_code, 1);
            assert!(strict.stdout.contains("[ERROR]"));
            assert!(strict.stdout.contains("does not match child parent_id"));
        }

        // 3. Warning-only workspace (UnpushedFeatures only)
        {
            let dir = tempfile::tempdir().expect("create tempdir");
            let adapters = dir.path().join("adapters.toml");
            storage::init_workspace(dir.path(), "warn-only", "Warning only")
                .expect("init workspace");

            let mut hud = scaffold_component(
                "hud",
                "HUD",
                ComponentKind::UiView,
                GridPos { col: 0, row: 0 },
            );
            hud.features.push(FeatureItem {
                id: "hud_f1".to_string(),
                title: "Pending feature".to_string(),
                pushed: false,
                external_id: None,
            });
            storage::save_component(dir.path(), &hud).expect("save hud");

            let strict_only = execute_command(
                dir.path(),
                &adapters,
                Command::Audit {
                    strict: true,
                    fail_on_warnings: false,
                },
            )
            .expect("audit strict on warnings");
            assert_eq!(strict_only.exit_code, 0);
            assert!(strict_only.stdout.contains("[WARN]"));

            let fail_warn = execute_command(
                dir.path(),
                &adapters,
                Command::Audit {
                    strict: false,
                    fail_on_warnings: true,
                },
            )
            .expect("audit fail-on-warnings on warnings");
            assert_eq!(fail_warn.exit_code, 1);
            assert!(fail_warn.stdout.contains("[WARN]"));

            let strict_and_warn = execute_command(
                dir.path(),
                &adapters,
                Command::Audit {
                    strict: true,
                    fail_on_warnings: true,
                },
            )
            .expect("audit strict + fail-on-warnings on warnings");
            assert_eq!(strict_and_warn.exit_code, 1);
            assert!(strict_and_warn.stdout.contains("[WARN]"));
        }

        // 4. Error-only workspace (gap component)
        {
            let dir = tempfile::tempdir().expect("create tempdir");
            let adapters = dir.path().join("adapters.toml");
            storage::init_workspace(dir.path(), "err-only", "Error only").expect("init workspace");

            let gap = Component {
                id: "gap_box".to_string(),
                name: "Gap Box".to_string(),
                kind: ComponentKind::UiView,
                parent_id: None,
                description: String::new(),
                relative_path: None,
                position: GridPos { col: 0, row: 0 },
                tags: Vec::new(),
                tech_stack: Vec::new(),
                files: Vec::new(),
                flags: Vec::new(),
                features: Vec::new(),
                external_tasks: Vec::new(),
                markdown_body: String::new(),
            };
            storage::save_component(dir.path(), &gap).expect("save gap");

            let fail_warn = execute_command(
                dir.path(),
                &adapters,
                Command::Audit {
                    strict: false,
                    fail_on_warnings: true,
                },
            )
            .expect("audit fail-on-warnings on error");
            assert_eq!(fail_warn.exit_code, 1);
            assert!(fail_warn.stdout.contains("[ERROR]"));
            assert!(fail_warn.stdout.contains("gap_box"));
        }

        // 5. Clean workspace
        {
            let dir = tempfile::tempdir().expect("create tempdir");
            let adapters = dir.path().join("adapters.toml");
            storage::init_workspace(dir.path(), "clean", "Clean workspace")
                .expect("init workspace");

            let clean = tracked_component("core", "Core", GridPos { col: 0, row: 0 });
            storage::save_component(dir.path(), &clean).expect("save core");

            let out = execute_command(
                dir.path(),
                &adapters,
                Command::Audit {
                    strict: true,
                    fail_on_warnings: true,
                },
            )
            .expect("audit clean workspace");
            assert_eq!(out.exit_code, 0);
            assert!(out.stdout.contains("No audit findings."));
        }

        // 6. Clap parsing checks
        let parsed_warn = Cli::try_parse_from(["rktb", "audit", "--fail-on-warnings"])
            .expect("parse --fail-on-warnings");
        assert!(matches!(
            parsed_warn.command,
            Some(Command::Audit {
                strict: false,
                fail_on_warnings: true
            })
        ));

        let parsed_both = Cli::try_parse_from(["rktb", "audit", "--strict", "--fail-on-warnings"])
            .expect("parse --strict --fail-on-warnings");
        assert!(matches!(
            parsed_both.command,
            Some(Command::Audit {
                strict: true,
                fail_on_warnings: true
            })
        ));
    }

    #[test]
    fn cli_component_add_edit_remove_syncs_hierarchy_and_grid() {
        use crate::audit::FindingKind;
        use clap::Parser as _;

        let dir = tempfile::tempdir().expect("create tempdir");
        let adapters = dir.path().join("adapters.toml");

        execute_command(
            dir.path(),
            &adapters,
            Command::Init {
                name: "apollo".into(),
                description: "Component CRUD hierarchy & grid test".into(),
            },
        )
        .expect("init workspace");

        // Add top-level core via clap parsing
        let add_core_cli = Cli::try_parse_from([
            "rktb",
            "component",
            "add",
            "--id",
            "core",
            "--name",
            "Core Engine",
            "--kind",
            "logic",
            "--feature",
            "Process tasks",
        ])
        .expect("parse component add core");
        let core_out = execute_command(
            dir.path(),
            &adapters,
            add_core_cli.command.expect("core command"),
        )
        .expect("add core");
        assert_eq!(core_out.exit_code, 0);
        assert!(core_out.stdout.contains("core"));
        assert!(core_out.stdout.contains("(0, 0)"));

        // Add sub-component worker under core with omitted --col/--row
        let add_worker_cli = Cli::try_parse_from([
            "rktb",
            "component",
            "add",
            "--id",
            "worker",
            "--name",
            "Background Worker",
            "--kind",
            "service_core",
            "--parent",
            "core",
            "--feature",
            "Drain queue",
        ])
        .expect("parse component add worker");
        let worker_out = execute_command(
            dir.path(),
            &adapters,
            add_worker_cli.command.expect("worker command"),
        )
        .expect("add worker");
        assert_eq!(worker_out.exit_code, 0);
        assert!(worker_out.stdout.contains("worker"));

        // Add second parent ui
        let add_ui_cli = Cli::try_parse_from([
            "rktb",
            "component",
            "add",
            "--id",
            "ui",
            "--name",
            "Console UI",
            "--kind",
            "ui_view",
            "--feature",
            "Render status",
        ])
        .expect("parse component add ui");
        let ui_out = execute_command(
            dir.path(),
            &adapters,
            add_ui_cli.command.expect("ui command"),
        )
        .expect("add ui");
        assert_eq!(ui_out.exit_code, 0);

        let project = storage::load_project(dir.path()).expect("load project");
        let core = project.component("core").expect("core exists");
        let worker = project.component("worker").expect("worker exists");
        let ui = project.component("ui").expect("ui exists");

        assert_eq!(core.kind, ComponentKind::Logic);
        assert_eq!(worker.kind, ComponentKind::ServiceCore);
        assert_eq!(ui.kind, ComponentKind::UiView);
        assert_eq!(worker.parent_id.as_deref(), Some("core"));
        assert_ne!(core.position, worker.position);
        assert_ne!(core.position, ui.position);
        assert_ne!(worker.position, ui.position);
        assert!(project
            .config
            .connections
            .iter()
            .any(|c| { c.from == "core" && c.to == "worker" && c.kind == EdgeKind::Contains }));

        let findings = audit::audit_project(&project);
        assert!(
            !findings.iter().any(|f| matches!(
                f.kind,
                FindingKind::HierarchyDrift | FindingKind::InvalidGrid | FindingKind::InvalidParent
            )),
            "unexpected audit findings after adds: {findings:?}"
        );

        // Reparent worker under ui and add a feature
        let edit_reparent_cli = Cli::try_parse_from([
            "rktb",
            "component",
            "edit",
            "worker",
            "--parent",
            "ui",
            "--add-feature",
            "Handle jobs",
        ])
        .expect("parse component edit worker --parent ui");
        let edit_out = execute_command(
            dir.path(),
            &adapters,
            edit_reparent_cli.command.expect("edit command"),
        )
        .expect("reparent worker under ui");
        assert_eq!(edit_out.exit_code, 0);
        assert!(edit_out.stdout.contains("worker"));

        let project = storage::load_project(dir.path()).expect("reload after reparent");
        let worker = project.component("worker").expect("worker exists");
        assert_eq!(worker.parent_id.as_deref(), Some("ui"));
        assert!(
            !project
                .config
                .connections
                .iter()
                .any(|c| c.from == "core" && c.to == "worker" && c.kind == EdgeKind::Contains),
            "stale core -> worker Contains edge should be removed"
        );
        assert!(project
            .config
            .connections
            .iter()
            .any(|c| { c.from == "ui" && c.to == "worker" && c.kind == EdgeKind::Contains }));
        assert!(worker.features.iter().any(|f| f.title == "Handle jobs"));
        let feature_ids: HashSet<&str> = worker.features.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(feature_ids.len(), worker.features.len());

        let findings = audit::audit_project(&project);
        assert!(
            !findings
                .iter()
                .any(|f| f.kind == FindingKind::HierarchyDrift),
            "unexpected HierarchyDrift after reparent: {findings:?}"
        );

        // Clear worker parent
        let clear_parent_cli =
            Cli::try_parse_from(["rktb", "component", "edit", "worker", "--clear-parent"])
                .expect("parse component edit worker --clear-parent");
        execute_command(
            dir.path(),
            &adapters,
            clear_parent_cli.command.expect("clear parent command"),
        )
        .expect("clear worker parent");

        let project = storage::load_project(dir.path()).expect("reload after clear-parent");
        let worker = project.component("worker").expect("worker exists");
        assert_eq!(worker.parent_id, None);
        assert!(!project
            .config
            .connections
            .iter()
            .any(|c| c.to == "worker" && c.kind == EdgeKind::Contains));

        // Reparent worker under ui again, then remove ui
        let reparent_again =
            Cli::try_parse_from(["rktb", "component", "edit", "worker", "--parent", "ui"])
                .expect("parse reparent again");
        execute_command(
            dir.path(),
            &adapters,
            reparent_again.command.expect("reparent again command"),
        )
        .expect("reparent worker under ui again");

        let remove_ui_cli = Cli::try_parse_from(["rktb", "component", "remove", "ui"])
            .expect("parse component remove ui");
        let remove_out = execute_command(
            dir.path(),
            &adapters,
            remove_ui_cli.command.expect("remove ui command"),
        )
        .expect("remove ui");
        assert_eq!(remove_out.exit_code, 0);
        assert!(remove_out.stdout.contains("ui"));

        assert!(!dir.path().join(".rocket/components/ui.toml").exists());
        assert!(!dir.path().join(".rocket/components/ui.md").exists());

        let project = storage::load_project(dir.path()).expect("reload after remove ui");
        assert!(project.component("ui").is_none());
        let worker = project.component("worker").expect("worker still exists");
        assert_eq!(worker.parent_id, None);
        assert!(!project
            .config
            .connections
            .iter()
            .any(|c| c.from == "ui" || c.to == "ui"));

        let findings = audit::audit_project(&project);
        assert!(
            !findings.iter().any(|f| matches!(
                f.kind,
                FindingKind::HierarchyDrift
                    | FindingKind::DanglingConnection
                    | FindingKind::InvalidParent
            )),
            "unexpected audit findings after remove: {findings:?}"
        );

        // Small 2x1 grid auto-expansion test
        let small_dir = tempfile::tempdir().expect("create small grid tempdir");
        let small_adapters = small_dir.path().join("adapters.toml");
        execute_command(
            small_dir.path(),
            &small_adapters,
            Command::Init {
                name: "tight-grid".into(),
                description: "Auto-expand 2x1 grid".into(),
            },
        )
        .expect("init small grid workspace");

        let mut small_project = storage::load_project(small_dir.path()).expect("load small");
        small_project.config.grid = GridConfig { cols: 2, rows: 1 };
        storage::save_project_config(small_dir.path(), &small_project.config)
            .expect("save 2x1 grid");

        for (id, name) in [("c1", "One"), ("c2", "Two"), ("c3", "Three")] {
            let cli = Cli::try_parse_from([
                "rktb",
                "component",
                "add",
                "--id",
                id,
                "--name",
                name,
                "--feature",
                "Init",
            ])
            .expect("parse small grid add");
            execute_command(
                small_dir.path(),
                &small_adapters,
                cli.command.expect("small grid add cmd"),
            )
            .expect("add small grid component");
        }

        let expanded = storage::load_project(small_dir.path()).expect("reload expanded");
        assert_eq!(expanded.config.grid, GridConfig { cols: 2, rows: 2 });
        let positions: HashSet<GridPos> = expanded.components.iter().map(|c| c.position).collect();
        assert_eq!(positions.len(), 3);
        let findings = audit::audit_project(&expanded);
        assert!(
            !findings.iter().any(|f| f.kind == FindingKind::InvalidGrid),
            "unexpected InvalidGrid after auto-expansion: {findings:?}"
        );
    }

    #[test]
    fn cli_component_crud_rejects_invalid_parent_cycles_overlaps_and_bad_args() {
        let dir = tempfile::tempdir().expect("create tempdir");
        let adapters = dir.path().join("adapters.toml");

        execute_command(
            dir.path(),
            &adapters,
            Command::Init {
                name: "apollo".into(),
                description: "Component CRUD validation test".into(),
            },
        )
        .expect("init workspace");

        // Seed valid parent `a` and child `b` (a -> b)
        execute_command(
            dir.path(),
            &adapters,
            Command::Component {
                action: ComponentCommand::Add {
                    id: "a".into(),
                    name: "Alpha".into(),
                    kind: ComponentKindArg::Logic,
                    parent: None,
                    description: None,
                    relative_path: None,
                    col: Some(0),
                    row: Some(0),
                    tag: Vec::new(),
                    tech: Vec::new(),
                    file: Vec::new(),
                    feature: vec!["Alpha work".into()],
                },
            },
        )
        .expect("add a");

        execute_command(
            dir.path(),
            &adapters,
            Command::Component {
                action: ComponentCommand::Add {
                    id: "b".into(),
                    name: "Beta".into(),
                    kind: ComponentKindArg::Data,
                    parent: Some("a".into()),
                    description: None,
                    relative_path: None,
                    col: Some(1),
                    row: Some(0),
                    tag: Vec::new(),
                    tech: Vec::new(),
                    file: Vec::new(),
                    feature: vec!["Beta work".into()],
                },
            },
        )
        .expect("add b");

        let baseline = storage::load_project(dir.path()).expect("load baseline");

        // 1. Invalid ID (../bad)
        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Component {
                action: ComponentCommand::Add {
                    id: "../bad".into(),
                    name: "Bad".into(),
                    kind: ComponentKindArg::Concept,
                    parent: None,
                    description: None,
                    relative_path: None,
                    col: None,
                    row: None,
                    tag: Vec::new(),
                    tech: Vec::new(),
                    file: Vec::new(),
                    feature: Vec::new(),
                },
            },
        )
        .expect_err("invalid id should fail");
        assert!(matches!(err, RbError::InvalidComponentId(_)));

        // 2. Duplicate ID
        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Component {
                action: ComponentCommand::Add {
                    id: "a".into(),
                    name: "Duplicate".into(),
                    kind: ComponentKindArg::Concept,
                    parent: None,
                    description: None,
                    relative_path: None,
                    col: None,
                    row: None,
                    tag: Vec::new(),
                    tech: Vec::new(),
                    file: Vec::new(),
                    feature: Vec::new(),
                },
            },
        )
        .expect_err("duplicate id should fail");
        assert!(matches!(err, RbError::AlreadyExists(_)));

        // 3. Blank --name
        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Component {
                action: ComponentCommand::Add {
                    id: "c".into(),
                    name: "   ".into(),
                    kind: ComponentKindArg::Concept,
                    parent: None,
                    description: None,
                    relative_path: None,
                    col: None,
                    row: None,
                    tag: Vec::new(),
                    tech: Vec::new(),
                    file: Vec::new(),
                    feature: Vec::new(),
                },
            },
        )
        .expect_err("blank name should fail");
        assert!(matches!(err, RbError::InvalidArgument(_)));

        // 4. Missing --parent
        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Component {
                action: ComponentCommand::Add {
                    id: "c".into(),
                    name: "Gamma".into(),
                    kind: ComponentKindArg::Concept,
                    parent: Some("missing_parent".into()),
                    description: None,
                    relative_path: None,
                    col: None,
                    row: None,
                    tag: Vec::new(),
                    tech: Vec::new(),
                    file: Vec::new(),
                    feature: Vec::new(),
                },
            },
        )
        .expect_err("missing parent should fail");
        assert!(matches!(err, RbError::NotFound(_)));

        // 5. Self-parent on add and edit
        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Component {
                action: ComponentCommand::Add {
                    id: "self_comp".into(),
                    name: "Self".into(),
                    kind: ComponentKindArg::Concept,
                    parent: Some("self_comp".into()),
                    description: None,
                    relative_path: None,
                    col: None,
                    row: None,
                    tag: Vec::new(),
                    tech: Vec::new(),
                    file: Vec::new(),
                    feature: Vec::new(),
                },
            },
        )
        .expect_err("self-parent on add should fail");
        assert!(matches!(err, RbError::Validation(_)));

        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Component {
                action: ComponentCommand::Edit {
                    id: "a".into(),
                    name: None,
                    kind: None,
                    parent: Some("a".into()),
                    clear_parent: false,
                    description: None,
                    relative_path: None,
                    clear_relative_path: false,
                    col: None,
                    row: None,
                    add_feature: Vec::new(),
                },
            },
        )
        .expect_err("self-parent on edit should fail");
        assert!(matches!(err, RbError::Validation(_)));

        // 6. 2-hop parent cycle (a -> b, edit a --parent b)
        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Component {
                action: ComponentCommand::Edit {
                    id: "a".into(),
                    name: None,
                    kind: None,
                    parent: Some("b".into()),
                    clear_parent: false,
                    description: None,
                    relative_path: None,
                    clear_relative_path: false,
                    col: None,
                    row: None,
                    add_feature: Vec::new(),
                },
            },
        )
        .expect_err("2-hop parent cycle should fail");
        assert!(matches!(err, RbError::Validation(_)));

        // 7. Lone --col without --row (add and edit)
        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Component {
                action: ComponentCommand::Add {
                    id: "c".into(),
                    name: "Gamma".into(),
                    kind: ComponentKindArg::Concept,
                    parent: None,
                    description: None,
                    relative_path: None,
                    col: Some(2),
                    row: None,
                    tag: Vec::new(),
                    tech: Vec::new(),
                    file: Vec::new(),
                    feature: Vec::new(),
                },
            },
        )
        .expect_err("lone --col on add should fail");
        assert!(matches!(err, RbError::InvalidArgument(_)));

        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Component {
                action: ComponentCommand::Edit {
                    id: "a".into(),
                    name: None,
                    kind: None,
                    parent: None,
                    clear_parent: false,
                    description: None,
                    relative_path: None,
                    clear_relative_path: false,
                    col: Some(2),
                    row: None,
                    add_feature: Vec::new(),
                },
            },
        )
        .expect_err("lone --col on edit should fail");
        assert!(matches!(err, RbError::InvalidArgument(_)));

        // 8. Occupied explicit --col/--row (add and edit)
        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Component {
                action: ComponentCommand::Add {
                    id: "c".into(),
                    name: "Gamma".into(),
                    kind: ComponentKindArg::Concept,
                    parent: None,
                    description: None,
                    relative_path: None,
                    col: Some(0),
                    row: Some(0),
                    tag: Vec::new(),
                    tech: Vec::new(),
                    file: Vec::new(),
                    feature: Vec::new(),
                },
            },
        )
        .expect_err("occupied cell on add should fail");
        assert!(matches!(err, RbError::Validation(_)));

        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Component {
                action: ComponentCommand::Edit {
                    id: "a".into(),
                    name: None,
                    kind: None,
                    parent: None,
                    clear_parent: false,
                    description: None,
                    relative_path: None,
                    clear_relative_path: false,
                    col: Some(1),
                    row: Some(0),
                    add_feature: Vec::new(),
                },
            },
        )
        .expect_err("occupied cell on edit should fail");
        assert!(matches!(err, RbError::Validation(_)));

        // 9. Blank --feature on add and --add-feature on edit
        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Component {
                action: ComponentCommand::Add {
                    id: "c".into(),
                    name: "Gamma".into(),
                    kind: ComponentKindArg::Concept,
                    parent: None,
                    description: None,
                    relative_path: None,
                    col: None,
                    row: None,
                    tag: Vec::new(),
                    tech: Vec::new(),
                    file: Vec::new(),
                    feature: vec!["   ".into()],
                },
            },
        )
        .expect_err("blank feature on add should fail");
        assert!(matches!(err, RbError::InvalidArgument(_)));

        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Component {
                action: ComponentCommand::Edit {
                    id: "a".into(),
                    name: None,
                    kind: None,
                    parent: None,
                    clear_parent: false,
                    description: None,
                    relative_path: None,
                    clear_relative_path: false,
                    col: None,
                    row: None,
                    add_feature: vec!["\t".into()],
                },
            },
        )
        .expect_err("blank add-feature on edit should fail");
        assert!(matches!(err, RbError::InvalidArgument(_)));

        // 10. Removing and editing missing component ID
        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Component {
                action: ComponentCommand::Edit {
                    id: "ghost".into(),
                    name: Some("Ghost".into()),
                    kind: None,
                    parent: None,
                    clear_parent: false,
                    description: None,
                    relative_path: None,
                    clear_relative_path: false,
                    col: None,
                    row: None,
                    add_feature: Vec::new(),
                },
            },
        )
        .expect_err("edit missing component should fail");
        assert!(matches!(err, RbError::NotFound(_)));

        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Component {
                action: ComponentCommand::Remove { id: "ghost".into() },
            },
        )
        .expect_err("remove missing component should fail");
        assert!(matches!(err, RbError::NotFound(_)));

        // Verify on-disk project state remains uncorrupted
        let after = storage::load_project(dir.path()).expect("load project after rejected ops");
        assert_eq!(after, baseline);
    }

    #[test]
    fn cli_connect_add_and_remove_syncs_contains_parent_id_and_edges() {
        use crate::audit::FindingKind;
        use clap::Parser;

        let dir = tempfile::tempdir().expect("create tempdir");
        let adapters = dir.path().join("adapters.toml");

        execute_command(
            dir.path(),
            &adapters,
            Command::Init {
                name: "connect-sync".into(),
                description: "Connection sync test".into(),
            },
        )
        .expect("init workspace");

        for (idx, (id, name)) in [
            ("a", "Alpha"),
            ("b", "Beta"),
            ("parent_a", "Parent A"),
            ("parent_b", "Parent B"),
            ("child", "Child"),
        ]
        .into_iter()
        .enumerate()
        {
            let comp = scaffold_component(
                id,
                name,
                ComponentKind::Logic,
                GridPos {
                    col: idx as u16,
                    row: 0,
                },
            );
            storage::save_component(dir.path(), &comp).expect("save component");
        }

        // Verify clap parsing defaults and snake_case enum values
        let parsed = Cli::try_parse_from(["rktb", "connect", "add", "--from", "a", "--to", "b"])
            .expect("parse default connect add");
        assert!(matches!(
            parsed.command,
            Some(Command::Connect {
                action: ConnectCommand::Add {
                    kind: EdgeKindArg::DependsOn,
                    label: None,
                    ..
                }
            })
        ));

        // 1. Add depends_on (with trimmed label) and invokes (with whitespace-only label -> None)
        let out = execute_command(
            dir.path(),
            &adapters,
            Command::Connect {
                action: ConnectCommand::Add {
                    from: "a".into(),
                    to: "b".into(),
                    kind: EdgeKindArg::DependsOn,
                    label: Some("  fetches state  ".into()),
                },
            },
        )
        .expect("add depends_on");
        assert_eq!(out.exit_code, 0);
        assert!(out.stdout.contains("a -> b"));

        let out = execute_command(
            dir.path(),
            &adapters,
            Command::Connect {
                action: ConnectCommand::Add {
                    from: "a".into(),
                    to: "b".into(),
                    kind: EdgeKindArg::Invokes,
                    label: Some("   \t  ".into()),
                },
            },
        )
        .expect("add invokes");
        assert_eq!(out.exit_code, 0);

        let project = storage::load_project(dir.path()).expect("load project");
        let dep = project
            .config
            .connections
            .iter()
            .find(|c| c.from == "a" && c.to == "b" && c.kind == EdgeKind::DependsOn)
            .expect("depends_on edge present");
        assert_eq!(dep.label.as_deref(), Some("fetches state"));
        let inv = project
            .config
            .connections
            .iter()
            .find(|c| c.from == "a" && c.to == "b" && c.kind == EdgeKind::Invokes)
            .expect("invokes edge present");
        assert_eq!(inv.label, None);

        // 2. Add contains edge parent_a -> child; verify parent_id and zero HierarchyDrift/InvalidParent
        execute_command(
            dir.path(),
            &adapters,
            Command::Connect {
                action: ConnectCommand::Add {
                    from: "parent_a".into(),
                    to: "child".into(),
                    kind: EdgeKindArg::Contains,
                    label: None,
                },
            },
        )
        .expect("add contains parent_a -> child");

        let project = storage::load_project(dir.path()).expect("load project");
        assert_eq!(
            project
                .component("child")
                .and_then(|c| c.parent_id.as_deref()),
            Some("parent_a")
        );
        let findings = audit::audit_project(&project);
        assert!(
            !findings.iter().any(|f| matches!(
                f.kind,
                FindingKind::HierarchyDrift | FindingKind::InvalidParent
            )),
            "unexpected hierarchy findings: {findings:?}"
        );

        // Add invokes edge parent_a -> child simultaneously, then remove --kind invokes
        execute_command(
            dir.path(),
            &adapters,
            Command::Connect {
                action: ConnectCommand::Add {
                    from: "parent_a".into(),
                    to: "child".into(),
                    kind: EdgeKindArg::Invokes,
                    label: Some("calls".into()),
                },
            },
        )
        .expect("add invokes parent_a -> child");

        let out = execute_command(
            dir.path(),
            &adapters,
            Command::Connect {
                action: ConnectCommand::Remove {
                    from: "parent_a".into(),
                    to: "child".into(),
                    kind: Some(EdgeKindArg::Invokes),
                },
            },
        )
        .expect("remove invokes parent_a -> child");
        assert_eq!(out.exit_code, 0);
        assert!(out.stdout.contains('1'));

        let project = storage::load_project(dir.path()).expect("load project");
        assert_eq!(
            project
                .component("child")
                .and_then(|c| c.parent_id.as_deref()),
            Some("parent_a")
        );
        assert!(project
            .config
            .connections
            .iter()
            .any(|c| c.from == "parent_a" && c.to == "child" && c.kind == EdgeKind::Contains));
        assert!(!project
            .config
            .connections
            .iter()
            .any(|c| c.from == "parent_a" && c.to == "child" && c.kind == EdgeKind::Invokes));

        // 3. Add contains edge parent_b -> child; stale parent_a -> child Contains replaced
        execute_command(
            dir.path(),
            &adapters,
            Command::Connect {
                action: ConnectCommand::Add {
                    from: "parent_b".into(),
                    to: "child".into(),
                    kind: EdgeKindArg::Contains,
                    label: None,
                },
            },
        )
        .expect("add contains parent_b -> child");

        let project = storage::load_project(dir.path()).expect("load project");
        assert_eq!(
            project
                .component("child")
                .and_then(|c| c.parent_id.as_deref()),
            Some("parent_b")
        );
        assert!(!project
            .config
            .connections
            .iter()
            .any(|c| c.from == "parent_a" && c.to == "child" && c.kind == EdgeKind::Contains));
        assert!(project
            .config
            .connections
            .iter()
            .any(|c| c.from == "parent_b" && c.to == "child" && c.kind == EdgeKind::Contains));
        let findings = audit::audit_project(&project);
        assert!(
            !findings.iter().any(|f| matches!(
                f.kind,
                FindingKind::HierarchyDrift | FindingKind::InvalidParent
            )),
            "unexpected hierarchy findings after reparent: {findings:?}"
        );

        // 4. Remove contains edge parent_b -> child; parent_id cleared
        execute_command(
            dir.path(),
            &adapters,
            Command::Connect {
                action: ConnectCommand::Remove {
                    from: "parent_b".into(),
                    to: "child".into(),
                    kind: Some(EdgeKindArg::Contains),
                },
            },
        )
        .expect("remove contains parent_b -> child");

        let project = storage::load_project(dir.path()).expect("load project");
        assert_eq!(
            project
                .component("child")
                .and_then(|c| c.parent_id.as_deref()),
            None
        );
        assert!(!project
            .config
            .connections
            .iter()
            .any(|c| c.from == "parent_b" && c.to == "child" && c.kind == EdgeKind::Contains));
        let findings = audit::audit_project(&project);
        assert!(
            !findings.iter().any(|f| matches!(
                f.kind,
                FindingKind::HierarchyDrift | FindingKind::InvalidParent
            )),
            "unexpected hierarchy findings after contains removal: {findings:?}"
        );

        // 5. Remove both functional edges between a and b without --kind
        let out = execute_command(
            dir.path(),
            &adapters,
            Command::Connect {
                action: ConnectCommand::Remove {
                    from: "a".into(),
                    to: "b".into(),
                    kind: None,
                },
            },
        )
        .expect("remove all edges a -> b");
        assert_eq!(out.exit_code, 0);
        assert!(out.stdout.contains('2'));

        let project = storage::load_project(dir.path()).expect("load project");
        assert!(!project
            .config
            .connections
            .iter()
            .any(|c| c.from == "a" && c.to == "b"));
    }

    #[test]
    fn cli_connect_rejects_self_missing_duplicate_cycle_and_absent_remove() {
        let dir = tempfile::tempdir().expect("create tempdir");
        let adapters = dir.path().join("adapters.toml");

        execute_command(
            dir.path(),
            &adapters,
            Command::Init {
                name: "connect-reject".into(),
                description: "Connection rejection test".into(),
            },
        )
        .expect("init workspace");

        storage::save_component(
            dir.path(),
            &scaffold_component(
                "a",
                "Alpha",
                ComponentKind::Logic,
                GridPos { col: 0, row: 0 },
            ),
        )
        .expect("save a");
        storage::save_component(
            dir.path(),
            &scaffold_component(
                "b",
                "Beta",
                ComponentKind::Logic,
                GridPos { col: 1, row: 0 },
            ),
        )
        .expect("save b");

        // Establish a -> b Contains edge as baseline
        execute_command(
            dir.path(),
            &adapters,
            Command::Connect {
                action: ConnectCommand::Add {
                    from: "a".into(),
                    to: "b".into(),
                    kind: EdgeKindArg::Contains,
                    label: None,
                },
            },
        )
        .expect("add baseline contains a -> b");

        let baseline = storage::load_project(dir.path()).expect("load baseline");

        // 1. Self-connection
        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Connect {
                action: ConnectCommand::Add {
                    from: "a".into(),
                    to: "a".into(),
                    kind: EdgeKindArg::DependsOn,
                    label: None,
                },
            },
        )
        .expect_err("self-connection should fail");
        assert!(matches!(err, RbError::Validation(_)));

        // 2. Missing from
        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Connect {
                action: ConnectCommand::Add {
                    from: "ghost".into(),
                    to: "a".into(),
                    kind: EdgeKindArg::DependsOn,
                    label: None,
                },
            },
        )
        .expect_err("missing from should fail");
        assert!(matches!(err, RbError::NotFound(_)));

        // 3. Missing to
        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Connect {
                action: ConnectCommand::Add {
                    from: "a".into(),
                    to: "ghost".into(),
                    kind: EdgeKindArg::DependsOn,
                    label: None,
                },
            },
        )
        .expect_err("missing to should fail");
        assert!(matches!(err, RbError::NotFound(_)));

        // 4. Duplicate (from, to, kind)
        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Connect {
                action: ConnectCommand::Add {
                    from: "a".into(),
                    to: "b".into(),
                    kind: EdgeKindArg::Contains,
                    label: None,
                },
            },
        )
        .expect_err("duplicate connection should fail");
        assert!(matches!(err, RbError::AlreadyExists(_)));

        // 5. Contains cycle (a contains b, now try b contains a)
        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Connect {
                action: ConnectCommand::Add {
                    from: "b".into(),
                    to: "a".into(),
                    kind: EdgeKindArg::Contains,
                    label: None,
                },
            },
        )
        .expect_err("contains cycle should fail");
        assert!(matches!(err, RbError::Validation(_)));

        // 6. Remove non-existent edge (wrong direction and wrong kind)
        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Connect {
                action: ConnectCommand::Remove {
                    from: "b".into(),
                    to: "a".into(),
                    kind: None,
                },
            },
        )
        .expect_err("remove absent edge should fail");
        assert!(matches!(err, RbError::NotFound(_)));

        let err = execute_command(
            dir.path(),
            &adapters,
            Command::Connect {
                action: ConnectCommand::Remove {
                    from: "a".into(),
                    to: "b".into(),
                    kind: Some(EdgeKindArg::Invokes),
                },
            },
        )
        .expect_err("remove absent kind should fail");
        assert!(matches!(err, RbError::NotFound(_)));

        // Verify on-disk state untouched
        let after = storage::load_project(dir.path()).expect("load project after rejected ops");
        assert_eq!(after, baseline);
    }

    #[test]
    fn cli_component_add_auto_expand_skips_oob_occupied_cells() {
        // 1. Direct resolve_add_grid_pos: unparented skips fully occupied OOB row 1 and (0, 2)
        let occupied: HashSet<GridPos> = [
            GridPos { col: 0, row: 0 },
            GridPos { col: 1, row: 0 },
            GridPos { col: 0, row: 1 },
            GridPos { col: 1, row: 1 },
            GridPos { col: 0, row: 2 },
        ]
        .into_iter()
        .collect();

        let mut grid_unparented = GridConfig { cols: 2, rows: 1 };
        let pos = resolve_add_grid_pos(&mut grid_unparented, &occupied, None, None)
            .expect("unparented expand skips OOB");
        assert_eq!(pos, GridPos { col: 1, row: 2 });
        assert!(!occupied.contains(&pos));
        assert_eq!(grid_unparented.rows, 3);
        assert!(pos.col < grid_unparented.cols && pos.row < grid_unparented.rows);

        // 2. Direct resolve_add_grid_pos: parented skips fully occupied OOB row 1 and (0, 2)
        let mut grid_parented = GridConfig { cols: 2, rows: 1 };
        let pos_p = resolve_add_grid_pos(
            &mut grid_parented,
            &occupied,
            None,
            Some(GridPos { col: 0, row: 0 }),
        )
        .expect("parented expand skips OOB");
        assert_eq!(pos_p, GridPos { col: 1, row: 2 });
        assert!(!occupied.contains(&pos_p));
        assert_eq!(grid_parented.rows, 3);

        // 3. Parented picks closest free column in expanded row when preferred col is OOB-occupied
        let partial_oob: HashSet<GridPos> = [
            GridPos { col: 0, row: 0 },
            GridPos { col: 1, row: 0 },
            GridPos { col: 0, row: 1 },
        ]
        .into_iter()
        .collect();
        let mut grid_partial = GridConfig { cols: 2, rows: 1 };
        let pos_partial = resolve_add_grid_pos(
            &mut grid_partial,
            &partial_oob,
            None,
            Some(GridPos { col: 0, row: 0 }),
        )
        .expect("parented picks alternate free column in expanded row");
        assert_eq!(pos_partial, GridPos { col: 1, row: 1 });
        assert!(!partial_oob.contains(&pos_partial));
        assert_eq!(grid_partial.rows, 2);

        // 4. u16::MAX overflow returns RbError::Validation("grid row limit reached")
        let full_col: HashSet<GridPos> =
            (0..u16::MAX).map(|r| GridPos { col: 0, row: r }).collect();
        let mut grid_max = GridConfig {
            cols: 1,
            rows: u16::MAX,
        };
        let err_unp = resolve_add_grid_pos(&mut grid_max, &full_col, None, None)
            .expect_err("unparented overflow should fail");
        assert!(
            matches!(err_unp, RbError::Validation(ref msg) if msg == "grid row limit reached"),
            "unexpected error: {err_unp:?}"
        );
        let mut grid_max_p = GridConfig {
            cols: 1,
            rows: u16::MAX,
        };
        let err_par = resolve_add_grid_pos(
            &mut grid_max_p,
            &full_col,
            None,
            Some(GridPos { col: 0, row: 0 }),
        )
        .expect_err("parented overflow should fail");
        assert!(
            matches!(err_par, RbError::Validation(ref msg) if msg == "grid row limit reached"),
            "unexpected error: {err_par:?}"
        );

        // 5. End-to-end via execute_command(ComponentCommand::Add)
        let dir = tempfile::tempdir().expect("create tempdir");
        let adapters = dir.path().join("adapters.toml");
        storage::init_workspace(dir.path(), "oob-expand", "OOB grid expansion")
            .expect("init workspace");
        let mut project = storage::load_project(dir.path()).expect("load project");
        project.config.grid = GridConfig { cols: 2, rows: 1 };
        storage::save_project_config(dir.path(), &project.config).expect("save 2x1 grid");

        for (cid, pos) in [
            ("c00", GridPos { col: 0, row: 0 }),
            ("c10", GridPos { col: 1, row: 0 }),
            ("oob01", GridPos { col: 0, row: 1 }),
            ("oob11", GridPos { col: 1, row: 1 }),
            ("oob02", GridPos { col: 0, row: 2 }),
        ] {
            let comp = scaffold_component(cid, cid, ComponentKind::ServiceCore, pos);
            storage::save_component(dir.path(), &comp).expect("save seed component");
        }

        let out = execute_command(
            dir.path(),
            &adapters,
            Command::Component {
                action: ComponentCommand::Add {
                    id: "fresh".into(),
                    name: "Fresh Service".into(),
                    kind: ComponentKindArg::ServiceCore,
                    parent: Some("c00".into()),
                    description: None,
                    relative_path: None,
                    col: None,
                    row: None,
                    tag: vec![],
                    tech: vec![],
                    file: vec![],
                    feature: vec![],
                },
            },
        )
        .expect("add component with OOB occupied cells");
        assert_eq!(out.exit_code, 0);

        let loaded = storage::load_project(dir.path()).expect("reload project");
        let fresh = loaded.component("fresh").expect("fresh component present");
        assert_eq!(fresh.position, GridPos { col: 1, row: 2 });
        assert_eq!(loaded.config.grid.rows, 3);

        let findings = audit::audit_project(&loaded);
        assert!(
            !findings
                .iter()
                .any(|f| f.kind == audit::FindingKind::InvalidGrid),
            "expected zero InvalidGrid findings, got: {findings:?}"
        );
    }

    #[test]
    fn cli_component_add_prunes_dangling_contains_edges() {
        // Variant A: Add without --parent prunes all dangling Contains targeting new_child
        {
            let dir = tempfile::tempdir().expect("create tempdir");
            let adapters = dir.path().join("adapters.toml");
            storage::init_workspace(dir.path(), "prune-none", "Prune dangling contains")
                .expect("init workspace");
            storage::save_component(
                dir.path(),
                &scaffold_component(
                    "parent_a",
                    "Parent A",
                    ComponentKind::ServiceCore,
                    GridPos { col: 0, row: 0 },
                ),
            )
            .expect("save parent_a");
            storage::save_component(
                dir.path(),
                &scaffold_component(
                    "other",
                    "Other",
                    ComponentKind::Logic,
                    GridPos { col: 1, row: 0 },
                ),
            )
            .expect("save other");

            let mut project = storage::load_project(dir.path()).expect("load project");
            project.config.connections.push(Connection {
                from: "parent_a".into(),
                to: "new_child".into(),
                kind: EdgeKind::Contains,
                label: None,
            });
            project.config.connections.push(Connection {
                from: "other".into(),
                to: "new_child".into(),
                kind: EdgeKind::DependsOn,
                label: Some("uses".into()),
            });
            storage::save_project_config(dir.path(), &project.config).expect("seed connections");

            let out = execute_command(
                dir.path(),
                &adapters,
                Command::Component {
                    action: ComponentCommand::Add {
                        id: "new_child".into(),
                        name: "New Child".into(),
                        kind: ComponentKindArg::Logic,
                        parent: None,
                        description: None,
                        relative_path: None,
                        col: None,
                        row: None,
                        tag: vec![],
                        tech: vec![],
                        file: vec![],
                        feature: vec![],
                    },
                },
            )
            .expect("add unparented new_child");
            assert_eq!(out.exit_code, 0);

            let loaded = storage::load_project(dir.path()).expect("reload project");
            assert!(
                !loaded
                    .config
                    .connections
                    .iter()
                    .any(|c| c.kind == EdgeKind::Contains && c.to == "new_child"),
                "dangling Contains edge should be stripped"
            );
            assert!(
                loaded.config.connections.iter().any(|c| {
                    c.from == "other"
                        && c.to == "new_child"
                        && c.kind == EdgeKind::DependsOn
                        && c.label.as_deref() == Some("uses")
                }),
                "non-Contains edge targeting new_child must be preserved"
            );
            let findings = audit::audit_project(&loaded);
            assert!(
                !findings
                    .iter()
                    .any(|f| f.kind == audit::FindingKind::HierarchyDrift),
                "expected zero HierarchyDrift findings, got: {findings:?}"
            );
        }

        // Variant B: Add with --parent parent_b prunes stale parent_a Contains & deduplicates parent_b Contains
        {
            let dir = tempfile::tempdir().expect("create tempdir");
            let adapters = dir.path().join("adapters.toml");
            storage::init_workspace(dir.path(), "prune-parent", "Prune & dedup contains")
                .expect("init workspace");
            storage::save_component(
                dir.path(),
                &scaffold_component(
                    "parent_a",
                    "Parent A",
                    ComponentKind::ServiceCore,
                    GridPos { col: 0, row: 0 },
                ),
            )
            .expect("save parent_a");
            storage::save_component(
                dir.path(),
                &scaffold_component(
                    "parent_b",
                    "Parent B",
                    ComponentKind::ServiceCore,
                    GridPos { col: 1, row: 0 },
                ),
            )
            .expect("save parent_b");
            storage::save_component(
                dir.path(),
                &scaffold_component(
                    "other",
                    "Other",
                    ComponentKind::Logic,
                    GridPos { col: 2, row: 0 },
                ),
            )
            .expect("save other");

            let mut project = storage::load_project(dir.path()).expect("load project");
            project.config.connections.push(Connection {
                from: "parent_a".into(),
                to: "new_child".into(),
                kind: EdgeKind::Contains,
                label: None,
            });
            project.config.connections.push(Connection {
                from: "parent_b".into(),
                to: "new_child".into(),
                kind: EdgeKind::Contains,
                label: None,
            });
            project.config.connections.push(Connection {
                from: "parent_b".into(),
                to: "new_child".into(),
                kind: EdgeKind::Contains,
                label: Some("dup".into()),
            });
            project.config.connections.push(Connection {
                from: "other".into(),
                to: "new_child".into(),
                kind: EdgeKind::DependsOn,
                label: None,
            });
            storage::save_project_config(dir.path(), &project.config).expect("seed connections");

            let out = execute_command(
                dir.path(),
                &adapters,
                Command::Component {
                    action: ComponentCommand::Add {
                        id: "new_child".into(),
                        name: "New Child".into(),
                        kind: ComponentKindArg::Logic,
                        parent: Some("parent_b".into()),
                        description: None,
                        relative_path: None,
                        col: None,
                        row: None,
                        tag: vec![],
                        tech: vec![],
                        file: vec![],
                        feature: vec![],
                    },
                },
            )
            .expect("add parented new_child");
            assert_eq!(out.exit_code, 0);

            let loaded = storage::load_project(dir.path()).expect("reload project");
            let contains_to_child: Vec<&Connection> = loaded
                .config
                .connections
                .iter()
                .filter(|c| c.kind == EdgeKind::Contains && c.to == "new_child")
                .collect();
            assert_eq!(
                contains_to_child.len(),
                1,
                "expected exactly one Contains edge, got: {contains_to_child:?}"
            );
            assert_eq!(contains_to_child[0].from, "parent_b");
            assert!(
                loaded.config.connections.iter().any(|c| {
                    c.from == "other" && c.to == "new_child" && c.kind == EdgeKind::DependsOn
                }),
                "non-Contains edge targeting new_child must be preserved"
            );
            let findings = audit::audit_project(&loaded);
            assert!(
                !findings
                    .iter()
                    .any(|f| f.kind == audit::FindingKind::HierarchyDrift),
                "expected zero HierarchyDrift findings, got: {findings:?}"
            );
        }
    }

    #[test]
    fn cli_component_crud_propagates_rollback_failures() {
        let root = Path::new("/tmp/rocket-bench-rollback-test");
        let cfg = ProjectConfig {
            name: "test-proj".into(),
            description: "desc".into(),
            theme: "crt_amber".into(),
            active_adapters: vec![],
            grid: GridConfig { cols: 4, rows: 4 },
            connections: vec![],
        };
        let comp = scaffold_component(
            "svc_a",
            "Service A",
            ComponentKind::ServiceCore,
            GridPos { col: 0, row: 0 },
        );
        let edited = scaffold_component(
            "svc_a",
            "Service A Updated",
            ComponentKind::ServiceCore,
            GridPos { col: 1, row: 0 },
        );

        let io_err = |msg: &str| RbError::Io {
            path: root.join("simulated"),
            source: std::io::Error::other(msg.to_string()),
        };

        // 1. Add: rollback succeeds -> original error returned
        let err = persist_component_add(
            root,
            &comp,
            &cfg,
            true,
            |_, _| Ok(()),
            |_, _| Err(io_err("config write denied")),
            |_, _| Ok(()),
        )
        .expect_err("add config failure should error");
        let msg = err.to_string();
        assert!(msg.contains("config write denied"), "got: {msg}");
        assert!(!msg.contains("rollback failed"), "got: {msg}");

        // 1b. Add: rollback fails -> RbError::Io with primary + rollback error
        let err = persist_component_add(
            root,
            &comp,
            &cfg,
            true,
            |_, _| Ok(()),
            |_, _| Err(io_err("config write denied")),
            |_, _| Err(io_err("delete comp failed")),
        )
        .expect_err("add rollback failure should error");
        match err {
            RbError::Io { path, source } => {
                assert_eq!(
                    path,
                    root.join(".rocket").join("components").join("svc_a.toml")
                );
                let s = source.to_string();
                assert!(s.contains("failed to save project config after adding component svc_a:"));
                assert!(s.contains("config write denied"));
                assert!(s.contains("(rollback failed:"));
                assert!(s.contains("delete comp failed"));
            }
            other => panic!("expected RbError::Io, got: {other:?}"),
        }

        // 2. Edit: rollback succeeds -> original error returned
        let mut edit_save_calls = 0usize;
        let err = persist_component_edit(
            root,
            &comp,
            &edited,
            &cfg,
            true,
            |_, _| {
                edit_save_calls += 1;
                Ok(())
            },
            |_, _| Err(io_err("edit config write denied")),
        )
        .expect_err("edit config failure should error");
        assert_eq!(edit_save_calls, 2);
        assert!(err.to_string().contains("edit config write denied"));
        assert!(!err.to_string().contains("rollback failed"));

        // 2b. Edit: rollback fails -> RbError::Io with primary + rollback error
        let mut edit_save_calls = 0usize;
        let err = persist_component_edit(
            root,
            &comp,
            &edited,
            &cfg,
            true,
            |_, _| {
                edit_save_calls += 1;
                if edit_save_calls == 1 {
                    Ok(())
                } else {
                    Err(io_err("restore svc_a denied"))
                }
            },
            |_, _| Err(io_err("edit config write denied")),
        )
        .expect_err("edit rollback failure should error");
        match err {
            RbError::Io { path, source } => {
                assert_eq!(
                    path,
                    root.join(".rocket").join("components").join("svc_a.toml")
                );
                let s = source.to_string();
                assert!(s.contains("failed to save project config after editing component svc_a:"));
                assert!(s.contains("edit config write denied"));
                assert!(s.contains("(rollback failed:"));
                assert!(s.contains("restore svc_a denied"));
            }
            other => panic!("expected RbError::Io, got: {other:?}"),
        }

        // Prepare 3 children for Remove tests
        let make_pair = |cid: &str, col: u16| {
            let prev = archetype::scaffold_sub_component(
                cid,
                cid,
                ComponentKind::Logic,
                GridPos { col, row: 1 },
                "svc_a",
            );
            let mut det = prev.clone();
            det.parent_id = None;
            (prev, det)
        };
        let detached_three = vec![
            make_pair("child_1", 0),
            make_pair("child_2", 1),
            make_pair("child_3", 2),
        ];
        let detached_two = vec![make_pair("child_1", 0), make_pair("child_2", 1)];

        // 3a. Remove: child detach fails (rollback succeeds) -> original error
        let mut rollback_order = Vec::new();
        let err = persist_component_remove(
            root,
            "svc_a",
            &detached_three,
            Some((&cfg, &cfg)),
            |_, c| {
                if c.parent_id.is_none() {
                    if c.id == "child_3" {
                        Err(io_err("detach child_3 denied"))
                    } else {
                        Ok(())
                    }
                } else {
                    rollback_order.push(c.id.clone());
                    Ok(())
                }
            },
            |_, _| Ok(()),
            |_, _| Ok(()),
        )
        .expect_err("child detach failure should error");
        assert_eq!(rollback_order, vec!["child_2", "child_1"]);
        assert!(err.to_string().contains("detach child_3 denied"));
        assert!(!err.to_string().contains("rollback failed"));

        // 3b. Remove: child detach fails (multi-rollback fails) -> "; "-joined RbError::Io
        let err = persist_component_remove(
            root,
            "svc_a",
            &detached_three,
            Some((&cfg, &cfg)),
            |_, c| {
                if c.parent_id.is_none() {
                    if c.id == "child_3" {
                        Err(io_err("detach child_3 denied"))
                    } else {
                        Ok(())
                    }
                } else {
                    Err(io_err(&format!("rb {}", c.id)))
                }
            },
            |_, _| Ok(()),
            |_, _| Ok(()),
        )
        .expect_err("child detach rollback failure should error");
        match err {
            RbError::Io { path, source } => {
                assert_eq!(path, root.join(".rocket").join("components"));
                let s = source.to_string();
                assert!(s.contains("failed to detach child component child_3:"));
                assert!(s.contains("detach child_3 denied"));
                assert!(s.contains("(rollback failed: restore child_2:"));
                assert!(s.contains("; restore child_1:"));
            }
            other => panic!("expected RbError::Io, got: {other:?}"),
        }

        // 4a. Remove: save_project_config fails (rollback succeeds) -> original error
        let err = persist_component_remove(
            root,
            "svc_a",
            &detached_two,
            Some((&cfg, &cfg)),
            |_, _| Ok(()),
            |_, _| Err(io_err("remove config denied")),
            |_, _| Ok(()),
        )
        .expect_err("remove config failure should error");
        assert!(err.to_string().contains("remove config denied"));
        assert!(!err.to_string().contains("rollback failed"));

        // 4b. Remove: save_project_config fails (multi-rollback fails) -> "; "-joined RbError::Io
        let err = persist_component_remove(
            root,
            "svc_a",
            &detached_two,
            Some((&cfg, &cfg)),
            |_, c| {
                if c.parent_id.is_none() {
                    Ok(())
                } else {
                    Err(io_err(&format!("rb {}", c.id)))
                }
            },
            |_, _| Err(io_err("remove config denied")),
            |_, _| Ok(()),
        )
        .expect_err("remove config rollback failure should error");
        match err {
            RbError::Io { path, source } => {
                assert_eq!(path, root.join(".rocket").join("project.toml"));
                let s = source.to_string();
                assert!(s.contains("failed to save project config while removing component svc_a:"));
                assert!(s.contains("remove config denied"));
                assert!(s.contains("(rollback failed: restore child_2:"));
                assert!(s.contains("; restore child_1:"));
            }
            other => panic!("expected RbError::Io, got: {other:?}"),
        }

        // 5a. Remove: delete_component fails (rollback succeeds) -> original error
        let err = persist_component_remove(
            root,
            "svc_a",
            &detached_two,
            Some((&cfg, &cfg)),
            |_, _| Ok(()),
            |_, _| Ok(()),
            |_, _| Err(io_err("delete svc_a denied")),
        )
        .expect_err("delete component failure should error");
        assert!(err.to_string().contains("delete svc_a denied"));
        assert!(!err.to_string().contains("rollback failed"));

        // 5b. Remove: delete_component fails (config + children rollback fails) -> "; "-joined RbError::Io
        let mut cfg_calls = 0usize;
        let err = persist_component_remove(
            root,
            "svc_a",
            &detached_two,
            Some((&cfg, &cfg)),
            |_, c| {
                if c.parent_id.is_none() {
                    Ok(())
                } else {
                    Err(io_err(&format!("rb {}", c.id)))
                }
            },
            |_, _| {
                cfg_calls += 1;
                if cfg_calls == 1 {
                    Ok(())
                } else {
                    Err(io_err("restore cfg denied"))
                }
            },
            |_, _| Err(io_err("delete svc_a denied")),
        )
        .expect_err("delete component rollback failure should error");
        match err {
            RbError::Io { path, source } => {
                assert_eq!(
                    path,
                    root.join(".rocket").join("components").join("svc_a.toml")
                );
                let s = source.to_string();
                assert!(s.contains("failed to delete component svc_a:"));
                assert!(s.contains("delete svc_a denied"));
                assert!(s.contains("(rollback failed: restore config:"));
                assert!(s.contains("restore cfg denied"));
                assert!(s.contains("; restore child_2:"));
                assert!(s.contains("; restore child_1:"));
            }
            other => panic!("expected RbError::Io, got: {other:?}"),
        }
    }
}
