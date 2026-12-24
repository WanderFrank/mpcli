use chrono::{DateTime, Local};
use ratatui::prelude::*;
use ratatui::widgets::{List, ListItem, ListState};
use textwrap::{wrap, Options};
use unicode_width::UnicodeWidthStr;

use crate::api::chats::ChatItem;
use crate::app::App;
use crate::theme::Palette;
use crate::ui::widgets::{fill_canvas, status_line, title_block};

const HIGHLIGHT_SYMBOL: &str = "› ";
const MAX_PREVIEW_LINES: usize = 3;

pub fn draw(frame: &mut Frame, app: &App) {
    let palette = app.palette();
    fill_canvas(frame, frame.area(), palette);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(1)])
        .split(frame.area());

    let title = if app.chat_search.is_empty() {
        format!("mpcli · {} · чаты", app.config.host)
    } else {
        format!(
            "mpcli · {} · чаты · поиск «{}»",
            app.config.host, app.chat_search
        )
    };
    let block = title_block(&title, palette);
    let inner = block.inner(chunks[0]);
    let row_width = inner
        .width
        .saturating_sub(HIGHLIGHT_SYMBOL.width() as u16)
        .max(20) as usize;

    let items: Vec<ListItem> = app
        .chat_items
        .iter()
        .enumerate()
        .map(|(i, chat)| {
            let style = palette.item_style(i, chat.unread);
            let section_end = chat.pinned_for_all
                && app
                    .chat_items
                    .get(i + 1)
                    .is_some_and(|next| !next.pinned_for_all);
            ListItem::new(chat_lines(
                chat,
                row_width,
                palette,
                style,
                section_end,
            ))
            .style(style)
        })
        .collect();

    let list = List::new(items)
        .block(block)
        .style(palette.canvas_style())
        .highlight_style(palette.highlight_style())
        .highlight_symbol(HIGHLIGHT_SYMBOL);

    let mut state = ListState::default().with_selected(Some(app.chat_selected));
    frame.render_stateful_widget(list, chunks[0], &mut state);
    frame.render_widget(status_line(&app.status, palette), chunks[1]);
}

fn chat_lines(
    chat: &ChatItem,
    row_width: usize,
    palette: Palette,
    base: Style,
    section_end: bool,
) -> Vec<Line<'static>> {
    let mark = if chat.unread { "●" } else { " " };
    let pin = if chat.pinned_for_all {
        "★"
    } else if chat.is_attached {
        "*"
    } else {
        " "
    };
    let time = format_time(Some(chat.time.as_str()));
    let mut meta_extra = String::new();
    if chat.pinned_for_all {
        meta_extra.push_str(" · для всех");
    }
    if chat.is_employee() {
        meta_extra.push_str(" · сотрудник");
    } else if chat.is_private {
        meta_extra.push_str(" · личн");
    }
    if chat.unread_count > 0 {
        meta_extra.push_str(&format!(" · +{}", chat.unread_count));
    }
    if chat.is_topic() && !chat.subscribed {
        meta_extra.push_str(" · 🔕");
    }

    let mut lines = Vec::new();
    lines.push(Line::from(vec![Span::styled(
        format!("{mark}{pin} {time}{meta_extra}"),
        base.fg(palette.meta_fg),
    )]));

    lines.push(Line::from(vec![Span::styled(
        format!("  {}", chat.title),
        base.fg(palette.sender_fg).add_modifier(Modifier::BOLD),
    )]));

    if !chat.preview.is_empty() {
        let content_width = row_width.saturating_sub(2).max(8);
        let opts = Options::new(content_width).break_words(true);
        let mut parts: Vec<String> = wrap(&chat.preview, &opts)
            .into_iter()
            .map(|c| c.into_owned())
            .collect();

        if parts.len() > MAX_PREVIEW_LINES {
            parts.truncate(MAX_PREVIEW_LINES);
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

    if section_end {
        lines.push(Line::from(Span::styled(" ", base)));
        lines.push(Line::from(Span::styled(
            "─".repeat(row_width.min(40)),
            base.fg(palette.border),
        )));
    }

    lines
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
        let next = out.width() + unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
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
    if raw.is_empty() {
        return "—".into();
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return dt.with_timezone(&Local).format("%d.%m %H:%M").to_string();
    }
    raw.chars().take(16).collect()
}
