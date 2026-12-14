use chrono::{DateTime, Local};
use ratatui::prelude::*;
use ratatui::widgets::{List, ListItem, ListState};
use textwrap::{wrap, Options};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::api::types::Notification;
use crate::app::App;
use crate::config::FeedLayout;
use crate::theme::Palette;
use crate::ui::widgets::{fill_canvas, status_line, title_block};

const HIGHLIGHT_SYMBOL: &str = "› ";
const MAX_CONTENT_LINES: usize = 8;
const TIME_WIDTH: usize = 16;
const SENDER_WIDTH: usize = 18;

pub fn draw(frame: &mut Frame, app: &App) {
    let palette = app.palette();
    fill_canvas(frame, frame.area(), palette);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(1)])
        .split(frame.area());

    let title = if app.feed_search.is_empty() {
        format!(
            "mpcli · {} · лента · {}",
            app.config.host,
            app.current_filter_title()
        )
    } else {
        format!(
            "mpcli · {} · лента · {} · поиск «{}»",
            app.config.host,
            app.current_filter_title(),
            app.feed_search
        )
    };
    let block = title_block(&title, palette);
    let inner = block.inner(chunks[0]);
    let row_width = inner
        .width
        .saturating_sub(HIGHLIGHT_SYMBOL.width() as u16)
        .max(20) as usize;

    let items: Vec<ListItem> = app
        .items
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let style = palette.item_style(i, n.is_unread());
            let lines = match app.config.feed_layout {
                FeedLayout::Columns => columns_lines(n, row_width, palette, style),
                FeedLayout::Stacked => stacked_lines(n, row_width, palette, style),
            };
            ListItem::new(lines).style(style)
        })
        .collect();

    let list = List::new(items)
        .block(block)
        .style(palette.canvas_style())
        .highlight_style(palette.highlight_style())
        .highlight_symbol(HIGHLIGHT_SYMBOL);

    let mut state = ListState::default().with_selected(Some(app.selected));
    frame.render_stateful_widget(list, chunks[0], &mut state);
    frame.render_widget(status_line(&app.status, palette), chunks[1]);
}

fn columns_lines(
    n: &Notification,
    row_width: usize,
    palette: Palette,
    base: Style,
) -> Vec<Line<'static>> {
    let time = pad_trunc(&format_time(n.time.as_ref().map(|t| t.as_str())), TIME_WIDTH);
    let sender = pad_trunc(&n.sender_name(), SENDER_WIDTH);
    let mark = if n.is_unread() { "●" } else { " " };
    let header = format!("{mark} {time} {sender} ");
    let header_width = header.width().min(row_width);
    let content_width = row_width.saturating_sub(header_width).max(8);
    let indent = " ".repeat(header_width);
    let content = n.plain_content();

    if content.is_empty() {
        return vec![Line::from(Span::styled(header, base.fg(palette.meta_fg)))];
    }

    wrap_prefixed(&content, &header, &indent, content_width, base)
}

fn stacked_lines(
    n: &Notification,
    row_width: usize,
    palette: Palette,
    base: Style,
) -> Vec<Line<'static>> {
    let mark = if n.is_unread() { "●" } else { " " };
    let time = format_time(n.time.as_ref().map(|t| t.as_str()));
    let sender = n.sender_name();
    let content = n.plain_content();

    let mut lines = Vec::new();
    lines.push(Line::from(vec![Span::styled(
        format!("{mark} {time}"),
        base.fg(palette.meta_fg),
    )]));

    let who = if sender.is_empty() {
        "—".to_string()
    } else {
        sender
    };
    lines.push(Line::from(vec![Span::styled(
        format!("  {who}"),
        base.fg(palette.sender_fg).add_modifier(Modifier::BOLD),
    )]));

    if !content.is_empty() {
        let content_width = row_width.saturating_sub(2).max(8);
        let opts = Options::new(content_width).break_words(true);
        let mut parts: Vec<String> = wrap(&content, &opts)
            .into_iter()
            .map(|c| c.into_owned())
            .collect();

        if parts.len() > MAX_CONTENT_LINES {
            parts.truncate(MAX_CONTENT_LINES);
            if let Some(last) = parts.last_mut() {
                *last = truncate_with_ellipsis(last, content_width);
            }
        }

        for part in parts {
            lines.push(Line::from(Span::styled(
                format!("  {part}"),
                base.fg(palette.content_fg),
            )));
        }
    }

    // Spacer inherits row background — helps zebra themes separate cards.
    lines.push(Line::from(Span::styled(" ", base)));
    lines
}

fn wrap_prefixed(
    content: &str,
    header: &str,
    indent: &str,
    content_width: usize,
    base: Style,
) -> Vec<Line<'static>> {
    let opts = Options::new(content_width).break_words(true);
    let mut parts: Vec<String> = wrap(content, &opts)
        .into_iter()
        .map(|c| c.into_owned())
        .collect();

    if parts.len() > MAX_CONTENT_LINES {
        parts.truncate(MAX_CONTENT_LINES);
        if let Some(last) = parts.last_mut() {
            *last = truncate_with_ellipsis(last, content_width);
        }
    }

    parts
        .into_iter()
        .enumerate()
        .map(|(i, part)| {
            if i == 0 {
                Line::from(Span::styled(format!("{header}{part}"), base))
            } else {
                Line::from(Span::styled(format!("{indent}{part}"), base))
            }
        })
        .collect()
}

fn pad_trunc(s: &str, width: usize) -> String {
    let w = s.width();
    if w == width {
        return s.to_string();
    }
    if w > width {
        return truncate_with_ellipsis(s, width);
    }
    format!("{s}{}", " ".repeat(width - w))
}

fn truncate_with_ellipsis(s: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    if s.width() <= width {
        return s.to_string();
    }
    if width == 1 {
        return "…".into();
    }
    let mut out = String::new();
    for ch in s.chars() {
        let next = out.width() + UnicodeWidthChar::width(ch).unwrap_or(0);
        if next > width - 1 {
            break;
        }
        out.push(ch);
    }
    out.push('…');
    out
}

fn format_time(raw: Option<&str>) -> String {
    let Some(raw) = raw else {
        return "—".into();
    };
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return dt.with_timezone(&Local).format("%d.%m %H:%M").to_string();
    }
    raw.chars().take(16).collect()
}
