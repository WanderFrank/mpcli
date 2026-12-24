use chrono::{DateTime, Local};
use ratatui::prelude::*;
use ratatui::widgets::{List, ListItem, ListState, Scrollbar, ScrollbarOrientation, ScrollbarState};
use textwrap::{wrap, Options};
use unicode_width::UnicodeWidthStr;

use crate::api::entity::EntityDetail;
use crate::app::App;
use crate::theme::Palette;
use crate::ui::widgets::{fill_canvas, status_line, title_block};

const HIGHLIGHT_SYMBOL: &str = "› ";

pub fn draw(frame: &mut Frame, app: &mut App) {
    let palette = app.palette();
    fill_canvas(frame, frame.area(), palette);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(1)])
        .split(frame.area());

    if app.detail_loading && app.detail.is_none() {
        let loading_title = if app.detail_is_chat() {
            "Чат · загрузка…"
        } else {
            "Карточка · загрузка…"
        };
        let block = title_block(loading_title, palette);
        frame.render_widget(block, chunks[0]);
        frame.render_widget(status_line(&app.status, palette), chunks[1]);
        return;
    }

    let Some(detail) = app.detail.as_ref() else {
        let block = title_block("Карточка", palette);
        frame.render_widget(block, chunks[0]);
        frame.render_widget(status_line(&app.status, palette), chunks[1]);
        return;
    };

    let chat = detail.content_type == "Topic";
    let title = if chat {
        if detail.subscribed {
            format!("Чат · {}", detail.title)
        } else {
            format!("Чат · {} · 🔕", detail.title)
        }
    } else {
        format!(
            "{} #{} · {}",
            detail.content_type, detail.id, detail.title
        )
    };
    let block = title_block(&title, palette);
    let inner = block.inner(chunks[0]);

    let symbol_w = HIGHLIGHT_SYMBOL.width() as u16;
    // Reserve one column for the scrollbar track.
    let text_width = inner
        .width
        .saturating_sub(symbol_w + 1)
        .max(20) as usize;

    let lines = if chat {
        build_chat_lines(detail, text_width, palette)
    } else {
        build_lines(detail, text_width, palette)
    };
    let line_count = lines.len() as u16;
    let view_h = inner.height;
    if app.detail_prepend_scroll {
        if app.detail_prepend_to_top {
            app.detail_scroll = 0;
        } else {
            let added = line_count.saturating_sub(app.detail_line_count);
            app.detail_scroll = app.detail_scroll.saturating_add(added);
        }
        app.detail_prepend_scroll = false;
        app.detail_prepend_to_top = false;
    }
    if app.detail_stick_bottom {
        app.detail_scroll = line_count.saturating_sub(1);
        app.detail_stick_bottom = false;
    }
    let counts_changed =
        app.detail_line_count != line_count || app.detail_view_height != view_h;
    app.detail_line_count = line_count;
    app.detail_view_height = view_h;
    if line_count == 0 {
        app.detail_scroll = 0;
    } else {
        app.detail_scroll = app.detail_scroll.min(line_count - 1);
    }
    // Keep "строка N/M" accurate once layout is known; leave transient messages alone.
    if counts_changed
        && !app.status.starts_with("Открыто")
        && !app.status.starts_with("Загрузка")
    {
        app.update_detail_status();
    }

    let canvas = palette.canvas_style();
    let items: Vec<ListItem> = lines
        .into_iter()
        .map(|line| ListItem::new(line).style(canvas))
        .collect();
    let list = List::new(items)
        .block(block)
        .style(canvas)
        .highlight_style(palette.highlight_style())
        .highlight_symbol(HIGHLIGHT_SYMBOL);

    let selected = app.detail_scroll as usize;
    let mut state = ListState::default().with_selected(Some(selected));
    frame.render_stateful_widget(list, chunks[0], &mut state);

    if line_count > view_h && view_h > 0 {
        let mut scroll_state = ScrollbarState::new(line_count as usize)
            .position(selected);
        frame.render_stateful_widget(
            Scrollbar::new(ScrollbarOrientation::VerticalRight)
                .begin_symbol(Some("↑"))
                .end_symbol(Some("↓"))
                .thumb_symbol("█")
                .track_symbol(Some("│")),
            inner,
            &mut scroll_state,
        );
    }

    frame.render_widget(status_line(&app.status, palette), chunks[1]);
}

fn build_chat_lines(detail: &EntityDetail, width: usize, palette: Palette) -> Vec<Line<'static>> {
    let mut lines: Vec<Line<'static>> = Vec::new();

    if detail.comments_has_more {
        lines.push(Line::from(Span::styled(
            "… более ранние сообщения — листайте вверх",
            palette.text(palette.hint),
        )));
        lines.push(blank_line(palette));
    } else if !detail.description.trim().is_empty() {
        lines.push(Line::from(Span::styled(
            "начало обсуждения",
            palette.text(palette.meta_fg).add_modifier(Modifier::BOLD),
        )));
        for part in wrap_plain(&detail.description, width) {
            lines.push(Line::from(Span::styled(
                part,
                palette.text(palette.content_fg),
            )));
        }
        lines.push(blank_line(palette));
    }

    if detail.comments.is_empty() && !detail.comments_has_more {
        if detail.description.trim().is_empty() {
            lines.push(Line::from(Span::styled(
                "Сообщений нет",
                palette.text(palette.hint),
            )));
        }
    } else {
        for (i, c) in detail.comments.iter().enumerate() {
            if i > 0 {
                lines.push(separator(width, palette));
            }
            push_comment_lines(&mut lines, c, width, palette);
        }
    }

    lines
}

fn build_lines(detail: &EntityDetail, width: usize, palette: Palette) -> Vec<Line<'static>> {
    let mut lines: Vec<Line<'static>> = Vec::new();

    lines.push(Line::from(Span::styled(
        detail.title.clone(),
        palette.text(palette.sender_fg).add_modifier(Modifier::BOLD),
    )));
    lines.push(blank_line(palette));

    lines.push(Line::from(Span::styled(
        "Описание",
        palette.text(palette.meta_fg).add_modifier(Modifier::BOLD),
    )));
    if detail.description.trim().is_empty() {
        lines.push(Line::from(Span::styled("—", palette.text(palette.hint))));
    } else {
        for part in wrap_plain(&detail.description, width) {
            lines.push(Line::from(Span::styled(
                part,
                palette.text(palette.content_fg),
            )));
        }
    }

    lines.push(blank_line(palette));
    let comments_title = if detail.comments_has_more {
        format!("Комментарии ({}+)", detail.comments.len())
    } else {
        format!("Комментарии ({})", detail.comments.len())
    };
    lines.push(Line::from(Span::styled(
        comments_title,
        palette.text(palette.meta_fg).add_modifier(Modifier::BOLD),
    )));
    lines.push(separator(width, palette));

    if detail.comments.is_empty() && !detail.comments_has_more {
        lines.push(Line::from(Span::styled(
            "Комментариев нет",
            palette.text(palette.hint),
        )));
    } else {
        for (i, c) in detail.comments.iter().enumerate() {
            if i > 0 {
                lines.push(separator(width, palette));
            }
            push_comment_lines(&mut lines, c, width, palette);
        }
        if detail.comments_has_more {
            lines.push(blank_line(palette));
            lines.push(Line::from(Span::styled(
                "… ещё комментарии — листайте вниз",
                palette.text(palette.hint),
            )));
        }
    }

    lines
}

fn push_comment_lines(
    lines: &mut Vec<Line<'static>>,
    c: &crate::api::entity::CommentItem,
    width: usize,
    palette: Palette,
) {
    let author = if c.author.is_empty() {
        "—"
    } else {
        c.author.as_str()
    };
    let mut meta = format!("{} · {}", author, format_time(&c.time));
    if c.likes_count > 0 {
        meta.push_str(&format!(" · ♥ {}", c.likes_count));
    }
    if c.views_count > 0 {
        meta.push_str(&format!(" · 👁 {}", c.views_count));
    }
    if c.attaches_count > 0 {
        meta.push_str(&format!(" · 📎 {}", c.attaches_count));
    }
    lines.push(Line::from(Span::styled(
        meta,
        palette.text(palette.sender_fg).add_modifier(Modifier::BOLD),
    )));
    if c.text.trim().is_empty() && c.attaches_count == 0 {
        lines.push(Line::from(Span::styled(
            "(пусто)",
            palette.text(palette.hint),
        )));
    } else if !c.text.trim().is_empty() {
        for part in wrap_plain(&c.text, width) {
            lines.push(Line::from(Span::styled(
                part,
                palette.text(palette.content_fg),
            )));
        }
    }
    if c.attaches_count > 0 {
        if !c.attach_names.is_empty() {
            for name in &c.attach_names {
                lines.push(Line::from(Span::styled(
                    format!("  📎 {name}"),
                    palette.text(palette.meta_fg),
                )));
            }
            let extra = c.attaches_count.saturating_sub(c.attach_names.len() as u64);
            if extra > 0 {
                lines.push(Line::from(Span::styled(
                    format!("  📎 …и ещё {extra}"),
                    palette.text(palette.hint),
                )));
            }
        } else {
            lines.push(Line::from(Span::styled(
                format!("  📎 вложений: {}", c.attaches_count),
                palette.text(palette.meta_fg),
            )));
        }
    }
}

fn wrap_plain(text: &str, width: usize) -> Vec<String> {
    let opts = Options::new(width.max(8)).break_words(true);
    wrap(text, &opts)
        .into_iter()
        .map(|c| c.into_owned())
        .collect()
}

fn blank_line(palette: Palette) -> Line<'static> {
    Line::from(Span::styled(" ", palette.canvas_style()))
}

fn separator(width: usize, palette: Palette) -> Line<'static> {
    let w = width.min(40);
    Line::from(Span::styled(
        "─".repeat(w),
        palette.text(palette.border),
    ))
}

fn format_time(raw: &str) -> String {
    if raw.is_empty() {
        return "—".into();
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return dt.with_timezone(&Local).format("%d.%m.%Y %H:%M").to_string();
    }
    raw.chars().take(19).collect()
}
