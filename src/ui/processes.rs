use chrono::{DateTime, Local};
use ratatui::prelude::*;
use ratatui::widgets::{List, ListItem, ListState};
use textwrap::{wrap, Options};
use unicode_width::UnicodeWidthStr;

use crate::api::processes::DealItem;
use crate::app::App;
use crate::theme::Palette;
use crate::ui::widgets::{fill_canvas, status_line, title_block};

const HIGHLIGHT_SYMBOL: &str = "› ";
const MAX_META_LINES: usize = 2;

pub fn draw(frame: &mut Frame, app: &App) {
    let palette = app.palette();
    fill_canvas(frame, frame.area(), palette);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(1)])
        .split(frame.area());

    let title = format!(
        "mpcli · {} · процессы · {} · {}",
        app.config.host,
        app.current_program_title(),
        app.current_process_filter_title()
    );
    let block = title_block(&title, palette);
    let inner = block.inner(chunks[0]);
    let row_width = inner
        .width
        .saturating_sub(HIGHLIGHT_SYMBOL.width() as u16)
        .max(20) as usize;

    let items: Vec<ListItem> = if app.deal_loading && app.deal_items.is_empty() {
        vec![ListItem::new("Загрузка процессов…").style(palette.text(palette.hint))]
    } else if app.deal_items.is_empty() {
        let msg = if app.config.process_program_id.is_empty() {
            "Выберите схему (s)"
        } else {
            "Нет процессов в фильтре"
        };
        vec![ListItem::new(msg).style(palette.text(Color::Yellow))]
    } else {
        app.deal_items
            .iter()
            .enumerate()
            .map(|(i, deal)| {
                let style = palette.item_style(i, false);
                ListItem::new(deal_lines(deal, row_width, palette, style)).style(style)
            })
            .collect()
    };

    let list = List::new(items)
        .block(block)
        .style(palette.canvas_style())
        .highlight_style(palette.highlight_style())
        .highlight_symbol(HIGHLIGHT_SYMBOL);

    let mut state = ListState::default().with_selected(Some(app.deal_selected));
    frame.render_stateful_widget(list, chunks[0], &mut state);
    frame.render_widget(status_line(&app.status, palette), chunks[1]);
}

fn deal_lines(
    deal: &DealItem,
    row_width: usize,
    palette: Palette,
    base: Style,
) -> Vec<Line<'static>> {
    let time = format_time(Some(deal.time.as_str()));
    let mut meta_parts = Vec::new();
    if !deal.number.is_empty() {
        meta_parts.push(format!("#{}", deal.number));
    }
    if !deal.state.is_empty() {
        meta_parts.push(deal.state.clone());
    }
    if !deal.contractor.is_empty() {
        meta_parts.push(deal.contractor.clone());
    }
    let meta = meta_parts.join(" · ");

    let mut lines = Vec::new();
    let title_opts = Options::new(row_width).break_words(false);
    let title_wrapped = wrap(&deal.title, &title_opts);
    for (i, part) in title_wrapped.into_iter().take(2).enumerate() {
        let prefix = if i == 0 {
            format!("{time} ")
        } else {
            " ".repeat(time.width().max(5) + 1)
        };
        lines.push(Line::from(vec![
            Span::styled(prefix, base.patch(Style::new().fg(palette.hint))),
            Span::styled(part.to_string(), base),
        ]));
    }

    if !meta.is_empty() {
        let meta_opts = Options::new(row_width).break_words(false);
        for part in wrap(&meta, &meta_opts).into_iter().take(MAX_META_LINES) {
            lines.push(Line::from(Span::styled(
                part.to_string(),
                base.patch(Style::new().fg(palette.hint)),
            )));
        }
    }

    if lines.is_empty() {
        lines.push(Line::from(Span::styled(deal.title.clone(), base)));
    }
    lines
}

fn format_time(raw: Option<&str>) -> String {
    let Some(raw) = raw.filter(|s| !s.is_empty()) else {
        return "     ".into();
    };
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return dt.with_timezone(&Local).format("%d.%m").to_string();
    }
    let date_part: String = raw.chars().take(10).collect();
    if let Ok(d) = chrono::NaiveDate::parse_from_str(&date_part, "%Y-%m-%d") {
        return d.format("%d.%m").to_string();
    }
    raw.chars().take(5).collect()
}
