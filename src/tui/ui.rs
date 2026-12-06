use std::collections::{HashMap, HashSet};

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;

use crate::archetype::archetype_for;
use crate::audit::{compute_card_status, task_progress};
use crate::model::Project;
use crate::theme::Theme;
use crate::tui::app::{App, FocusColumn, ListFilter};
use crate::tui::modal::{
    edge_kind_label, edge_relationship_preview, ConfirmDeleteTarget, ModalState, SettingsItem,
};
use crate::tui::style;

pub(crate) fn sanitize_display_text(input: &str) -> String {
    input
        .chars()
        .filter_map(|c| {
            if c == '\t' {
                Some(' ')
            } else if c.is_control() {
                None
            } else {
                Some(c)
            }
        })
        .collect()
}

pub const COLUMN_WIDTH_STEP: i16 = 4;
pub const MIN_LIST_WIDTH: u16 = 10;
pub const MAX_LIST_WIDTH: u16 = 48;
pub const MIN_DETAIL_WIDTH: u16 = 12;
pub const MAX_DETAIL_WIDTH: u16 = 60;
pub const MIN_CANVAS_WIDTH: u16 = 20;

fn trim_pair_toward_floor(
    left_w: &mut u16,
    right_w: &mut u16,
    floor_left: u16,
    floor_right: u16,
    excess: &mut u16,
) {
    if *excess == 0 {
        return;
    }
    let left_slack = left_w.saturating_sub(floor_left);
    let right_slack = right_w.saturating_sub(floor_right);
    let total_slack = left_slack.saturating_add(right_slack);
    if total_slack == 0 {
        return;
    }
    let trim = (*excess).min(total_slack);
    let mut trim_left = ((u32::from(trim) * u32::from(left_slack)) / u32::from(total_slack)) as u16;
    trim_left = trim_left.min(left_slack);
    let mut trim_right = trim.saturating_sub(trim_left);
    if trim_right > right_slack {
        let overflow = trim_right - right_slack;
        trim_right = right_slack;
        trim_left = trim_left.saturating_add(overflow).min(left_slack);
    }
    *left_w = left_w.saturating_sub(trim_left);
    *right_w = right_w.saturating_sub(trim_right);
    *excess = excess.saturating_sub(trim_left.saturating_add(trim_right));
}

pub fn column_layout_for(area: Rect, list_width_delta: i16, detail_width_delta: i16) -> [Rect; 3] {
    let base_left = ((u32::from(area.width) * 19 / 100) as u16)
        .clamp(14, 22)
        .min(area.width / 3);
    let base_right = ((u32::from(area.width) * 25 / 100) as u16)
        .clamp(18, 30)
        .min(area.width / 3);

    let (left_w, right_w) = if list_width_delta == 0 && detail_width_delta == 0 {
        (base_left, base_right)
    } else {
        let min_left = MIN_LIST_WIDTH.min(base_left);
        let max_left = MAX_LIST_WIDTH.min(area.width / 2).max(base_left);
        let min_right = MIN_DETAIL_WIDTH.min(base_right);
        let max_right = MAX_DETAIL_WIDTH.min(area.width / 2).max(base_right);

        let mut left_w = (i32::from(base_left) + i32::from(list_width_delta))
            .clamp(i32::from(min_left), i32::from(max_left)) as u16;
        let mut right_w = (i32::from(base_right) + i32::from(detail_width_delta))
            .clamp(i32::from(min_right), i32::from(max_right)) as u16;

        let min_canvas = MIN_CANVAS_WIDTH.min(area.width / 3);
        let side_budget = area.width.saturating_sub(min_canvas);
        let mut excess = left_w.saturating_add(right_w).saturating_sub(side_budget);
        trim_pair_toward_floor(
            &mut left_w,
            &mut right_w,
            base_left,
            base_right,
            &mut excess,
        );
        trim_pair_toward_floor(&mut left_w, &mut right_w, min_left, min_right, &mut excess);
        trim_pair_toward_floor(&mut left_w, &mut right_w, 0, 0, &mut excess);

        (left_w, right_w)
    };

    let cols = Layout::horizontal([
        Constraint::Length(left_w),
        Constraint::Min(0),
        Constraint::Length(right_w),
    ])
    .split(area);
    [cols[0], cols[1], cols[2]]
}

pub fn column_layout(area: Rect) -> [Rect; 3] {
    column_layout_for(area, 0, 0)
}

pub fn render(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    frame.render_widget(Block::default().style(style::base_style(&app.theme)), area);

    let chunks = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(2),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .split(area);

    render_top_utility_bar(frame, chunks[0], app);
    render_header(frame, chunks[1], app);

    app.last_body_width = Some(chunks[2].width);
    let cols = column_layout_for(chunks[2], app.list_width_delta, app.detail_width_delta);

    let canvas_inner = Block::default().borders(Borders::ALL).inner(cols[1]);
    let (vis_cols, vis_rows) =
        crate::tui::canvas::visible_grid_capacity_for(canvas_inner, app.viewport.zoom);
    app.last_canvas_capacity = Some((vis_cols, vis_rows));

    let visible = app.visible_component_indices();

    let occupied_cols = app
        .project
        .components
        .iter()
        .map(|c| c.position.col.saturating_add(1))
        .max()
        .unwrap_or(0);
    let occupied_rows = app
        .project
        .components
        .iter()
        .map(|c| c.position.row.saturating_add(1))
        .max()
        .unwrap_or(0);
    crate::tui::canvas::clamp_viewport_scroll(
        canvas_inner,
        &mut app.viewport,
        occupied_cols,
        occupied_rows,
    );

    if let Some(selected_pos) = visible
        .get(app.selected_index)
        .and_then(|&idx| app.project.components.get(idx))
        .map(|selected| selected.position)
    {
        crate::tui::canvas::ensure_visible(canvas_inner, &mut app.viewport, selected_pos);
    }

    let mut list_state = std::mem::take(&mut app.list_state);
    let mut detail_scroll = app.detail_scroll;
    let mut last_detail_max_scroll = app.last_detail_max_scroll;
    {
        let (child_counts, depths) = compute_hierarchy_caches(&app.project);
        render_component_list(
            frame,
            cols[0],
            app,
            &mut list_state,
            &visible,
            &child_counts,
            &depths,
        );
        crate::tui::canvas::render_canvas_with_cache(
            frame,
            cols[1],
            app,
            app.viewport,
            &visible,
            &child_counts,
        );
        render_detail_panel(
            frame,
            cols[2],
            app,
            &visible,
            &child_counts,
            &mut detail_scroll,
            &mut last_detail_max_scroll,
        );
    }
    app.list_state = list_state;
    app.detail_scroll = detail_scroll;
    app.last_detail_max_scroll = last_detail_max_scroll;

    render_footer(frame, chunks[3], app);

    if let Some(modal) = &app.modal {
        render_modal(frame, area, modal, &app.theme, &app.project.config.theme);
    }
}

fn mnemonic_key_style(theme: &Theme) -> Style {
    Style::default()
        .fg(style::to_color(theme.palette.accent))
        .add_modifier(Modifier::UNDERLINED)
}

fn push_mnemonic_item(
    spans: &mut Vec<Span<'static>>,
    item: &[(&'static str, bool)],
    key_style: Style,
    label_style: Style,
) {
    for &(text, is_key) in item {
        let st = if is_key { key_style } else { label_style };
        spans.push(Span::styled(text, st));
    }
}

fn render_top_utility_bar(frame: &mut Frame, area: Rect, app: &App) {
    const FULL_UTILITY_BAR_WIDTH: usize = 34;

    let label_style = style::muted_style(&app.theme);
    let key_style = mnemonic_key_style(&app.theme);
    let mut spans: Vec<Span<'static>> = Vec::new();
    if usize::from(area.width) >= FULL_UTILITY_BAR_WIDTH {
        push_mnemonic_item(
            &mut spans,
            &[("r", true), ("/", false), ("S", true), (" sync", false)],
            key_style,
            label_style,
        );
        spans.push(Span::styled("  ", label_style));
        push_mnemonic_item(
            &mut spans,
            &[("p", true), ("ush", false)],
            key_style,
            label_style,
        );
        spans.push(Span::styled("   ", label_style));
    }
    push_mnemonic_item(
        &mut spans,
        &[("s", true), ("ettings", false)],
        key_style,
        label_style,
    );
    spans.push(Span::styled("  ", label_style));
    push_mnemonic_item(
        &mut spans,
        &[("?", true), (" help", false)],
        key_style,
        label_style,
    );
    spans.push(Span::styled(" ", label_style));

    let bar = Paragraph::new(Line::from(spans).right_aligned()).style(label_style);
    frame.render_widget(bar, area);
}

fn render_header(frame: &mut Frame, area: Rect, app: &App) {
    let base = style::base_style(&app.theme);
    let gap_count = app.gap_count();
    let gap_style = if gap_count > 0 {
        Style::default()
            .fg(style::to_color(app.theme.palette.alert_error))
            .add_modifier(Modifier::BOLD)
    } else {
        base
    };

    if area.width == 0 || area.height == 0 {
        return;
    }

    let title_text = format!(
        " ROCKET BENCH :: {}",
        sanitize_display_text(&app.project.config.name)
    );
    let mode_text = format!(" | MODE: {:?} | ", app.mode);
    let gaps_text = format!("GAPS: {gap_count}");
    let status_text = sanitize_display_text(&app.status_message);

    let inner_w = usize::from(area.width);
    let title_w = Line::from(title_text.as_str()).width();
    let mode_w = Line::from(mode_text.as_str()).width();
    let gaps_w = Line::from(gaps_text.as_str()).width();
    let status_w = Line::from(status_text.as_str()).width();
    let mut overflow_status: Option<String> = None;

    let mut spans: Vec<Span<'static>> = Vec::new();
    if title_w + mode_w + gaps_w <= inner_w {
        spans.push(Span::styled(title_text, style::header_style(&app.theme)));
        spans.push(Span::styled(mode_text, base));
        spans.push(Span::styled(gaps_text, gap_style));
        let rem = inner_w - (title_w + mode_w + gaps_w);
        if !status_text.is_empty() {
            if 3 + status_w <= rem {
                spans.push(Span::styled(format!(" | {status_text}"), base));
            } else {
                overflow_status = Some(status_text);
            }
        }
    } else if inner_w >= mode_w + gaps_w + 12 {
        let truncated_title = truncate_text(&title_text, inner_w - mode_w - gaps_w);
        spans.push(Span::styled(
            truncated_title,
            style::header_style(&app.theme),
        ));
        spans.push(Span::styled(mode_text, base));
        spans.push(Span::styled(gaps_text, gap_style));
        if !status_text.is_empty() {
            overflow_status = Some(status_text);
        }
    } else if inner_w >= 6 + gaps_w {
        let truncated_title = truncate_text(&title_text, inner_w - 3 - gaps_w);
        spans.push(Span::styled(
            truncated_title,
            style::header_style(&app.theme),
        ));
        spans.push(Span::styled(" | ", base));
        spans.push(Span::styled(gaps_text, gap_style));
        if !status_text.is_empty() {
            overflow_status = Some(status_text);
        }
    } else {
        let compact_gaps = truncate_text(&gaps_text, inner_w);
        spans.push(Span::styled(compact_gaps, gap_style));
        if !status_text.is_empty() {
            overflow_status = Some(status_text);
        }
    }

    let mut block = Block::default()
        .borders(Borders::BOTTOM)
        .border_style(style::panel_border_style(&app.theme, false))
        .style(base);
    if let Some(status) = overflow_status {
        let clipped = truncate_text(&status, inner_w.saturating_sub(2));
        block = block.title_bottom(Line::from(Span::styled(format!(" {clipped} "), base)));
    }

    let header = Paragraph::new(Line::from(spans)).style(base).block(block);
    frame.render_widget(header, area);
}

fn compute_hierarchy_caches(project: &Project) -> (HashMap<&str, usize>, HashMap<&str, usize>) {
    let mut parent_of: HashMap<&str, Option<&str>> =
        HashMap::with_capacity(project.components.len());
    let mut child_counts: HashMap<&str, usize> = HashMap::new();
    for comp in &project.components {
        parent_of.insert(comp.id.as_str(), comp.parent_id.as_deref());
        if let Some(pid) = comp.parent_id.as_deref() {
            *child_counts.entry(pid).or_insert(0) += 1;
        }
    }

    let mut depths: HashMap<&str, usize> = HashMap::with_capacity(project.components.len());
    for comp in &project.components {
        let mut depth = 0usize;
        let mut current_id = comp.id.as_str();
        let mut visited = HashSet::new();
        visited.insert(current_id);
        while let Some(Some(parent_id)) = parent_of.get(current_id) {
            if !visited.insert(*parent_id) {
                break;
            }
            depth += 1;
            if !parent_of.contains_key(*parent_id) {
                break;
            }
            current_id = parent_id;
        }
        depths.insert(comp.id.as_str(), depth);
    }

    (child_counts, depths)
}

fn format_component_list_label(
    indent: &str,
    expand_prefix: &str,
    glyph: &str,
    name: &str,
    complete: usize,
    total: usize,
    inner_width: usize,
) -> String {
    let prefix = format!("{indent}{expand_prefix}{glyph} ");
    let suffix = format!(" ({complete}/{total})");
    let prefix_w = Line::from(prefix.as_str()).width();
    let suffix_w = Line::from(suffix.as_str()).width();
    let name_w = Line::from(name).width();

    if prefix_w + name_w + suffix_w <= inner_width {
        return format!("{prefix}{name}{suffix}");
    }

    let avail_name_w = inner_width.saturating_sub(prefix_w.saturating_add(suffix_w));
    let truncated_name = if avail_name_w == 0 {
        String::new()
    } else if avail_name_w == 1 {
        "…".to_string()
    } else {
        let mut out = String::new();
        let target = avail_name_w - 1;
        let mut used = 0usize;
        for ch in name.chars() {
            let ch_w = Line::from(ch.to_string()).width();
            if used + ch_w > target {
                break;
            }
            out.push(ch);
            used += ch_w;
        }
        out.push('…');
        out
    };

    format!("{prefix}{truncated_name}{suffix}")
}

fn width_border_hint(area_width: u16, theme: &Theme) -> Option<Line<'static>> {
    let label_style = style::muted_style(theme);
    let key_style = mnemonic_key_style(theme);
    if area_width >= 13 {
        Some(
            Line::from(vec![
                Span::styled(" ", label_style),
                Span::styled("+/-", key_style),
                Span::styled(" width ", label_style),
            ])
            .right_aligned(),
        )
    } else if area_width >= 7 {
        Some(
            Line::from(vec![
                Span::styled(" ", label_style),
                Span::styled("+/-", key_style),
                Span::styled(" ", label_style),
            ])
            .right_aligned(),
        )
    } else {
        None
    }
}

fn render_component_list(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    list_state: &mut ListState,
    visible: &[usize],
    child_counts: &HashMap<&str, usize>,
    depths: &HashMap<&str, usize>,
) {
    let title = match app.filter {
        ListFilter::All => " Components ",
        ListFilter::GapsOnly => " Components [GAPS] ",
    };

    let mut block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(style::panel_border_style(
            &app.theme,
            app.focus == FocusColumn::List,
        ))
        .style(style::base_style(&app.theme));
    if let Some(hint) = width_border_hint(area.width, &app.theme) {
        block = block.title_bottom(hint);
    }

    if visible.is_empty() {
        list_state.select(None);
        let empty = Paragraph::new(" (no components) ")
            .style(style::muted_style(&app.theme))
            .block(block);
        frame.render_widget(empty, area);
        return;
    }

    let selected = app.selected_index.min(visible.len() - 1);
    list_state.select(Some(selected));

    let inner_width = usize::from(area.width.saturating_sub(2));
    let items: Vec<ListItem> = visible
        .iter()
        .enumerate()
        .filter_map(|(row_idx, &comp_idx)| {
            let comp = app.project.components.get(comp_idx)?;
            let status = compute_card_status(comp);
            let glyph = style::status_glyph(status);
            let progress = task_progress(comp);
            let depth = depths.get(comp.id.as_str()).copied().unwrap_or(0);
            let indent = if depth > 0 {
                format!("{}└─ ", "  ".repeat(depth))
            } else {
                String::new()
            };
            let has_children = child_counts.get(comp.id.as_str()).copied().unwrap_or(0) > 0;
            let expand_prefix = if has_children {
                if app.is_expanded(&comp.id) {
                    "▾ "
                } else {
                    "▸ "
                }
            } else {
                ""
            };
            let safe_name = sanitize_display_text(&comp.name);
            let label = format_component_list_label(
                &indent,
                expand_prefix,
                glyph,
                &safe_name,
                progress.complete,
                progress.total,
                inner_width,
            );
            let item_style = if row_idx == selected {
                style::selected_row_style(&app.theme)
            } else {
                Style::default().fg(style::card_border_color(&app.theme, status))
            };
            Some(ListItem::new(label).style(item_style))
        })
        .collect();

    let list = List::new(items)
        .block(block)
        .style(style::base_style(&app.theme));
    frame.render_stateful_widget(list, area, list_state);
}

fn render_detail_panel(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    visible: &[usize],
    child_counts: &HashMap<&str, usize>,
    detail_scroll: &mut u16,
    last_detail_max_scroll: &mut Option<u16>,
) {
    let mut block = Block::default()
        .title(" Component Details ")
        .borders(Borders::ALL)
        .border_style(style::panel_border_style(
            &app.theme,
            app.focus == FocusColumn::Detail,
        ))
        .style(style::base_style(&app.theme));
    if let Some(hint) = width_border_hint(area.width, &app.theme) {
        block = block.title_bottom(hint);
    }

    let Some(comp) = visible
        .get(app.selected_index)
        .and_then(|&idx| app.project.components.get(idx))
    else {
        *last_detail_max_scroll = Some(0);
        *detail_scroll = 0;
        let empty = Paragraph::new("Select a component to inspect details.")
            .style(style::muted_style(&app.theme))
            .wrap(Wrap { trim: false })
            .block(block);
        frame.render_widget(empty, area);
        return;
    };

    let status = compute_card_status(comp);
    let archetype = archetype_for(comp.kind);
    let path_display = comp
        .relative_path
        .as_deref()
        .map(sanitize_display_text)
        .unwrap_or_else(|| "-".to_string());
    let tags_display = if comp.tags.is_empty() {
        "-".to_string()
    } else {
        sanitize_display_text(&comp.tags.join(", "))
    };

    let heading_style = Style::default()
        .fg(style::to_color(app.theme.palette.accent))
        .add_modifier(Modifier::BOLD);
    let base = style::base_style(&app.theme);
    let muted = style::muted_style(&app.theme);

    let mut lines: Vec<Line> = vec![
        Line::from(Span::styled(
            format!(
                "Name: {} ({})",
                sanitize_display_text(&comp.name),
                sanitize_display_text(&comp.id)
            ),
            base.add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!(
                "Archetype: {} | Status: {:?} | Grid: ({}, {})",
                archetype.label, status, comp.position.col, comp.position.row
            ),
            Style::default().fg(style::card_border_color(&app.theme, status)),
        )),
    ];
    if let Some(pid) = comp.parent_id.as_deref() {
        lines.push(Line::from(Span::styled(
            format!("Parent: {}", sanitize_display_text(pid)),
            base,
        )));
    }
    lines.push(Line::from(Span::styled(
        format!("Path: {path_display}"),
        base,
    )));
    lines.push(Line::from(Span::styled(
        format!("Tags: {tags_display}"),
        base,
    )));
    lines.push(Line::from(Span::styled(
        format!("Description: {}", sanitize_display_text(&comp.description)),
        base,
    )));

    let sub_count = child_counts.get(comp.id.as_str()).copied().unwrap_or(0);
    lines.push(Line::from(""));
    if sub_count == 0 {
        lines.push(Line::from(Span::styled("Sub-components:", heading_style)));
        lines.push(Line::from(Span::styled("  (none)", muted)));
    } else {
        let sub_state = if app.is_expanded(&comp.id) {
            "[expanded]"
        } else {
            "[collapsed]"
        };
        lines.push(Line::from(Span::styled(
            format!("Sub-components: {sub_state}"),
            heading_style,
        )));
        for child in app
            .project
            .components
            .iter()
            .filter(|c| c.parent_id.as_deref() == Some(comp.id.as_str()))
        {
            lines.push(Line::from(Span::styled(
                format!(
                    "  {} ({})",
                    sanitize_display_text(&child.name),
                    sanitize_display_text(&child.id)
                ),
                base,
            )));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled("Connections:", heading_style)));

    let mut has_connections = false;
    for conn in &app.project.config.connections {
        if conn.from == comp.id {
            has_connections = true;
            lines.push(Line::from(Span::styled(
                format!("  -> {} [{:?}]", sanitize_display_text(&conn.to), conn.kind),
                base,
            )));
        }
        if conn.to == comp.id {
            has_connections = true;
            lines.push(Line::from(Span::styled(
                format!(
                    "  <- {} [{:?}]",
                    sanitize_display_text(&conn.from),
                    conn.kind
                ),
                base,
            )));
        }
    }
    if !has_connections {
        lines.push(Line::from(Span::styled("  (none)", muted)));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled("Features:", heading_style)));
    if comp.features.is_empty() {
        lines.push(Line::from(Span::styled("  (none)", muted)));
    } else {
        for feature in &comp.features {
            let state = if feature.pushed {
                "[pushed]"
            } else {
                "[local]"
            };
            lines.push(Line::from(Span::styled(
                format!("  {state} {}", sanitize_display_text(&feature.title)),
                base,
            )));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled("External Tasks:", heading_style)));
    if comp.external_tasks.is_empty() {
        lines.push(Line::from(Span::styled("  (none)", muted)));
    } else {
        for task in &comp.external_tasks {
            lines.push(Line::from(Span::styled(
                format!(
                    "  [{:?}] {} {}",
                    task.status,
                    sanitize_display_text(&task.external_id),
                    sanitize_display_text(&task.title)
                ),
                base,
            )));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled("Specification:", heading_style)));
    if comp.markdown_body.is_empty() {
        lines.push(Line::from(Span::styled("  (none)", muted)));
    } else {
        for md_line in comp.markdown_body.lines() {
            let clean_line = sanitize_display_text(md_line);
            let line_style = style::markdown_line_style(&app.theme, &clean_line);
            lines.push(Line::from(Span::styled(clean_line, line_style)));
        }
    }

    let inner_width = area.width.saturating_sub(2);
    let inner_height = usize::from(area.height.saturating_sub(2));
    let total_lines = usize::from(wrapped_line_count(&lines, inner_width));
    let max_scroll = u16::try_from(total_lines.saturating_sub(inner_height)).unwrap_or(u16::MAX);
    *last_detail_max_scroll = Some(max_scroll);
    *detail_scroll = (*detail_scroll).min(max_scroll);

    let detail = Paragraph::new(lines)
        .style(base)
        .wrap(Wrap { trim: false })
        .scroll((*detail_scroll, 0))
        .block(block);
    frame.render_widget(detail, area);
}

fn render_footer(frame: &mut Frame, area: Rect, app: &App) {
    let label_style = style::muted_style(&app.theme);
    let key_style = mnemonic_key_style(&app.theme);
    let quit_key_style = key_style.add_modifier(Modifier::BOLD);
    let quit_label_style = label_style.add_modifier(Modifier::BOLD);

    let left_item: &[(&str, bool)] = &[(" ", false), ("Tab", true), (" focus", false)];
    let card_items: &[&[(&str, bool)]] = &[
        &[("n", true), ("ew", false)],
        &[("e", true), ("dit", false)],
        &[("v", true), ("iew MD", false)],
        &[("m", true), ("ove", false)],
    ];
    let edge_items: &[&[(&str, bool)]] = &[
        &[("c", true), ("onn", false)],
        &[("a", true), ("dd sub", false)],
        &[("E", true), ("dit edge", false)],
    ];

    let max_width = usize::from(area.width);
    let left_w: usize = left_item.iter().map(|(t, _)| t.chars().count()).sum();
    let right_w: usize = 5; // "quit "

    let mut spans: Vec<Span<'static>> = Vec::new();
    push_mnemonic_item(&mut spans, left_item, key_style, label_style);

    if max_width >= left_w + right_w {
        let avail = max_width - left_w - right_w;
        let middle_budget = avail.saturating_sub(2);
        let mut middle_spans: Vec<Span<'static>> = Vec::new();
        let mut middle_w: usize = 0;

        let mut all_middle: Vec<(&[(&str, bool)], usize)> = Vec::new();
        for (idx, item) in card_items.iter().enumerate() {
            let sep = if idx == 0 { 0 } else { 2 };
            all_middle.push((*item, sep));
        }
        for (idx, item) in edge_items.iter().enumerate() {
            let sep = if idx == 0 { 3 } else { 2 };
            all_middle.push((*item, sep));
        }

        for (item, sep_w) in all_middle {
            let item_w: usize = item.iter().map(|(t, _)| t.chars().count()).sum();
            let actual_sep = if middle_w == 0 { 0 } else { sep_w };
            if middle_w + actual_sep + item_w > middle_budget {
                break;
            }
            if actual_sep > 0 {
                middle_spans.push(Span::styled(" ".repeat(actual_sep), label_style));
                middle_w += actual_sep;
            }
            push_mnemonic_item(&mut middle_spans, item, key_style, label_style);
            middle_w += item_w;
        }

        let pad_total = avail.saturating_sub(middle_w);
        let pad_left = pad_total / 2;
        let pad_right = pad_total - pad_left;

        if pad_left > 0 {
            spans.push(Span::styled(" ".repeat(pad_left), label_style));
        }
        spans.extend(middle_spans);
        if pad_right > 0 {
            spans.push(Span::styled(" ".repeat(pad_right), label_style));
        }
        spans.push(Span::styled("q", quit_key_style));
        spans.push(Span::styled("uit", quit_label_style));
        spans.push(Span::styled(" ", label_style));
    }

    let footer = Paragraph::new(Line::from(spans)).style(label_style);
    frame.render_widget(footer, area);
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let w = width.min(area.width);
    let h = height.min(area.height);
    let x = area.x.saturating_add(area.width.saturating_sub(w) / 2);
    let y = area.y.saturating_add(area.height.saturating_sub(h) / 2);
    Rect::new(x, y, w, h)
}

fn wrapped_line_count(lines: &[Line<'_>], inner_width: u16) -> u16 {
    let max_w = usize::from(inner_width);
    if max_w == 0 {
        return u16::try_from(lines.len()).unwrap_or(u16::MAX);
    }
    let mut total: usize = 0;
    for line in lines {
        let line_w = line.width();
        if line_w <= max_w {
            total = total.saturating_add(1);
            continue;
        }
        let text: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
        let mut cur_w = 0usize;
        let mut rows = 1usize;
        for segment in text.split_inclusive(char::is_whitespace) {
            let seg_w = Line::from(segment).width();
            if cur_w == 0 {
                if seg_w <= max_w {
                    cur_w = seg_w;
                } else {
                    rows = rows.saturating_add(seg_w.saturating_sub(1) / max_w);
                    cur_w = ((seg_w - 1) % max_w) + 1;
                }
            } else if cur_w + seg_w <= max_w {
                cur_w += seg_w;
            } else {
                rows = rows.saturating_add(1);
                if seg_w <= max_w {
                    cur_w = seg_w;
                } else {
                    rows = rows.saturating_add(seg_w.saturating_sub(1) / max_w);
                    cur_w = ((seg_w - 1) % max_w) + 1;
                }
            }
        }
        total = total.saturating_add(rows);
    }
    u16::try_from(total).unwrap_or(u16::MAX)
}

fn truncate_text(text: &str, max_width: usize) -> String {
    if Line::from(text).width() <= max_width {
        return text.to_string();
    }
    if max_width == 0 {
        return String::new();
    }
    if max_width == 1 {
        return "…".to_string();
    }
    let target = max_width - 1;
    let mut out = String::new();
    let mut used = 0usize;
    for ch in text.chars() {
        let ch_w = Line::from(ch.to_string()).width();
        if used + ch_w > target {
            break;
        }
        out.push(ch);
        used += ch_w;
    }
    out.push('…');
    out
}

fn fit_display_width(text: &str, width: usize) -> String {
    let truncated = truncate_text(text, width);
    let display_width = Line::from(truncated.as_str()).width();
    if display_width < width {
        format!("{truncated}{}", " ".repeat(width - display_width))
    } else {
        truncated
    }
}

fn modal_field_line(label: &str, value: &str, active: bool, theme: &Theme) -> Line<'static> {
    let prefix = if active { "> " } else { "  " };
    let field_style = if active {
        style::selected_row_style(theme)
    } else {
        style::base_style(theme)
    };
    let safe_value = sanitize_display_text(value);
    Line::from(Span::styled(
        format!("{prefix}{label}: {safe_value}"),
        field_style,
    ))
}

fn render_modal(
    frame: &mut Frame,
    area: Rect,
    modal: &ModalState,
    theme: &Theme,
    current_theme: &str,
) {
    let base = style::base_style(theme);
    let muted = style::muted_style(theme);
    let heading_style = Style::default()
        .fg(style::to_color(theme.palette.accent))
        .add_modifier(Modifier::BOLD);
    let error_style = Style::default()
        .fg(style::to_color(theme.palette.alert_error))
        .add_modifier(Modifier::BOLD);

    let mut lines: Vec<Line> = Vec::new();
    let error_text = match modal {
        ModalState::NewComponent(form) => {
            if let Some(pid) = &form.parent_id {
                lines.push(Line::from(Span::styled(
                    format!("  Parent: {}", sanitize_display_text(pid)),
                    muted,
                )));
            }
            lines.push(modal_field_line(
                "ID",
                &form.id,
                form.active_field == 0,
                theme,
            ));
            lines.push(modal_field_line(
                "Name",
                &form.name,
                form.active_field == 1,
                theme,
            ));
            lines.push(modal_field_line(
                "Archetype",
                &format!("< {} >", form.selected_archetype().label),
                form.active_field == 2,
                theme,
            ));
            form.error.as_deref()
        }
        ModalState::EditComponent(form) => {
            lines.push(Line::from(Span::styled(
                format!("  ID: {}", sanitize_display_text(&form.component_id)),
                muted,
            )));
            lines.push(modal_field_line(
                "Name",
                &form.name,
                form.active_field == 0,
                theme,
            ));
            lines.push(modal_field_line(
                "Archetype",
                &format!("< {} >", form.selected_archetype().label),
                form.active_field == 1,
                theme,
            ));
            lines.push(modal_field_line(
                "Description",
                &form.description,
                form.active_field == 2,
                theme,
            ));
            lines.push(modal_field_line(
                "Path",
                &form.relative_path,
                form.active_field == 3,
                theme,
            ));
            lines.push(modal_field_line(
                "Tags",
                &form.tags,
                form.active_field == 4,
                theme,
            ));
            lines.push(modal_field_line(
                "Add Feature",
                &form.new_feature,
                form.active_field == 5,
                theme,
            ));
            lines.push(modal_field_line(
                "Add Sub-component",
                &form.new_sub_component,
                form.active_field == 6,
                theme,
            ));
            form.error.as_deref()
        }
        ModalState::EditConnection(form) => {
            let max_text_w = usize::from(area.width.saturating_sub(4)).clamp(20, 74);
            if form.candidates.len() > 1 {
                let counter = format!(
                    "({}/{})",
                    form.selected_candidate + 1,
                    form.candidates.len()
                );
                lines.push(Line::from(Span::styled(
                    format!(
                        "  Connection {counter} [{}]",
                        edge_kind_label(form.original_kind)
                    ),
                    heading_style,
                )));
            }
            let preview = sanitize_display_text(&edge_relationship_preview(
                &form.from,
                &form.to,
                form.selected_kind(),
            ));
            let edge_prefix = "  Edge: ";
            let truncated_preview = truncate_text(
                &preview,
                max_text_w.saturating_sub(edge_prefix.chars().count()),
            );
            lines.push(Line::from(Span::styled(
                format!("{edge_prefix}{truncated_preview}"),
                muted,
            )));
            lines.push(modal_field_line(
                "Kind",
                &format!("< {} >", edge_kind_label(form.selected_kind())),
                form.active_field == 0,
                theme,
            ));
            let label_prefix_w = "> Label: ".chars().count();
            let truncated_label = truncate_text(
                &sanitize_display_text(&form.label),
                max_text_w.saturating_sub(label_prefix_w),
            );
            lines.push(modal_field_line(
                "Label",
                &truncated_label,
                form.active_field == 1,
                theme,
            ));
            form.error.as_deref()
        }
        ModalState::Help => {
            type HelpRows = &'static [(&'static str, bool)];
            let (left_col_width, left_rows, right_rows): (usize, HelpRows, HelpRows) =
                if area.width < 80 {
                    (
                        28,
                        &[
                            (" Navigation", true),
                            (" Tab/S-Tab  Cycle focus", false),
                            (" hjkl/Arr   Move / Scroll", false),
                            (" f          Gaps Only filter", false),
                            (" Spc/Enter  Expand/collapse", false),
                            (" Editing & Canvas", true),
                            (" n  New component", false),
                            (" a  Add sub-comp", false),
                            (" e  Edit component", false),
                            (" E  Edit edge", false),
                            (" d  Delete component", false),
                            (" D  Delete edge", false),
                            (" m  Move card mode", false),
                            (" c  Connect (A depends on B)", false),
                            (" v  Edit Markdown", false),
                        ],
                        &[
                            ("Zoom & Width", true),
                            ("+ / =  Zoom in / widen", false),
                            ("-      Zoom out/narrow", false),
                            ("Sync & Display", true),
                            ("r / S  Pull sync status", false),
                            ("p      Push selected", false),
                            ("t      Switch RON theme", false),
                            ("s      Settings", false),
                            ("^L/F5  Refresh view", false),
                            ("General", true),
                            ("?      Toggle help", false),
                            ("Esc    Cancel mode", false),
                            ("Enter  Confirm connect", false),
                            ("q      Quit", false),
                            ("Ctrl+C Force quit", false),
                        ],
                    )
                } else {
                    (
                        34,
                        &[
                            (" Navigation", true),
                            (" Tab / Shift+Tab  Cycle focus", false),
                            (" hjkl / Arrows    Move / Scroll", false),
                            (" f                Gaps Only filter", false),
                            (" Space / Enter    Expand/collapse", false),
                            (" Editing & Canvas", true),
                            (" n     New component", false),
                            (" a     Add sub-comp", false),
                            (" e     Edit component", false),
                            (" E     Edit edge", false),
                            (" d     Delete component", false),
                            (" D     Delete edge", false),
                            (" m     Move card mode", false),
                            (" c     Connect (A depends on B)", false),
                            (" v     Edit Markdown", false),
                        ],
                        &[
                            ("Zoom & Width", true),
                            ("+ / =  Zoom in / widen pane", false),
                            ("-      Zoom out / narrow pane", false),
                            ("Sync & Display", true),
                            ("r / S  Pull status from active adapters", false),
                            ("p      Push selected component", false),
                            ("t      Switch RON theme", false),
                            ("s      Settings", false),
                            ("^L/F5  Refresh view", false),
                            ("General", true),
                            ("?      Toggle this keyboard help", false),
                            ("Esc    Cancel current mode", false),
                            ("Enter  Confirm connect target", false),
                            ("q      Quit", false),
                            ("Ctrl+C Force quit", false),
                        ],
                    )
                };

            let total_rows = left_rows.len().max(right_rows.len());
            for row_idx in 0..total_rows {
                let left = left_rows.get(row_idx).copied();
                let right = right_rows.get(row_idx).copied();
                match (left, right) {
                    (Some((l_text, l_heading)), Some((r_text, r_heading))) => {
                        let l_style = if l_heading { heading_style } else { base };
                        let r_style = if r_heading { heading_style } else { base };
                        lines.push(Line::from(vec![
                            Span::styled(fit_display_width(l_text, left_col_width), l_style),
                            Span::styled("  ", base),
                            Span::styled(r_text, r_style),
                        ]));
                    }
                    (Some((l_text, l_heading)), None) => {
                        let l_style = if l_heading { heading_style } else { base };
                        lines.push(Line::from(Span::styled(l_text, l_style)));
                    }
                    (None, Some((r_text, r_heading))) => {
                        let r_style = if r_heading { heading_style } else { base };
                        lines.push(Line::from(vec![
                            Span::styled(" ".repeat(left_col_width + 2), base),
                            Span::styled(r_text, r_style),
                        ]));
                    }
                    (None, None) => {}
                }
            }
            None
        }
        ModalState::Settings(form) => {
            for (idx, item) in form.items.iter().enumerate() {
                let is_selected = idx == form.selected_index;
                let prefix = if is_selected { "  > " } else { "    " };
                let label = match item {
                    SettingsItem::Theme => {
                        format!("Theme: {}", sanitize_display_text(current_theme))
                    }
                };
                let row_style = if is_selected {
                    style::selected_row_style(theme)
                } else {
                    base
                };
                lines.push(Line::from(Span::styled(
                    format!("{prefix}{label}"),
                    row_style,
                )));
            }
            form.error.as_deref()
        }
        ModalState::ThemeSwitcher(form) => {
            if form.themes.is_empty() {
                lines.push(Line::from(Span::styled("  (no themes found)", muted)));
            } else {
                for (idx, theme_name) in form.themes.iter().enumerate() {
                    let is_selected = idx == form.selected_index;
                    let is_active = theme_name == current_theme;
                    let prefix = if is_selected { "> " } else { "  " };
                    let suffix = if is_active { " [active]" } else { "" };
                    let row_style = if is_selected {
                        style::selected_row_style(theme)
                    } else {
                        base
                    };
                    lines.push(Line::from(Span::styled(
                        format!("{prefix}{}{suffix}", sanitize_display_text(theme_name)),
                        row_style,
                    )));
                }
            }
            form.error.as_deref()
        }
        ModalState::ConfirmDelete(form) => {
            match &form.target {
                ConfirmDeleteTarget::Component {
                    id,
                    name,
                    affected_connections,
                } => {
                    lines.push(Line::from(Span::styled(
                        format!(
                            "  Delete component '{}' ({})?",
                            sanitize_display_text(name),
                            sanitize_display_text(id)
                        ),
                        base.add_modifier(Modifier::BOLD),
                    )));
                    if *affected_connections > 0 {
                        let noun = if *affected_connections == 1 {
                            "connection"
                        } else {
                            "connections"
                        };
                        lines.push(Line::from(Span::styled(
                            format!(
                                "  Warning: {affected_connections} {noun} will also be removed."
                            ),
                            error_style,
                        )));
                    }
                }
                ConfirmDeleteTarget::Connection {
                    from,
                    to,
                    kind,
                    candidates,
                    selected_candidate,
                } => {
                    let max_text_w = usize::from(area.width.saturating_sub(4)).clamp(20, 74);
                    if candidates.len() > 1 {
                        let counter = format!("({}/{})", selected_candidate + 1, candidates.len());
                        let kind_tag = kind
                            .map(|k| format!(" [{}]", edge_kind_label(k)))
                            .unwrap_or_default();
                        lines.push(Line::from(Span::styled(
                            format!("  Connection {counter}{kind_tag}"),
                            heading_style,
                        )));
                    }
                    let prompt = format!(
                        "Delete connection '{} -> {}'?",
                        sanitize_display_text(from),
                        sanitize_display_text(to)
                    );
                    let truncated_prompt = truncate_text(&prompt, max_text_w.saturating_sub(2));
                    lines.push(Line::from(Span::styled(
                        format!("  {truncated_prompt}"),
                        base.add_modifier(Modifier::BOLD),
                    )));
                }
            }
            form.error.as_deref()
        }
    };

    if let Some(err) = error_text {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            format!("  Error: {}", sanitize_display_text(err)),
            error_style,
        )));
    }

    let footer_hint = match modal {
        ModalState::Help => "[Esc/?/Enter/q] Close",
        ModalState::Settings(_) => "  [↑/↓] Select  [Enter] Open  [Esc] Cancel",
        ModalState::ThemeSwitcher(_) => "  [↑/↓] Select  [Enter] Apply  [Esc] Cancel",
        ModalState::ConfirmDelete(form) => match &form.target {
            ConfirmDeleteTarget::Connection { candidates, .. } if candidates.len() > 1 => {
                "  [↑/↓] Select  [Enter/y] Confirm Delete  [Esc/n] Cancel"
            }
            _ => "  [Enter/y] Confirm Delete  [Esc/n] Cancel",
        },
        ModalState::EditConnection(form) if form.candidates.len() > 1 => {
            if form.active_field == 1 {
                "  [PgUp/PgDn] Edge  [Tab] Field  [Enter] Save  [Esc] Cancel"
            } else {
                "  [[/]/PgUp/PgDn] Edge  [Tab] Field  [←/→] Kind  [Enter] Save  [Esc] Cancel"
            }
        }
        ModalState::NewComponent(_)
        | ModalState::EditComponent(_)
        | ModalState::EditConnection(_) => "  [Tab] Field  [←/→] Cycle  [Enter] Save  [Esc] Cancel",
    };

    lines.push(Line::from(""));
    let footer_line = match modal {
        ModalState::Help => Line::from(Span::styled(footer_hint, muted)).centered(),
        _ => Line::from(Span::styled(footer_hint, muted)),
    };
    lines.push(footer_line);

    let max_line_width = lines.iter().map(Line::width).max().unwrap_or(0);
    let content_width = u16::try_from(max_line_width.saturating_add(4)).unwrap_or(u16::MAX);
    let max_popup_width = if area.width > 2 {
        area.width.saturating_sub(2)
    } else {
        area.width
    };
    let popup_width = ((u32::from(area.width) * 60 / 100) as u16)
        .max(content_width)
        .clamp(54, 78)
        .min(max_popup_width);
    let popup_inner_width = popup_width.saturating_sub(2);
    let popup_height = wrapped_line_count(&lines, popup_inner_width)
        .saturating_add(2)
        .min(area.height);
    let popup_area = centered_rect(popup_width, popup_height, area);

    let block = Block::default()
        .title(format!(" {} ", modal.title()))
        .borders(Borders::ALL)
        .border_style(style::panel_border_style(theme, true))
        .style(base);

    let content = Paragraph::new(lines)
        .style(base)
        .wrap(Wrap { trim: false })
        .block(block);

    frame.render_widget(Clear, popup_area);
    frame.render_widget(Block::default().style(base), popup_area);
    frame.render_widget(content, popup_area);
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    use super::*;
    use crate::model::{
        Component, ComponentKind, ExternalTaskRef, GridConfig, GridPos, Project, ProjectConfig,
        TaskStatus,
    };
    use crate::theme::default_theme;

    fn make_test_app() -> App {
        let view_box = Component {
            id: "view_box".to_string(),
            name: "view_box".to_string(),
            kind: ComponentKind::UiView,
            parent_id: None,
            description: "Primary viewport".to_string(),
            relative_path: Some("src/view_box.rs".to_string()),
            position: GridPos { col: 0, row: 0 },
            tags: vec!["ui".to_string()],
            tech_stack: Vec::new(),
            files: Vec::new(),
            flags: Vec::new(),
            features: Vec::new(),
            external_tasks: Vec::new(),
            markdown_body: "# Overview\nRender viewport".to_string(),
        };

        let core_bus = Component {
            id: "core_bus".to_string(),
            name: "core_bus".to_string(),
            kind: ComponentKind::ServiceCore,
            parent_id: None,
            description: "Event bus".to_string(),
            relative_path: Some("src/core_bus.rs".to_string()),
            position: GridPos { col: 1, row: 0 },
            tags: vec!["core".to_string()],
            tech_stack: Vec::new(),
            files: Vec::new(),
            flags: Vec::new(),
            features: Vec::new(),
            external_tasks: vec![ExternalTaskRef {
                external_id: "TASK-1".to_string(),
                title: "Implement bus".to_string(),
                status: TaskStatus::Complete,
            }],
            markdown_body: String::new(),
        };

        let project = Project {
            config: ProjectConfig {
                name: "Example Project".to_string(),
                description: "UI layout test".to_string(),
                theme: "crt_amber".to_string(),
                active_adapters: Vec::new(),
                grid: GridConfig::default(),
                connections: Vec::new(),
            },
            components: vec![view_box, core_bus],
        };

        let theme = default_theme().unwrap();
        App::new(PathBuf::from("/tmp/example-project"), project, theme)
    }

    fn render_to_string(app: &mut App) -> String {
        let backend = TestBackend::new(120, 35);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| render(frame, app)).unwrap();
        let buffer = terminal.backend().buffer();
        let mut text = String::new();
        for y in 0..buffer.area.height {
            for x in 0..buffer.area.width {
                text.push_str(buffer[(x, y)].symbol());
            }
            text.push('\n');
        }
        text
    }

    #[test]
    fn render_three_column_layout_displays_header_list_and_details() {
        let mut app = make_test_app();
        let text = render_to_string(&mut app);

        assert!(text.contains("ROCKET BENCH"));
        assert!(text.contains("GAPS: 1"));
        assert!(text.contains("Components"));
        assert!(text.contains("Snap Grid"));
        assert!(text.contains("Component Details"));
        assert!(text.contains("view_box"));
        assert!(text.contains("view MD"));
        assert!(!text.contains("[v] Edit MD"));
    }

    #[test]
    fn render_gaps_filter_hides_tracked_component() {
        let mut app = make_test_app();
        app.toggle_gaps_filter();
        let text = render_to_string(&mut app);

        assert!(text.contains("Components [GAPS]"));
        assert!(text.contains("view_box"));
        assert!(!text.contains("core_bus"));
    }

    #[test]
    fn render_canvas_column_displays_connected_cards_progress_and_arrow() {
        use crate::model::{Connection, EdgeKind};

        let mut app = make_test_app();
        app.project.config.connections.push(Connection {
            from: "view_box".to_string(),
            to: "core_bus".to_string(),
            kind: EdgeKind::DependsOn,
            label: None,
        });

        let text = render_to_string(&mut app);

        assert!(text.contains("view_box"));
        assert!(text.contains("core_bus"));
        assert!(text.contains("Tasks 0/0"));
        assert!(text.contains("Tasks 1/1"));
        assert!(text.contains('>'));
    }

    #[test]
    fn render_modal_overlay_displays_title_fields_error_and_hints() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

        let mut app = make_test_app();
        app.handle_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE));
        // Trigger validation error on empty submission
        app.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));

        let text = render_to_string(&mut app);

        assert!(text.contains("New Component"));
        assert!(text.contains("ID:"));
        assert!(text.contains("Name:"));
        assert!(text.contains("Archetype:"));
        assert!(text.contains("Error:"));
        assert!(text.contains("Tab"));
        assert!(text.contains("←/→"));
        assert!(text.contains("Enter"));
        assert!(text.contains("Esc"));
    }

    #[test]
    fn render_pans_viewport_to_offscreen_selected_component() {
        let mut app = make_test_app();
        app.project.components.push(Component {
            id: "far_node".to_string(),
            name: "Far Outpost".to_string(),
            kind: ComponentKind::ServiceCore,
            parent_id: None,
            description: "Remote grid card".to_string(),
            relative_path: Some("src/far_node.rs".to_string()),
            position: GridPos { col: 4, row: 2 },
            tags: Vec::new(),
            tech_stack: Vec::new(),
            files: Vec::new(),
            flags: Vec::new(),
            features: Vec::new(),
            external_tasks: Vec::new(),
            markdown_body: String::new(),
        });
        app.selected_index = 2;
        assert_eq!(app.viewport.scroll_col, 0);
        assert_eq!(app.viewport.scroll_row, 0);

        let text = render_to_string(&mut app);

        assert!(app.viewport.scroll_col > 0 || app.viewport.scroll_row > 0);
        assert!(text.contains("Far Outpost"));
    }

    #[test]
    fn render_modal_handles_wide_terminal_without_overflow() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

        let mut app = make_test_app();
        app.handle_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE));

        let backend = TestBackend::new(1200, 35);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| render(frame, &mut app)).unwrap();
    }

    #[test]
    fn render_help_and_theme_switcher_modals_display_entries_and_footer_hints() {
        let mut app = make_test_app();
        let base_text = render_to_string(&mut app);
        assert!(base_text.contains("view MD"));
        assert!(base_text.contains("r/S sync"));
        assert!(base_text.contains("push"));
        assert!(!base_text.contains("theme"));
        assert!(base_text.contains("? help"));
        assert!(!base_text.contains("[v] Edit MD"));
        assert!(!base_text.contains("[r/S] Sync"));

        // Help modal
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        app.handle_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE));
        let help_text = render_to_string(&mut app);
        assert!(help_text.contains("Keyboard Help"));
        assert!(help_text.contains("Tab / Shift+Tab"));
        assert!(help_text.contains("hjkl / Arrows"));
        assert!(help_text.contains("Switch RON theme"));
        assert!(help_text.contains("Pull status from active adapters"));
        assert!(help_text.contains("Push selected component"));

        // Theme switcher modal
        app.modal = Some(ModalState::theme_switcher(
            vec!["amber_alt".to_string(), "crt_amber".to_string()],
            "crt_amber",
        ));
        let theme_text = render_to_string(&mut app);
        assert!(theme_text.contains("Switch Theme"));
        assert!(theme_text.contains("amber_alt"));
        assert!(theme_text.contains("crt_amber [active]"));
        assert!(theme_text.contains("[↑/↓] Select  [Enter] Apply  [Esc] Cancel"));
    }

    #[test]
    fn render_footer_uses_real_case_underlined_mnemonics_and_fits_80_cols() {
        let mut app = make_test_app();

        for (w, h) in [(120u16, 30u16), (80u16, 24u16)] {
            let backend = TestBackend::new(w, h);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal.draw(|frame| render(frame, &mut app)).unwrap();
            let buf = terminal.backend().buffer();

            let row_text = |y: u16| -> String { (0..w).map(|x| buf[(x, y)].symbol()).collect() };
            let row_underlined = |y: u16| -> String {
                (0..w)
                    .filter(|&x| buf[(x, y)].modifier.contains(Modifier::UNDERLINED))
                    .map(|x| buf[(x, y)].symbol())
                    .collect()
            };

            let utility_row = row_text(0);
            let utility_u = row_underlined(0);
            assert!(!utility_row.contains('['));
            assert!(!utility_row.contains(']'));
            assert!(utility_row.contains("r/S sync"));
            assert!(utility_row.contains("push"));
            assert!(utility_row.contains("settings"));
            assert!(utility_row.contains("? help"));
            assert!(utility_u.contains('r'));
            assert!(utility_u.contains('S'));
            assert!(utility_u.contains('p'));
            assert!(utility_u.contains('s'));
            assert!(utility_u.contains('?'));

            let header_row = row_text(1);
            assert!(!header_row.contains("r/S sync"));
            assert!(!header_row.contains("push"));

            let footer_y = h - 1;
            let footer_row = row_text(footer_y);
            let footer_u = row_underlined(footer_y);
            assert!(!footer_row.contains('['));
            assert!(!footer_row.contains(']'));
            assert!(footer_row.contains("Tab focus"));
            assert!(footer_row.contains("new"));
            assert!(footer_row.contains("edit"));
            assert!(footer_row.contains("view MD"));
            assert!(footer_row.contains("move"));
            assert!(footer_row.contains("conn"));
            assert!(footer_row.contains("add sub"));
            assert!(footer_row.contains("Edit edge"));
            assert!(footer_row.trim_end().ends_with("quit"));
            assert!(footer_u.contains("Tab"));
            assert!(footer_u.contains('n'));
            assert!(footer_u.contains('e'));
            assert!(footer_u.contains('v'));
            assert!(footer_u.contains('m'));
            assert!(footer_u.contains('c'));
            assert!(footer_u.contains('a'));
            assert!(footer_u.contains('E'));
            assert!(footer_u.contains('q'));
        }
    }

    #[test]
    fn render_reorganized_keybind_bars_across_header_canvas_and_footer() {
        let mut app = make_test_app();

        for (w, h) in [(80u16, 24u16), (120u16, 30u16)] {
            let backend = TestBackend::new(w, h);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal.draw(|frame| render(frame, &mut app)).unwrap();
            let buf = terminal.backend().buffer();

            let row_text = |y: u16| -> String { (0..w).map(|x| buf[(x, y)].symbol()).collect() };

            // 1. Top utility row (y = 0): r/S sync, push, settings, ? help right-aligned inline
            let utility_row = row_text(0);
            let sync_pos = utility_row
                .find("r/S sync")
                .expect("expected 'r/S sync' in top utility row");
            let push_pos = utility_row
                .find("push")
                .expect("expected 'push' in top utility row");
            let settings_pos = utility_row
                .find("settings")
                .expect("expected 'settings' in top utility row");
            let help_pos = utility_row
                .find("? help")
                .expect("expected '? help' in top utility row");
            assert!(
                sync_pos > usize::from(w) / 2,
                "expected 'r/S sync' right-aligned at {w}x{h}, got: {utility_row:?}"
            );
            assert!(
                sync_pos < push_pos && push_pos < settings_pos && settings_pos < help_pos,
                "expected strict left-to-right order in top utility row at {w}x{h}, got: {utility_row:?}"
            );
            assert!(
                utility_row.trim_end().ends_with("? help"),
                "expected '? help' far right at {w}x{h}, got: {utility_row:?}"
            );

            // 2. ROCKET BENCH header row (y = 1): title, MODE & GAPS intact, no r/S sync or push
            let header_row = row_text(1);
            assert!(
                header_row.contains("ROCKET BENCH :: Example Project"),
                "expected project title intact at {w}x{h}, got: {header_row:?}"
            );
            assert!(
                header_row.contains("MODE: Navigate"),
                "expected MODE intact at {w}x{h}, got: {header_row:?}"
            );
            assert!(
                header_row.contains("GAPS: 1"),
                "expected GAPS count intact at {w}x{h}, got: {header_row:?}"
            );
            assert!(
                !header_row.contains("r/S sync") && !header_row.contains("push"),
                "expected 'r/S sync' and 'push' absent from header row at {w}x{h}, got: {header_row:?}"
            );

            // 3. Snap Grid border: top title visible, +/- zoom and filter on Snap Grid border
            let cols = column_layout(Rect::new(0, 3, w, h - 4));
            let list_rect = cols[0];
            let list_bottom_y = list_rect.y + list_rect.height - 1;
            let list_bottom: String = (list_rect.x..list_rect.x + list_rect.width)
                .map(|x| buf[(x, list_bottom_y)].symbol())
                .collect();
            assert!(
                list_bottom.contains("+/- width"),
                "expected '+/- width' on Components bottom border at {w}x{h}, got: {list_bottom:?}"
            );

            let canvas_rect = cols[1];
            let canvas_top: String = (canvas_rect.x..canvas_rect.x + canvas_rect.width)
                .map(|x| buf[(x, canvas_rect.y)].symbol())
                .collect();
            let canvas_bottom_y = canvas_rect.y + canvas_rect.height - 1;
            let canvas_bottom: String = (canvas_rect.x..canvas_rect.x + canvas_rect.width)
                .map(|x| buf[(x, canvas_bottom_y)].symbol())
                .collect();
            assert!(
                canvas_top.contains("Snap Grid (") && canvas_top.contains("[Compact]"),
                "expected Snap Grid title intact at {w}x{h}, got: {canvas_top:?}"
            );
            let canvas_border = format!("{canvas_top}\n{canvas_bottom}");
            assert!(
                canvas_border.contains("+/- zoom"),
                "expected '+/- zoom' on Snap Grid border at {w}x{h}, got: {canvas_border:?}"
            );
            assert!(
                canvas_border.contains("filter"),
                "expected 'filter' on Snap Grid border at {w}x{h}, got: {canvas_border:?}"
            );

            let detail_rect = cols[2];
            let detail_bottom_y = detail_rect.y + detail_rect.height - 1;
            let detail_bottom: String = (detail_rect.x..detail_rect.x + detail_rect.width)
                .map(|x| buf[(x, detail_bottom_y)].symbol())
                .collect();
            assert!(
                detail_bottom.contains("+/- width"),
                "expected '+/- width' on Component Details bottom border at {w}x{h}, got: {detail_bottom:?}"
            );

            // 4. Bottom footer row: Tab focus left, clustered card/edge actions center, quit far right
            let footer_row = row_text(h - 1);
            let tab_pos = footer_row
                .find("Tab focus")
                .expect("expected 'Tab focus' in footer");
            let new_pos = footer_row.find("new").expect("expected 'new' in footer");
            let edit_pos = footer_row.find("edit").expect("expected 'edit' in footer");
            let view_pos = footer_row
                .find("view MD")
                .expect("expected 'view MD' in footer");
            let move_pos = footer_row.find("move").expect("expected 'move' in footer");
            let conn_pos = footer_row.find("conn").expect("expected 'conn' in footer");
            let sub_pos = footer_row
                .find("add sub")
                .expect("expected 'add sub' in footer");
            let edge_pos = footer_row
                .find("Edit edge")
                .expect("expected 'Edit edge' in footer");
            let quit_pos = footer_row.find("quit").expect("expected 'quit' in footer");

            assert!(tab_pos <= 2, "expected 'Tab focus' on left: {footer_row:?}");
            assert!(
                tab_pos < new_pos
                    && new_pos < edit_pos
                    && edit_pos < view_pos
                    && view_pos < move_pos
                    && move_pos < conn_pos
                    && conn_pos < sub_pos
                    && sub_pos < edge_pos
                    && edge_pos < quit_pos,
                "expected clustered order in footer at {w}x{h}: {footer_row:?}"
            );
            assert!(
                footer_row.trim_end().ends_with("quit"),
                "expected 'quit' right-aligned at {w}x{h}: {footer_row:?}"
            );

            // Relocated hints must not remain in the bottom bar
            for dropped in [
                "settings",
                "? help",
                "r/S sync",
                "push",
                "+/- zoom",
                "+/- width",
                "filter",
            ] {
                assert!(
                    !footer_row.contains(dropped),
                    "expected '{dropped}' removed from bottom footer at {w}x{h}, got: {footer_row:?}"
                );
            }
        }
    }

    #[test]
    fn render_header_preserves_mode_and_gap_alert_on_narrow_and_long_names() {
        use crate::tui::app::InputMode;

        let render_buf = |app: &mut App, w: u16, h: u16| {
            let backend = TestBackend::new(w, h);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal.draw(|frame| render(frame, app)).unwrap();
            terminal.backend().buffer().clone()
        };

        let row_text = |buf: &ratatui::buffer::Buffer, w: u16, y: u16| -> String {
            (0..w).map(|x| buf[(x, y)].symbol()).collect()
        };

        let assert_gaps_alert = |buf: &ratatui::buffer::Buffer,
                                 w: u16,
                                 alert_error: ratatui::style::Color,
                                 label: &str| {
            let symbols: Vec<&str> = (0..w).map(|x| buf[(x, 1)].symbol()).collect();
            let expected = ["G", "A", "P", "S", ":", " ", "1"];
            let start_x = symbols
                .windows(expected.len())
                .position(|win| win == expected)
                .unwrap_or_else(|| {
                    let row: String = symbols.iter().copied().collect();
                    panic!("expected 'GAPS: 1' in header row ({label}), got: {row:?}")
                });
            for offset in 0..expected.len() {
                let cell = &buf[((start_x + offset) as u16, 1)];
                assert_eq!(
                    cell.fg, alert_error,
                    "expected alert_error fg on 'GAPS: 1' cell {offset} ({label})"
                );
                assert!(
                    cell.modifier.contains(Modifier::BOLD),
                    "expected BOLD modifier on 'GAPS: 1' cell {offset} ({label})"
                );
            }
        };

        // (a) Narrow widths with default "Example Project"
        let mut app = make_test_app();
        assert_eq!(app.gap_count(), 1);
        let alert_error = style::to_color(app.theme.palette.alert_error);

        for (w, h) in [(60u16, 24u16), (68u16, 24u16), (74u16, 24u16)] {
            let buf = render_buf(&mut app, w, h);
            let utility_row = row_text(&buf, w, 0);
            let header_row = row_text(&buf, w, 1);
            let label = format!("{w}x{h} default name");
            assert!(
                utility_row.contains("r/S sync") && utility_row.contains("push"),
                "expected sync/push on y=0 at {label}, got: {utility_row:?}"
            );
            assert!(
                header_row.contains("MODE: Navigate"),
                "expected 'MODE: Navigate' at {label}, got: {header_row:?}"
            );
            assert_gaps_alert(&buf, w, alert_error, &label);
            assert!(
                !header_row.contains("r/S sync") && !header_row.contains("push"),
                "expected sync/push absent from y=1 at {label}, got: {header_row:?}"
            );
        }

        // (b) 80x24 with medium (25-char) and long (55-char) project names across Navigate & MoveCard
        let medium_name = "Alpha Telemetry Workbench";
        let long_name = "Autonomous Orbital Telemetry & Mission Control Platform";
        assert_eq!(medium_name.len(), 25);
        assert_eq!(long_name.len(), 55);

        for name in [medium_name, long_name] {
            for (mode, mode_label) in [
                (InputMode::Navigate, "MODE: Navigate"),
                (InputMode::MoveCard, "MODE: MoveCard"),
            ] {
                let mut app = make_test_app();
                app.project.config.name = name.to_string();
                app.mode = mode;
                let buf = render_buf(&mut app, 80, 24);
                let utility_row = row_text(&buf, 80, 0);
                let header_row = row_text(&buf, 80, 1);
                let label = format!("80x24 len={} {mode_label}", name.len());
                assert!(
                    utility_row.contains("r/S sync") && utility_row.contains("push"),
                    "expected sync/push on y=0 at {label}, got: {utility_row:?}"
                );
                assert!(
                    header_row.contains("ROCKET BENCH ::"),
                    "expected 'ROCKET BENCH ::' at {label}, got: {header_row:?}"
                );
                if name.len() == medium_name.len() {
                    assert!(
                        header_row.contains(medium_name),
                        "expected full medium project name at {label}, got: {header_row:?}"
                    );
                } else {
                    assert!(
                        header_row.contains('…'),
                        "expected ellipsis truncation at {label}, got: {header_row:?}"
                    );
                }
                assert!(
                    header_row.contains(mode_label),
                    "expected '{mode_label}' at {label}, got: {header_row:?}"
                );
                assert_gaps_alert(&buf, 80, alert_error, &label);
                assert!(
                    !header_row.contains("r/S sync") && !header_row.contains("push"),
                    "expected sync/push absent from y=1 at {label}, got: {header_row:?}"
                );
            }
        }

        // (c) 40x16 with 55-char project name and non-empty status_message
        let mut narrow_app = make_test_app();
        narrow_app.project.config.name = long_name.to_string();
        narrow_app.status_message = "Saved blueprint".to_string();
        let buf_40 = render_buf(&mut narrow_app, 40, 16);
        let utility_40 = row_text(&buf_40, 40, 0);
        let header_40 = row_text(&buf_40, 40, 1);
        let border_40 = row_text(&buf_40, 40, 2);
        assert_gaps_alert(&buf_40, 40, alert_error, "40x16 long name");
        assert!(
            utility_40.contains("r/S sync") && utility_40.contains("push"),
            "expected sync/push on y=0 at 40x16, got: {utility_40:?}"
        );
        assert!(
            !header_40.contains("r/S sync") && !header_40.contains("push"),
            "expected sync/push absent from y=1 at 40x16, got: {header_40:?}"
        );
        assert!(
            border_40.contains("Saved blueprint"),
            "expected status_message on bottom border y=2 at 40x16, got: {border_40:?}"
        );

        // (d) Ultra-narrow widths 16..=22 render GAPS: 1 with alert styling without panicking
        let mut ultra_app = make_test_app();
        ultra_app.project.config.name = long_name.to_string();
        for w in 16u16..=22 {
            let buf = render_buf(&mut ultra_app, w, 16);
            let header = row_text(&buf, w, 1);
            let label = format!("{w}x16 ultra-narrow");
            assert!(
                !header.contains("r/S sync") && !header.contains("push"),
                "expected sync/push absent from y=1 at {label}, got: {header:?}"
            );
            assert_gaps_alert(&buf, w, alert_error, &label);
        }
    }

    #[test]
    fn render_top_utility_bar_places_sync_and_push_inline_left_of_settings_and_help() {
        let mut app = make_test_app();
        let render_buf = |app: &mut App, w: u16, h: u16| {
            let backend = TestBackend::new(w, h);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal.draw(|frame| render(frame, app)).unwrap();
            terminal.backend().buffer().clone()
        };
        let row_text = |buf: &ratatui::buffer::Buffer, w: u16, y: u16| -> String {
            (0..w).map(|x| buf[(x, y)].symbol()).collect()
        };
        let row_underlined = |buf: &ratatui::buffer::Buffer, w: u16, y: u16| -> String {
            (0..w)
                .filter(|&x| buf[(x, y)].modifier.contains(Modifier::UNDERLINED))
                .map(|x| buf[(x, y)].symbol())
                .collect()
        };

        for (w, h) in [
            (120u16, 30u16),
            (80u16, 24u16),
            (60u16, 24u16),
            (34u16, 24u16),
        ] {
            let buf = render_buf(&mut app, w, h);
            let utility_row = row_text(&buf, w, 0);
            let utility_u = row_underlined(&buf, w, 0);
            let header_row = row_text(&buf, w, 1);

            assert!(
                utility_row.ends_with("r/S sync  push   settings  ? help "),
                "expected inline utility bar at {w}x{h}, got: {utility_row:?}"
            );
            for ch in ['r', 'S', 'p', 's', '?'] {
                assert!(
                    utility_u.contains(ch),
                    "expected underlined '{ch}' on y=0 at {w}x{h}, got: {utility_u:?}"
                );
            }
            assert!(
                !header_row.contains("r/S sync") && !header_row.contains("push"),
                "expected sync/push omitted from y=1 at {w}x{h}, got: {header_row:?}"
            );
        }

        // At 24x16 (< 34 cols): omit sync/push while keeping settings + ? help intact at far right
        let buf_24 = render_buf(&mut app, 24, 16);
        let utility_24 = row_text(&buf_24, 24, 0);
        assert!(
            !utility_24.contains("r/S sync") && !utility_24.contains("push"),
            "expected sync/push omitted at 24x16, got: {utility_24:?}"
        );
        assert!(
            utility_24.ends_with("settings  ? help "),
            "expected 'settings  ? help ' intact at far right at 24x16, got: {utility_24:?}"
        );

        // At 16x16 (< 17 cols): no panic and y=1 keeps GAPS: 1 intact
        let buf_16 = render_buf(&mut app, 16, 16);
        let header_16 = row_text(&buf_16, 16, 1);
        assert!(
            header_16.contains("GAPS: 1"),
            "expected 'GAPS: 1' intact on y=1 at 16x16, got: {header_16:?}"
        );
    }

    #[test]
    fn render_help_modal_fits_80x24_without_wrapping_or_footer_clipping() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

        let mut app = make_test_app();
        app.handle_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE));

        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| render(frame, &mut app)).unwrap();
        let buffer = terminal.backend().buffer();
        let mut text = String::new();
        for y in 0..buffer.area.height {
            for x in 0..buffer.area.width {
                text.push_str(buffer[(x, y)].symbol());
            }
            text.push('\n');
        }

        assert!(text.contains("Keyboard Help"));
        assert!(text.contains("New component"));
        assert!(text.contains("Add sub-comp"));
        assert!(text.contains("Edit component"));
        assert!(text.contains("Edit edge"));
        assert!(text.contains("Delete component"));
        assert!(text.contains("Delete edge"));
        assert!(text.contains("Zoom in"));
        assert!(text.contains("Zoom out"));
        assert!(text.contains("Expand/collapse"));
        assert!(text.contains("Confirm connect target"));
        assert!(text.contains("Force quit"));
        assert!(text.contains("[Esc/?/Enter/q] Close"));
        assert!(!text.contains("New component / Edit component / Edit edge"));
    }

    #[test]
    fn render_confirm_delete_modals_display_component_warning_and_connection_prompt() {
        let mut app = make_test_app();

        // Component target with affected connections
        app.modal = Some(ModalState::confirm_delete_component(
            "view_box", "View Box", 2,
        ));
        let comp_text = render_to_string(&mut app);
        assert!(comp_text.contains("Delete Component"));
        assert!(comp_text.contains("Delete component 'View Box' (view_box)?"));
        assert!(comp_text.contains("2 connections will also be removed"));
        assert!(comp_text.contains("[Enter/y] Confirm Delete  [Esc/n] Cancel"));

        // Connection target
        app.modal = Some(ModalState::confirm_delete_connection(
            "view_box", "core_bus",
        ));
        let conn_text = render_to_string(&mut app);
        assert!(conn_text.contains("Delete Connection"));
        assert!(conn_text.contains("Delete connection 'view_box -> core_bus'?"));
        assert!(conn_text.contains("[Enter/y] Confirm Delete  [Esc/n] Cancel"));
    }

    #[test]
    fn render_edit_component_sub_component_and_edge_preview_modals() {
        use crate::model::EdgeKind;

        let mut app = make_test_app();

        // New Sub-Component modal renders parent header
        app.modal = Some(ModalState::new_sub_component("core_bus"));
        let sub_text = render_to_string(&mut app);
        assert!(sub_text.contains("New Sub-Component"));
        assert!(sub_text.contains("Parent: core_bus"));

        // Edit Component modal renders Archetype and Add Sub-component fields
        let comp = app.project.components[0].clone();
        app.modal = Some(ModalState::edit_component(&comp));
        let edit_text = render_to_string(&mut app);
        assert!(edit_text.contains("Edit Component"));
        assert!(edit_text.contains("Archetype: < Interface >"));
        assert!(edit_text.contains("Add Sub-component:"));

        // Edit Connection modal renders human-readable relationship preview
        app.modal = Some(ModalState::edit_connection(
            "view_box",
            "core_bus",
            EdgeKind::DependsOn,
            None,
        ));
        let edge_text = render_to_string(&mut app);
        assert!(edge_text.contains("Edit Connection"));
        assert!(edge_text.contains("Edge: view_box depends on core_bus"));
    }

    #[test]
    fn render_component_list_shows_expand_collapse_indicators_and_nested_indentation() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

        let mut app = make_test_app();
        app.handle_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
        app.handle_key(KeyEvent::new(KeyCode::Char('+'), KeyModifiers::NONE));
        app.handle_key(KeyEvent::new(KeyCode::BackTab, KeyModifiers::NONE));
        app.project.components.push(Component {
            id: "bus_worker".to_string(),
            name: "bus_worker".to_string(),
            kind: ComponentKind::Logic,
            parent_id: Some("core_bus".to_string()),
            description: "Worker sub-component".to_string(),
            relative_path: Some("src/bus_worker.rs".to_string()),
            position: GridPos { col: 1, row: 1 },
            tags: Vec::new(),
            tech_stack: Vec::new(),
            files: Vec::new(),
            flags: Vec::new(),
            features: Vec::new(),
            external_tasks: Vec::new(),
            markdown_body: String::new(),
        });
        app.project.components.push(Component {
            id: "worker_pool".to_string(),
            name: "worker_pool".to_string(),
            kind: ComponentKind::Data,
            parent_id: Some("bus_worker".to_string()),
            description: "Nested pool".to_string(),
            relative_path: Some("src/worker_pool.rs".to_string()),
            position: GridPos { col: 1, row: 2 },
            tags: Vec::new(),
            tech_stack: Vec::new(),
            files: Vec::new(),
            flags: Vec::new(),
            features: Vec::new(),
            external_tasks: Vec::new(),
            markdown_body: String::new(),
        });

        let collapsed = render_to_string(&mut app);
        assert!(collapsed.contains("▸ "));
        assert!(!collapsed.contains("  └─ "));

        app.expanded_components.insert("core_bus".to_string());
        let expanded_one = render_to_string(&mut app);
        assert!(expanded_one.contains("▾ "));
        assert!(expanded_one.contains("  └─ ▸ "));
        assert!(expanded_one.contains("bus_worker"));
        assert!(!expanded_one.contains("    └─ "));

        app.expanded_components.insert("bus_worker".to_string());
        let expanded_two = render_to_string(&mut app);
        assert!(expanded_two.contains("  └─ ▾ "));
        assert!(expanded_two.contains("    └─ "));
        assert!(expanded_two.contains("worker_pool"));
    }

    #[test]
    fn render_detail_panel_displays_parent_archetype_and_sub_components() {
        let mut app = make_test_app();
        app.project.components.push(Component {
            id: "bus_worker".to_string(),
            name: "Bus Worker".to_string(),
            kind: ComponentKind::Data,
            parent_id: Some("core_bus".to_string()),
            description: "Worker sub-component".to_string(),
            relative_path: Some("src/bus_worker.rs".to_string()),
            position: GridPos { col: 1, row: 1 },
            tags: Vec::new(),
            tech_stack: Vec::new(),
            files: Vec::new(),
            flags: Vec::new(),
            features: Vec::new(),
            external_tasks: Vec::new(),
            markdown_body: String::new(),
        });

        // Select parent (core_bus) while collapsed
        app.selected_index = 1;
        let parent_collapsed = render_to_string(&mut app);
        assert!(parent_collapsed.contains("Archetype: Logic"));
        assert!(!parent_collapsed.contains("Parent:"));
        assert!(parent_collapsed.contains("Sub-components: [collapsed]"));
        assert!(parent_collapsed.contains("Bus Worker (bus_worker)"));

        // Expand parent and verify status updates
        app.expanded_components.insert("core_bus".to_string());
        let parent_expanded = render_to_string(&mut app);
        assert!(parent_expanded.contains("Sub-components: [expanded]"));
        assert!(parent_expanded.contains("Bus Worker (bus_worker)"));

        // Select child (bus_worker) and verify Parent, Archetype, and empty Sub-components
        app.selected_index = 2;
        let child_detail = render_to_string(&mut app);
        assert!(child_detail.contains("Archetype: Data"));
        assert!(child_detail.contains("Parent: core_bus"));
        assert!(child_detail.contains("Sub-components:"));
        assert!(child_detail.contains("(none)"));
    }

    #[test]
    fn column_layout_widens_canvas_and_renders_4x4_compact_grid() {
        use crate::tui::canvas::ZoomLevel;

        let cols = column_layout(Rect::new(0, 0, 140, 40));
        assert!(
            cols[1].width * 100 >= 140 * 60,
            "expected middle column >=60% on 140-col terminal, got {}",
            cols[1].width
        );

        let mut app = make_test_app();
        app.project.config.grid = GridConfig { cols: 2, rows: 2 };
        app.project.components.clear();
        for row in 0..4u16 {
            for col in 0..4u16 {
                let idx = row * 4 + col;
                app.project.components.push(Component {
                    id: format!("n{idx:02}"),
                    name: format!("N{idx:02}"),
                    kind: ComponentKind::Logic,
                    parent_id: None,
                    description: "Grid card".to_string(),
                    relative_path: Some(format!("src/n{idx:02}.rs")),
                    position: GridPos { col, row },
                    tags: Vec::new(),
                    tech_stack: Vec::new(),
                    files: Vec::new(),
                    flags: Vec::new(),
                    features: Vec::new(),
                    external_tasks: Vec::new(),
                    markdown_body: String::new(),
                });
            }
        }

        let backend = TestBackend::new(140, 40);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| render(frame, &mut app)).unwrap();

        assert_eq!(app.viewport.zoom, ZoomLevel::Compact);
        // Saved project grid config must not be mutated during render.
        assert_eq!(app.project.config.grid, GridConfig { cols: 2, rows: 2 });
        let (vis_cols, vis_rows) = app
            .last_canvas_capacity
            .expect("render updates last_canvas_capacity");
        assert!(vis_cols >= 4 && vis_rows >= 4);

        let buffer = terminal.backend().buffer();
        let mut text = String::new();
        for y in 0..buffer.area.height {
            for x in 0..buffer.area.width {
                text.push_str(buffer[(x, y)].symbol());
            }
            text.push('\n');
        }
        assert!(text.contains("[Compact]"));
        for idx in 0..16u16 {
            assert!(
                text.contains(&format!("N{idx:02}")),
                "expected card N{idx:02} in 4x4 compact canvas"
            );
        }
    }

    #[test]
    fn render_help_modal_shows_close_hint_at_68_and_79_cols() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

        for width in [68u16, 79u16] {
            let mut app = make_test_app();
            app.handle_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE));

            let backend = TestBackend::new(width, 24);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal.draw(|frame| render(frame, &mut app)).unwrap();
            let buffer = terminal.backend().buffer();
            let mut text = String::new();
            for y in 0..buffer.area.height {
                for x in 0..buffer.area.width {
                    text.push_str(buffer[(x, y)].symbol());
                }
                text.push('\n');
            }

            assert!(
                text.contains("Keyboard Help"),
                "expected Keyboard Help title at {width}x24"
            );
            assert!(
                text.contains("[Esc/?/Enter/q] Close"),
                "expected close hint without clipping at {width}x24:\n{text}"
            );
        }
    }

    #[test]
    fn render_component_list_preserves_task_count_when_narrow() {
        let mut app = make_test_app();
        app.project.components.push(Component {
            id: "bus_worker".to_string(),
            name: "bus_worker".to_string(),
            kind: ComponentKind::Logic,
            parent_id: Some("core_bus".to_string()),
            description: "Worker sub-component".to_string(),
            relative_path: Some("src/bus_worker.rs".to_string()),
            position: GridPos { col: 1, row: 1 },
            tags: Vec::new(),
            tech_stack: Vec::new(),
            files: Vec::new(),
            flags: Vec::new(),
            features: Vec::new(),
            external_tasks: Vec::new(),
            markdown_body: String::new(),
        });
        app.project.components.push(Component {
            id: "worker_pool".to_string(),
            name: "worker_pool".to_string(),
            kind: ComponentKind::Data,
            parent_id: Some("bus_worker".to_string()),
            description: "Nested pool".to_string(),
            relative_path: Some("src/worker_pool.rs".to_string()),
            position: GridPos { col: 1, row: 2 },
            tags: Vec::new(),
            tech_stack: Vec::new(),
            files: Vec::new(),
            flags: Vec::new(),
            features: Vec::new(),
            external_tasks: Vec::new(),
            markdown_body: String::new(),
        });
        app.expanded_components.insert("core_bus".to_string());
        app.expanded_components.insert("bus_worker".to_string());

        let backend = TestBackend::new(120, 35);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| render(frame, &mut app)).unwrap();
        let buffer = terminal.backend().buffer();

        let list_rect = column_layout(Rect::new(0, 3, 120, 31))[0];
        let mut list_rows: Vec<String> = Vec::new();
        for y in list_rect.y..list_rect.y.saturating_add(list_rect.height) {
            let mut row = String::new();
            for x in list_rect.x..list_rect.x.saturating_add(list_rect.width) {
                row.push_str(buffer[(x, y)].symbol());
            }
            list_rows.push(row);
        }

        let depth2_row = list_rows
            .iter()
            .find(|row| row.contains("    └─ "))
            .expect("expected depth-2 worker_pool row in component list");
        assert!(
            depth2_row.contains("(0/0)"),
            "expected preserved (0/0) task count in narrow list row, got: {depth2_row:?}"
        );
    }

    #[test]
    fn render_help_modal_clarifies_connect_dependency_direction() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

        for width in [80u16, 68u16] {
            let mut app = make_test_app();
            app.handle_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE));

            let backend = TestBackend::new(width, 24);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal.draw(|frame| render(frame, &mut app)).unwrap();
            let buffer = terminal.backend().buffer();
            let mut text = String::new();
            for y in 0..buffer.area.height {
                for x in 0..buffer.area.width {
                    text.push_str(buffer[(x, y)].symbol());
                }
                text.push('\n');
            }

            assert!(
                text.contains("Connect (A depends on B)"),
                "expected Connect dependency direction at {width}x24:\n{text}"
            );
            assert!(
                text.contains("[Esc/?/Enter/q] Close"),
                "expected close hint without clipping at {width}x24:\n{text}"
            );
        }
    }

    #[test]
    fn column_layout_gives_canvas_at_least_60_percent_at_140_cols_and_4x4_at_114x26() {
        use crate::tui::canvas::{visible_grid_capacity_for, ZoomLevel};

        let cols_140 = column_layout(Rect::new(0, 3, 140, 36));
        assert!(
            u32::from(cols_140[1].width) * 100 / 140 >= 60,
            "expected middle column >= 60% width at 140 cols, got {}",
            cols_140[1].width
        );

        let cols_114 = column_layout(Rect::new(0, 3, 114, 22));
        let canvas_inner = Block::default().borders(Borders::ALL).inner(cols_114[1]);
        let (vis_cols, vis_rows) = visible_grid_capacity_for(canvas_inner, ZoomLevel::Compact);
        assert!(
            vis_cols >= 4 && vis_rows >= 4,
            "expected >= (4, 4) Compact grid capacity at 114x26, got ({vis_cols}, {vis_rows})"
        );
    }

    #[test]
    fn render_strips_control_chars_from_untrusted_text() {
        use crate::model::FeatureItem;

        let mut app = make_test_app();
        app.project.config.name = "Rocket\x1b[31m\r\x07\t\u{009b}".to_string();
        app.status_message = "Ready\x1b[31m\r\x07\t\u{009b}".to_string();
        app.project.components[0].name = "SafeTitle\x1b[31m\r\x07\t\u{009b}".to_string();
        app.project.components[0].description = "Desc\x1b[31m\r\x07\t\u{009b}".to_string();
        app.project.components[0].tags = vec!["tag\x07\t1".to_string()];
        app.project.components[0].features = vec![FeatureItem {
            id: "feat_1".to_string(),
            title: "Feature\x1b[31m\r\x07\t\u{009b}".to_string(),
            pushed: false,
            external_id: None,
        }];
        app.project.components[0].markdown_body =
            "# Spec\x1b[31m\r\nLine 1\x07\twith\u{009b}tab\nLine 2 long markdown body with \x1b[31m and \x07 and \u{009b}"
                .to_string();

        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| render(frame, &mut app)).unwrap();
        let buffer = terminal.backend().buffer();

        let mut text = String::new();
        for y in 0..buffer.area.height {
            for x in 0..buffer.area.width {
                let sym = buffer[(x, y)].symbol();
                assert!(
                    !sym.chars().any(char::is_control),
                    "found control character in rendered cell ({x}, {y}): {sym:?}"
                );
                text.push_str(sym);
            }
            text.push('\n');
        }

        assert!(text.contains("Rocket"));
        assert!(text.contains("SafeTitle"));
    }

    #[test]
    fn component_list_scrolls_selection_into_view_on_overflow() {
        let mut app = make_test_app();
        app.project.components.clear();
        for idx in 0..20u16 {
            app.project.components.push(Component {
                id: format!("comp_{idx:02}"),
                name: format!("C{idx:02}"),
                kind: ComponentKind::Logic,
                parent_id: None,
                description: String::new(),
                relative_path: None,
                position: GridPos {
                    col: idx % 8,
                    row: idx / 8,
                },
                tags: Vec::new(),
                tech_stack: Vec::new(),
                files: Vec::new(),
                flags: Vec::new(),
                features: Vec::new(),
                external_tasks: Vec::new(),
                markdown_body: String::new(),
            });
        }
        app.selected_index = 18;

        let backend = TestBackend::new(80, 12);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| render(frame, &mut app)).unwrap();

        assert!(
            app.list_state.offset() > 0,
            "expected list_state offset > 0 on overflow, got {}",
            app.list_state.offset()
        );

        let buffer = terminal.backend().buffer();
        let list_rect = column_layout(Rect::new(0, 3, 80, 8))[0];
        let mut list_text = String::new();
        for y in list_rect.y..list_rect.y.saturating_add(list_rect.height) {
            for x in list_rect.x..list_rect.x.saturating_add(list_rect.width) {
                list_text.push_str(buffer[(x, y)].symbol());
            }
            list_text.push('\n');
        }
        assert!(
            list_text.contains("C18"),
            "expected selected component C18 in left column:\n{list_text}"
        );
    }

    #[test]
    fn detail_scroll_clamps_to_wrapped_height_and_resets_on_clamp_selection() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

        let mut app = make_test_app();
        app.project.components.truncate(1);
        let parent_id = app.project.components[0].id.clone();
        let long_md = (0..40)
            .map(|i| format!("Line {i}: Detailed specification paragraph that wraps across narrow detail panel columns."))
            .collect::<Vec<_>>()
            .join("\n");
        app.project.components.push(Component {
            id: "bus_worker".to_string(),
            name: "Bus Worker".to_string(),
            kind: ComponentKind::Logic,
            parent_id: Some(parent_id.clone()),
            description: "Worker sub-component".to_string(),
            relative_path: None,
            position: GridPos { col: 1, row: 1 },
            tags: Vec::new(),
            tech_stack: Vec::new(),
            files: Vec::new(),
            flags: Vec::new(),
            features: Vec::new(),
            external_tasks: Vec::new(),
            markdown_body: long_md,
        });
        app.expanded_components.insert(parent_id.clone());
        app.selected_index = 1;
        app.focus = FocusColumn::Detail;

        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| render(frame, &mut app)).unwrap();

        let max_scroll = app
            .last_detail_max_scroll
            .expect("render sets last_detail_max_scroll");
        assert!(max_scroll > 0 && max_scroll < 500);

        for _ in 0..500 {
            app.handle_key(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE));
        }
        assert_eq!(app.detail_scroll, max_scroll);
        assert!(app.detail_scroll < 500);

        // Collapse parent so clamp_selection changes the active component
        app.expanded_components.remove(&parent_id);
        app.clamp_selection();
        assert_eq!(app.selected_index, 0);
        assert_eq!(app.detail_scroll, 0);
    }

    #[test]
    fn render_multi_edge_modals_fit_at_80x24_with_long_names() {
        use crate::model::{Connection, EdgeKind};

        let long_a = "a".repeat(60);
        let long_b = "b".repeat(60);
        let long_c = "c".repeat(60);
        let long_d = "d".repeat(60);
        let candidates = vec![
            Connection {
                from: long_a.clone(),
                to: long_b,
                kind: EdgeKind::DependsOn,
                label: Some("x".repeat(60)),
            },
            Connection {
                from: long_a.clone(),
                to: long_c,
                kind: EdgeKind::DataFlow,
                label: Some("y".repeat(60)),
            },
            Connection {
                from: long_a,
                to: long_d,
                kind: EdgeKind::Invokes,
                label: None,
            },
        ];

        let mut app = make_test_app();
        app.modal = Some(ModalState::edit_connections(candidates.clone()));
        let backend_edit = TestBackend::new(80, 24);
        let mut terminal_edit = Terminal::new(backend_edit).unwrap();
        terminal_edit.draw(|frame| render(frame, &mut app)).unwrap();
        let buf_edit = terminal_edit.backend().buffer();
        let mut edit_text = String::new();
        for y in 0..buf_edit.area.height {
            for x in 0..buf_edit.area.width {
                edit_text.push_str(buf_edit[(x, y)].symbol());
            }
            edit_text.push('\n');
        }
        assert!(
            edit_text.contains("(1/3)"),
            "expected (1/3) counter in EditConnection modal at 80x24:\n{edit_text}"
        );
        assert!(
            edit_text.contains("[/]"),
            "expected [/] cycling hint in EditConnection modal at 80x24:\n{edit_text}"
        );

        app.modal = Some(ModalState::confirm_delete_connections(candidates));
        let backend_del = TestBackend::new(80, 24);
        let mut terminal_del = Terminal::new(backend_del).unwrap();
        terminal_del.draw(|frame| render(frame, &mut app)).unwrap();
        let buf_del = terminal_del.backend().buffer();
        let mut del_text = String::new();
        for y in 0..buf_del.area.height {
            for x in 0..buf_del.area.width {
                del_text.push_str(buf_del[(x, y)].symbol());
            }
            del_text.push('\n');
        }
        assert!(
            del_text.contains("(1/3)"),
            "expected (1/3) counter in ConfirmDelete modal at 80x24:\n{del_text}"
        );
        assert!(
            del_text.contains("↑/↓"),
            "expected ↑/↓ cycling hint in ConfirmDelete modal at 80x24:\n{del_text}"
        );
    }

    #[test]
    fn edit_connection_modal_footer_hint_adapts_to_active_field_at_80x24() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

        use crate::model::{Connection, EdgeKind};

        let candidates = vec![
            Connection {
                from: "view_box".to_string(),
                to: "core_bus".to_string(),
                kind: EdgeKind::DependsOn,
                label: Some("l".repeat(60)),
            },
            Connection {
                from: "core_bus".to_string(),
                to: "view_box".to_string(),
                kind: EdgeKind::DataFlow,
                label: Some("m".repeat(60)),
            },
        ];

        let mut app = make_test_app();
        app.modal = Some(ModalState::edit_connections(candidates));

        let render_to_string = |app: &mut App| -> String {
            let backend = TestBackend::new(80, 24);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal.draw(|frame| render(frame, app)).unwrap();
            let buf = terminal.backend().buffer();
            let mut text = String::new();
            for y in 0..buf.area.height {
                for x in 0..buf.area.width {
                    text.push_str(buf[(x, y)].symbol());
                }
                text.push('\n');
            }
            text
        };

        let kind_text = render_to_string(&mut app);
        assert!(
            kind_text.contains("[[/]/PgUp/PgDn] Edge"),
            "expected Kind-field footer hint at 80x24:\n{kind_text}"
        );

        app.handle_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));

        let label_text = render_to_string(&mut app);
        assert!(
            label_text.contains("[PgUp/PgDn] Edge"),
            "expected Label-field footer hint at 80x24:\n{label_text}"
        );
        assert!(
            !label_text.contains("[[/]/PgUp/PgDn] Edge"),
            "Label-field footer hint must not advertise [[/]/PgUp/PgDn] Edge:\n{label_text}"
        );
        assert!(
            !label_text.contains("[[/]] Edge"),
            "Label-field footer hint must not advertise [[/]] Edge:\n{label_text}"
        );
    }

    #[test]
    fn render_help_modal_blocks_canvas_bleed_through_and_keeps_right_padding() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

        use crate::model::{Connection, EdgeKind};

        let mut app = make_test_app();
        app.project.components = vec![
            Component {
                id: "card_alpha".to_string(),
                name: "CARD_ALPHA".to_string(),
                kind: ComponentKind::UiView,
                parent_id: None,
                description: "Top-left card".to_string(),
                relative_path: Some("src/alpha.rs".to_string()),
                position: GridPos { col: 0, row: 0 },
                tags: Vec::new(),
                tech_stack: Vec::new(),
                files: Vec::new(),
                flags: Vec::new(),
                features: Vec::new(),
                external_tasks: Vec::new(),
                markdown_body: String::new(),
            },
            Component {
                id: "card_beta".to_string(),
                name: "CARD_BETA".to_string(),
                kind: ComponentKind::ServiceCore,
                parent_id: None,
                description: "Top-right card".to_string(),
                relative_path: Some("src/beta.rs".to_string()),
                position: GridPos { col: 1, row: 0 },
                tags: Vec::new(),
                tech_stack: Vec::new(),
                files: Vec::new(),
                flags: Vec::new(),
                features: Vec::new(),
                external_tasks: Vec::new(),
                markdown_body: String::new(),
            },
            Component {
                id: "card_gamma".to_string(),
                name: "CARD_GAMMA".to_string(),
                kind: ComponentKind::Data,
                parent_id: None,
                description: "Bottom-left card".to_string(),
                relative_path: Some("src/gamma.rs".to_string()),
                position: GridPos { col: 0, row: 1 },
                tags: Vec::new(),
                tech_stack: Vec::new(),
                files: Vec::new(),
                flags: Vec::new(),
                features: Vec::new(),
                external_tasks: Vec::new(),
                markdown_body: String::new(),
            },
            Component {
                id: "card_delta".to_string(),
                name: "CARD_DELTA".to_string(),
                kind: ComponentKind::Logic,
                parent_id: None,
                description: "Bottom-right card".to_string(),
                relative_path: Some("src/delta.rs".to_string()),
                position: GridPos { col: 1, row: 1 },
                tags: Vec::new(),
                tech_stack: Vec::new(),
                files: Vec::new(),
                flags: Vec::new(),
                features: Vec::new(),
                external_tasks: Vec::new(),
                markdown_body: String::new(),
            },
        ];
        app.project.config.connections = vec![
            Connection {
                from: "card_alpha".to_string(),
                to: "card_beta".to_string(),
                kind: EdgeKind::DependsOn,
                label: Some("horiz".to_string()),
            },
            Connection {
                from: "card_alpha".to_string(),
                to: "card_gamma".to_string(),
                kind: EdgeKind::DataFlow,
                label: Some("vert".to_string()),
            },
            Connection {
                from: "card_beta".to_string(),
                to: "card_delta".to_string(),
                kind: EdgeKind::Invokes,
                label: None,
            },
        ];

        app.handle_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE));

        let area = Rect::new(0, 0, 80, 24);
        let backend = TestBackend::new(area.width, area.height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| render(frame, &mut app)).unwrap();
        let buffer = terminal.backend().buffer();

        let popup_area = centered_rect(78, 19, area);
        assert_eq!(buffer[(popup_area.x, popup_area.y)].symbol(), "┌");
        assert_eq!(buffer[(popup_area.right() - 1, popup_area.y)].symbol(), "┐");
        assert_eq!(
            buffer[(popup_area.x, popup_area.bottom() - 1)].symbol(),
            "└"
        );
        assert_eq!(
            buffer[(popup_area.right() - 1, popup_area.bottom() - 1)].symbol(),
            "┘"
        );

        let base = style::base_style(&app.theme);
        let base_bg = base.bg.expect("base_style sets bg");
        let base_fg = base.fg.expect("base_style sets fg");
        let accent_fg = style::to_color(app.theme.palette.accent);
        let muted_fg = style::to_color(app.theme.palette.muted);
        let border_fg = style::to_color(app.theme.palette.border_focused);

        let forbidden_canvas_chars = [
            "┌", "┐", "└", "┘", "─", "│", "├", "┤", "┬", "┴", "┼", "▲", "▼", "◀", "▶", "►", "◄",
            "↑", "↓", "←", "→",
        ];

        for y in popup_area.y..popup_area.bottom() {
            for x in popup_area.x..popup_area.right() {
                let cell = &buffer[(x, y)];
                assert_eq!(
                    cell.bg, base_bg,
                    "expected modal base bg at ({x}, {y}), got {:?}",
                    cell.bg
                );
                let is_border = x == popup_area.x
                    || x == popup_area.right() - 1
                    || y == popup_area.y
                    || y == popup_area.bottom() - 1;
                if is_border {
                    assert!(
                        cell.fg == border_fg || cell.fg == base_fg,
                        "unexpected border fg at ({x}, {y}): {:?}",
                        cell.fg
                    );
                } else {
                    assert!(
                        cell.fg == base_fg || cell.fg == accent_fg || cell.fg == muted_fg,
                        "unexpected interior fg at ({x}, {y}): {:?}",
                        cell.fg
                    );
                    assert!(
                        !forbidden_canvas_chars.contains(&cell.symbol()),
                        "canvas glyph {:?} leaked into modal interior at ({x}, {y})",
                        cell.symbol()
                    );
                }
            }
        }

        let mut interior_text = String::new();
        for y in (popup_area.y + 1)..(popup_area.bottom() - 1) {
            let right_border_x = popup_area.right() - 1;
            let last_inner_x = popup_area.right() - 2;
            assert_eq!(
                buffer[(right_border_x, y)].symbol(),
                "│",
                "expected right border at ({right_border_x}, {y})"
            );
            assert_eq!(
                buffer[(last_inner_x, y)].symbol(),
                " ",
                "expected at least 1 blank space before right border on row {y}"
            );
            for x in (popup_area.x + 1)..right_border_x {
                interior_text.push_str(buffer[(x, y)].symbol());
            }
            interior_text.push('\n');
        }

        assert!(
            interior_text.contains("r / S  Pull status from active adapters"),
            "expected widest right-column description without wrapping:\n{interior_text}"
        );
        assert!(
            interior_text.contains("[Esc/?/Enter/q] Close"),
            "expected aligned close footer hint:\n{interior_text}"
        );
        for leaked_name in ["CARD_ALPHA", "CARD_BETA", "CARD_GAMMA", "CARD_DELTA"] {
            assert!(
                !interior_text.contains(leaked_name),
                "underlying card {leaked_name} leaked into Help modal:\n{interior_text}"
            );
        }

        let find_x = |needle: &str| -> u16 {
            for y in (popup_area.y + 1)..(popup_area.bottom() - 1) {
                let mut row = String::new();
                for x in (popup_area.x + 1)..(popup_area.right() - 1) {
                    row.push_str(buffer[(x, y)].symbol());
                }
                if let Some(byte_idx) = row.find(needle) {
                    let col_offset = u16::try_from(row[..byte_idx].chars().count()).unwrap();
                    return popup_area.x + 1 + col_offset;
                }
            }
            panic!("expected {needle:?} in Help modal interior:\n{interior_text}");
        };
        let enter_x = find_x("Enter  Confirm connect target");
        let quit_x = find_x("q      Quit");
        let force_quit_x = find_x("Ctrl+C Force quit");
        assert_eq!(
            enter_x, quit_x,
            "expected 'Enter' and 'q' to share the exact same x-coordinate"
        );
        assert_eq!(
            quit_x, force_quit_x,
            "expected 'q' and 'Ctrl+C' to share the exact same x-coordinate"
        );
    }

    #[test]
    fn render_help_modal_aligns_right_column_across_narrow_and_wide_widths() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

        let cases = [
            (60u16, 24u16, 28usize),
            (68u16, 24u16, 28usize),
            (79u16, 24u16, 28usize),
            (80u16, 24u16, 34usize),
            (120u16, 30u16, 34usize),
        ];

        for (width, height, expected_left_col_width) in cases {
            let mut app = make_test_app();
            app.handle_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE));

            let backend = TestBackend::new(width, height);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal.draw(|frame| render(frame, &mut app)).unwrap();
            let buffer = terminal.backend().buffer();

            let row_str = |y: u16, x_start: u16, x_end: u16| -> String {
                let mut s = String::new();
                for x in x_start..x_end {
                    s.push_str(buffer[(x, y)].symbol());
                }
                s
            };

            let title_marker = "┌ Keyboard Help ";
            let (top_y, left_x) = (0..height)
                .find_map(|y| {
                    let row = row_str(y, 0, width);
                    row.find(title_marker).map(|byte_idx| {
                        let col = u16::try_from(row[..byte_idx].chars().count()).unwrap();
                        (y, col)
                    })
                })
                .unwrap_or_else(|| {
                    panic!("expected Keyboard Help modal top border at {width}x{height}")
                });
            let right_border_x = ((left_x + 1)..width)
                .find(|&x| buffer[(x, top_y)].symbol() == "┐")
                .unwrap_or_else(|| panic!("expected top-right corner at {width}x{height}"));
            let bottom_y = ((top_y + 1)..height)
                .find(|&y| buffer[(left_x, y)].symbol() == "└")
                .unwrap_or_else(|| panic!("expected bottom-left corner at {width}x{height}"));
            assert_eq!(
                buffer[(right_border_x, bottom_y)].symbol(),
                "┘",
                "expected bottom-right corner at {width}x{height}"
            );
            assert_eq!(
                bottom_y - top_y + 1,
                19,
                "expected 19-row Help modal with zero wrapping at {width}x{height}"
            );

            let mut interior_text = String::new();
            for y in (top_y + 1)..bottom_y {
                assert_eq!(
                    buffer[(right_border_x, y)].symbol(),
                    "│",
                    "expected right border at ({right_border_x}, {y}) for {width}x{height}"
                );
                assert_eq!(
                    buffer[(right_border_x - 1, y)].symbol(),
                    " ",
                    "expected trailing blank space before right border on row {y} at {width}x{height}"
                );
                interior_text.push_str(&row_str(y, left_x + 1, right_border_x));
                interior_text.push('\n');
            }

            assert!(
                interior_text.contains("Connect (A depends on B)"),
                "expected unclipped Connect description at {width}x{height}:\n{interior_text}"
            );
            assert!(
                interior_text.contains("[Esc/?/Enter/q] Close"),
                "expected unclipped close hint at {width}x{height}:\n{interior_text}"
            );

            let right_x = left_x + 1 + u16::try_from(expected_left_col_width + 2).unwrap();
            let desc_x = right_x + 7;

            let expected_right_rows: [(&str, Option<&str>); 15] = if width < 80 {
                [
                    ("Zoom & Width", None),
                    ("+ / =  ", Some("Zoom in / widen")),
                    ("-      ", Some("Zoom out/narrow")),
                    ("Sync & Display", None),
                    ("r / S  ", Some("Pull sync status")),
                    ("p      ", Some("Push selected")),
                    ("t      ", Some("Switch RON theme")),
                    ("s      ", Some("Settings")),
                    ("^L/F5  ", Some("Refresh view")),
                    ("General", None),
                    ("?      ", Some("Toggle help")),
                    ("Esc    ", Some("Cancel mode")),
                    ("Enter  ", Some("Confirm connect")),
                    ("q      ", Some("Quit")),
                    ("Ctrl+C ", Some("Force quit")),
                ]
            } else {
                [
                    ("Zoom & Width", None),
                    ("+ / =  ", Some("Zoom in / widen pane")),
                    ("-      ", Some("Zoom out / narrow pane")),
                    ("Sync & Display", None),
                    ("r / S  ", Some("Pull status from active adapters")),
                    ("p      ", Some("Push selected component")),
                    ("t      ", Some("Switch RON theme")),
                    ("s      ", Some("Settings")),
                    ("^L/F5  ", Some("Refresh view")),
                    ("General", None),
                    ("?      ", Some("Toggle this keyboard help")),
                    ("Esc    ", Some("Cancel current mode")),
                    ("Enter  ", Some("Confirm connect target")),
                    ("q      ", Some("Quit")),
                    ("Ctrl+C ", Some("Force quit")),
                ]
            };

            for (row_idx, (prefix, desc)) in expected_right_rows.iter().enumerate() {
                let y = top_y + 1 + u16::try_from(row_idx).unwrap();
                let prefix_len = u16::try_from(prefix.chars().count()).unwrap();
                assert_eq!(
                    row_str(y, right_x, right_x + prefix_len),
                    *prefix,
                    "row {row_idx} right-column heading/key misaligned at {width}x{height}:\n{interior_text}"
                );
                if let Some(desc_text) = desc {
                    let desc_len = u16::try_from(desc_text.chars().count()).unwrap();
                    assert_eq!(
                        row_str(y, desc_x, desc_x + desc_len),
                        *desc_text,
                        "row {row_idx} right-column description misaligned at {width}x{height}:\n{interior_text}"
                    );
                }
            }
        }
    }

    #[test]
    fn render_settings_modal_displays_theme_entry_and_footer_hint() {
        let mut app = make_test_app();

        // Base footer at 120x35 and 80x24 omits "theme"
        let base_wide = render_to_string(&mut app);
        assert!(!base_wide.contains("theme"));

        let backend_base_80 = TestBackend::new(80, 24);
        let mut terminal_base_80 = Terminal::new(backend_base_80).unwrap();
        terminal_base_80
            .draw(|frame| render(frame, &mut app))
            .unwrap();
        let buf_base_80 = terminal_base_80.backend().buffer();
        let footer_y = buf_base_80.area.height - 1;
        let base_footer_80: String = (0..buf_base_80.area.width)
            .map(|x| buf_base_80[(x, footer_y)].symbol())
            .collect();
        assert!(!base_footer_80.contains("theme"));

        // Settings modal at 80x24
        app.modal = Some(ModalState::settings());
        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| render(frame, &mut app)).unwrap();
        let buffer = terminal.backend().buffer();
        let mut text = String::new();
        for y in 0..buffer.area.height {
            for x in 0..buffer.area.width {
                text.push_str(buffer[(x, y)].symbol());
            }
            text.push('\n');
        }

        assert!(text.contains("Settings"));
        assert!(text.contains("Theme"));
        assert!(text.contains("crt_amber"));
        assert!(text.contains("[↑/↓] Select  [Enter] Open  [Esc] Cancel"));
    }

    #[test]
    fn column_layout_for_scales_side_columns_and_protects_canvas_across_widths() {
        let widths = [140u16, 120, 80, 60, 40, 0];
        let delta_cases: &[(i16, i16)] = &[
            (0, 0),
            (COLUMN_WIDTH_STEP, 0),
            (-COLUMN_WIDTH_STEP, 0),
            (0, COLUMN_WIDTH_STEP),
            (0, -COLUMN_WIDTH_STEP),
            (200, 0),
            (-200, 0),
            (0, 200),
            (0, -200),
            (200, 200),
            (-200, -200),
        ];

        for width in widths {
            let area = Rect::new(0, 0, width, 30);
            let default_cols = column_layout(area);
            let zero_cols = column_layout_for(area, 0, 0);
            assert_eq!(
                zero_cols, default_cols,
                "(0, 0) must match column_layout at width {width}"
            );

            let min_canvas = MIN_CANVAS_WIDTH.min(width / 3);
            let base_left = default_cols[0].width;
            let base_right = default_cols[2].width;
            let min_left = MIN_LIST_WIDTH.min(base_left);
            let max_left = MAX_LIST_WIDTH.min(width / 2).max(base_left);
            let min_right = MIN_DETAIL_WIDTH.min(base_right);
            let max_right = MAX_DETAIL_WIDTH.min(width / 2).max(base_right);

            for &(list_delta, detail_delta) in delta_cases {
                let cols = column_layout_for(area, list_delta, detail_delta);

                assert_eq!(
                    cols[0].width + cols[1].width + cols[2].width,
                    width,
                    "widths must sum to area.width at width={width}, deltas=({list_delta}, {detail_delta})"
                );
                assert_eq!(cols[0].x, area.x);
                assert_eq!(
                    cols[1].x,
                    cols[0].x + cols[0].width,
                    "list and canvas must not overlap at width={width}"
                );
                assert_eq!(
                    cols[2].x,
                    cols[1].x + cols[1].width,
                    "canvas and detail must not overlap at width={width}"
                );
                assert!(
                    cols[1].width >= min_canvas,
                    "canvas width {} < min_canvas {} at width={width}, deltas=({list_delta}, {detail_delta})",
                    cols[1].width,
                    min_canvas
                );
                assert!(
                    cols[0].width <= max_left,
                    "list width {} > max_left {} at width={width}",
                    cols[0].width,
                    max_left
                );
                assert!(
                    cols[2].width <= max_right,
                    "detail width {} > max_right {} at width={width}",
                    cols[2].width,
                    max_right
                );
            }

            // Positive single-column delta widens up to max bounds when budget permits
            if width >= 60 {
                let list_up = column_layout_for(area, COLUMN_WIDTH_STEP, 0);
                assert!(list_up[0].width > base_left);
                assert!(list_up[0].width <= max_left);

                let list_down = column_layout_for(area, -COLUMN_WIDTH_STEP, 0);
                assert!(list_down[0].width < base_left);
                assert!(list_down[0].width >= min_left);

                let detail_up = column_layout_for(area, 0, COLUMN_WIDTH_STEP);
                assert!(detail_up[2].width > base_right);
                assert!(detail_up[2].width <= max_right);

                let detail_down = column_layout_for(area, 0, -COLUMN_WIDTH_STEP);
                assert!(detail_down[2].width < base_right);
                assert!(detail_down[2].width >= min_right);
            }

            // Extreme negative deltas clamp to min bounds
            let min_cols = column_layout_for(area, -200, -200);
            assert_eq!(min_cols[0].width, min_left);
            assert_eq!(min_cols[2].width, min_right);

            // Wide viewport allows full max bounds simultaneously
            if width == 140 {
                let max_cols = column_layout_for(area, 200, 200);
                assert_eq!(max_cols[0].width, MAX_LIST_WIDTH);
                assert_eq!(max_cols[2].width, MAX_DETAIL_WIDTH);
                assert!(max_cols[1].width >= MIN_CANVAS_WIDTH);
            }
        }
    }

    #[test]
    fn render_focus_aware_column_scaling_updates_rendered_borders_and_hints() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

        let key = |code: KeyCode| KeyEvent::new(code, KeyModifiers::NONE);
        let render_buf = |app: &mut App, w: u16, h: u16| {
            let backend = TestBackend::new(w, h);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal.draw(|frame| render(frame, app)).unwrap();
            terminal.backend().buffer().clone()
        };
        let slice_row = |buf: &ratatui::buffer::Buffer, rect: Rect, y: u16| -> String {
            (rect.x..rect.right())
                .map(|x| buf[(x, y)].symbol())
                .collect()
        };

        for (w, h) in [(80u16, 24u16), (120u16, 30u16)] {
            let mut app = make_test_app();
            let body = Rect::new(0, 3, w, h - 4);
            let border_y = body.y + 1;
            let bottom_y = body.bottom() - 1;

            // 1. Default render: both side panels display `+/- width` on bottom border
            let base_cols = column_layout_for(body, 0, 0);
            let base_buf = render_buf(&mut app, w, h);
            assert_eq!(app.focus, FocusColumn::List);
            let base_list_right_x = base_cols[0].right() - 1;
            let base_detail_left_x = base_cols[2].x;
            assert_eq!(base_buf[(base_list_right_x, border_y)].symbol(), "│");
            assert_eq!(base_buf[(base_detail_left_x, border_y)].symbol(), "│");
            let base_list_bottom = slice_row(&base_buf, base_cols[0], bottom_y);
            let base_detail_bottom = slice_row(&base_buf, base_cols[2], bottom_y);
            assert!(
                base_list_bottom.contains("+/- width"),
                "expected '+/- width' on Components bottom border at {w}x{h}, got: {base_list_bottom:?}"
            );
            assert!(
                base_detail_bottom.contains("+/- width"),
                "expected '+/- width' on Component Details bottom border at {w}x{h}, got: {base_detail_bottom:?}"
            );

            // 2. Send `+` on List focus -> Components right border shifts right by 4 cols; Snap Grid stays [Compact]
            app.handle_key(key(KeyCode::Char('+')));
            let widened_cols =
                column_layout_for(body, app.list_width_delta, app.detail_width_delta);
            let widened_buf = render_buf(&mut app, w, h);
            let widened_list_right_x = widened_cols[0].right() - 1;
            assert_eq!(
                widened_list_right_x,
                base_list_right_x + 4,
                "expected Components right border to shift right by 4 cols at {w}x{h}"
            );
            assert_eq!(widened_buf[(widened_list_right_x, border_y)].symbol(), "│");
            let canvas_top = slice_row(&widened_buf, widened_cols[1], body.y);
            assert!(
                canvas_top.contains("[Compact]"),
                "expected Snap Grid to stay [Compact] after widening List at {w}x{h}, got: {canvas_top:?}"
            );

            // 3. Narrow Components to MIN_LIST_WIDTH (10 cols) -> bottom border cleanly falls back to `+/-`
            for _ in 0..10 {
                app.handle_key(key(KeyCode::Char('-')));
            }
            let min_list_cols =
                column_layout_for(body, app.list_width_delta, app.detail_width_delta);
            assert_eq!(
                min_list_cols[0].width, MIN_LIST_WIDTH,
                "expected Components column clamped to MIN_LIST_WIDTH at {w}x{h}"
            );
            let min_list_buf = render_buf(&mut app, w, h);
            let min_list_right_x = min_list_cols[0].right() - 1;
            assert_eq!(min_list_buf[(min_list_right_x, border_y)].symbol(), "│");
            let min_list_bottom = slice_row(&min_list_buf, min_list_cols[0], bottom_y);
            assert!(
                min_list_bottom.contains(" +/- "),
                "expected fallback ' +/- ' hint on 10-col Components bottom border at {w}x{h}, got: {min_list_bottom:?}"
            );
            assert!(
                !min_list_bottom.contains("+/- width"),
                "expected '+/- width' omitted on 10-col Components bottom border at {w}x{h}, got: {min_list_bottom:?}"
            );

            // 4. Tab to Detail (List -> Canvas -> Detail), send `+` -> Component Details left border shifts left by 4 cols while Components stays unchanged
            app.handle_key(key(KeyCode::Tab));
            app.handle_key(key(KeyCode::Tab));
            assert_eq!(app.focus, FocusColumn::Detail);
            let detail_before_x = min_list_cols[2].x;
            app.handle_key(key(KeyCode::Char('+')));
            let detail_widened_cols =
                column_layout_for(body, app.list_width_delta, app.detail_width_delta);
            let detail_widened_buf = render_buf(&mut app, w, h);
            let detail_after_x = detail_widened_cols[2].x;
            assert_eq!(
                detail_after_x,
                detail_before_x - 4,
                "expected Component Details left border to shift left by 4 cols at {w}x{h}"
            );
            assert_eq!(detail_widened_buf[(detail_after_x, border_y)].symbol(), "│");
            assert_eq!(
                detail_widened_cols[0].right() - 1,
                min_list_right_x,
                "expected Components right border unchanged when widening Detail at {w}x{h}"
            );
            assert_eq!(
                detail_widened_buf[(min_list_right_x, border_y)].symbol(),
                "│"
            );
        }
    }

    #[test]
    fn render_column_scaling_contention_and_post_shrink_match_status_message() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

        let key = |code: KeyCode| KeyEvent::new(code, KeyModifiers::NONE);
        let render_and_check = |app: &mut App, w: u16, h: u16, expected_prefix: Option<&str>| {
            let backend = TestBackend::new(w, h);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal.draw(|frame| render(frame, app)).unwrap();
            let buf = terminal.backend().buffer().clone();

            let body = Rect::new(0, 3, w, h - 4);
            let border_y = body.y + 1;
            let cols = column_layout_for(body, app.list_width_delta, app.detail_width_delta);
            assert_eq!(cols[0].width + cols[1].width + cols[2].width, w);
            assert_eq!(buf[(cols[0].right() - 1, border_y)].symbol(), "│");
            assert_eq!(buf[(cols[2].x, border_y)].symbol(), "│");

            if let Some(prefix) = expected_prefix {
                let expected_w = if prefix == "Components" {
                    cols[0].width
                } else {
                    cols[2].width
                };
                assert_eq!(
                    app.status_message,
                    format!("{prefix} width: {expected_w} cols"),
                    "status_message desync at {w}x{h}"
                );
            }
            cols
        };

        // 1. 80x24 contention: widen List to max, Tab to Detail, press '+' repeatedly until max, then '-'
        let mut app = make_test_app();
        render_and_check(&mut app, 80, 24, None);
        assert_eq!(app.focus, FocusColumn::List);

        for _ in 0..8 {
            app.handle_key(key(KeyCode::Char('+')));
            render_and_check(&mut app, 80, 24, Some("Components"));
        }
        let max_list_cols = render_and_check(&mut app, 80, 24, Some("Components"));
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
            let cols = render_and_check(&mut app, 80, 24, Some("Details"));
            assert!(
                cols[2].width >= prev_detail,
                "rendered Detail width shrank from {prev_detail} to {}",
                cols[2].width
            );
            prev_detail = cols[2].width;
        }
        assert_eq!(prev_detail, 40);

        app.handle_key(key(KeyCode::Char('-')));
        let after_detail_minus = render_and_check(&mut app, 80, 24, Some("Details"));
        assert_eq!(after_detail_minus[2].width, 36);

        // 2. Post-shrink 140x36 -> 60x24 followed by '+' and '-' on List
        let mut resize_app = make_test_app();
        render_and_check(&mut resize_app, 140, 36, None);
        for _ in 0..12 {
            resize_app.handle_key(key(KeyCode::Char('+')));
            render_and_check(&mut resize_app, 140, 36, Some("Components"));
        }
        resize_app.handle_key(key(KeyCode::Tab));
        resize_app.handle_key(key(KeyCode::Tab));
        assert_eq!(resize_app.focus, FocusColumn::Detail);
        for _ in 0..12 {
            resize_app.handle_key(key(KeyCode::Char('+')));
            render_and_check(&mut resize_app, 140, 36, Some("Details"));
        }
        resize_app.handle_key(key(KeyCode::Tab));
        assert_eq!(resize_app.focus, FocusColumn::List);

        // Shrink terminal to 60x24 and render once to update last_body_width
        let pre_shrink_cols = render_and_check(&mut resize_app, 60, 24, None);

        resize_app.handle_key(key(KeyCode::Char('+')));
        let after_plus = render_and_check(&mut resize_app, 60, 24, Some("Components"));
        assert!(
            after_plus[0].width >= pre_shrink_cols[0].width,
            "expected post-shrink '+' List width {} >= {}",
            after_plus[0].width,
            pre_shrink_cols[0].width
        );

        resize_app.handle_key(key(KeyCode::Char('-')));
        let after_minus = render_and_check(&mut resize_app, 60, 24, Some("Components"));
        assert!(after_minus[0].width < after_plus[0].width);
        assert!(after_minus[2].width <= after_plus[2].width);
        assert!(after_minus[1].width > after_plus[1].width);
    }
}
