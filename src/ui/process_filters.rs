use ratatui::prelude::*;
use ratatui::widgets::{List, ListItem, ListState, Paragraph};

use crate::app::App;
use crate::ui::widgets::{clear_canvas, title_block};

pub fn draw(frame: &mut Frame, app: &App) {
    let palette = app.palette();
    let area = centered_rect(50, 70, frame.area());
    clear_canvas(frame, area, palette);

    let title = format!(
        "Фильтр процессов · сейчас: {}",
        app.current_process_filter_title()
    );
    let block = title_block(&title, palette);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(1)])
        .split(inner);

    if app.process_filters_loading && app.process_filters.is_empty() {
        frame.render_widget(
            Paragraph::new("Загрузка фильтров…").style(palette.text(palette.hint)),
            chunks[0],
        );
    } else if app.process_filters.is_empty() {
        frame.render_widget(
            Paragraph::new("Фильтры не найдены").style(palette.text(Color::Yellow)),
            chunks[0],
        );
    } else {
        let items: Vec<ListItem> = app
            .process_filters
            .iter()
            .map(|f| {
                let mark = if f.id == app.config.process_filter_id {
                    "●"
                } else {
                    " "
                };
                let count = f
                    .count
                    .map(|c| format!(" ({c})"))
                    .unwrap_or_default();
                ListItem::new(format!("{mark} {}{count}", f.display_title()))
                    .style(palette.text(palette.field_fg))
            })
            .collect();

        let list = List::new(items)
            .style(palette.canvas_style())
            .highlight_style(palette.highlight_style())
            .highlight_symbol("› ");

        let mut state = ListState::default().with_selected(Some(app.process_filter_selected));
        frame.render_stateful_widget(list, chunks[0], &mut state);
    }

    frame.render_widget(
        Paragraph::new("Enter — выбрать · Esc — закрыть · r — обновить список")
            .style(palette.text(palette.hint)),
        chunks[1],
    );
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}
