use ratatui::prelude::*;
use ratatui::widgets::{Clear, Paragraph};

use crate::app::App;
use crate::ui::widgets::title_block;

pub fn draw(frame: &mut Frame, app: &App) {
    let palette = app.palette();
    let area = centered_rect(60, 8, frame.area());
    frame.render_widget(Clear, area);

    let block = title_block("Поиск по ленте", palette);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(inner);

    let active = if app.feed_search.is_empty() {
        "сейчас: без поиска".to_string()
    } else {
        format!("сейчас: «{}»", app.feed_search)
    };
    frame.render_widget(
        Paragraph::new(active).style(Style::default().fg(palette.hint)),
        chunks[0],
    );

    let input = if app.feed_search_input.is_empty() {
        " ".to_string()
    } else {
        app.feed_search_input.clone()
    };
    frame.render_widget(
        Paragraph::new(input).style(
            Style::default()
                .fg(palette.field_focus_fg)
                .bg(palette.field_focus_bg)
                .add_modifier(Modifier::BOLD),
        ),
        chunks[1],
    );

    frame.render_widget(
        Paragraph::new("Enter — искать · пустой Enter — сбросить · Esc — закрыть")
            .style(Style::default().fg(palette.hint)),
        chunks[3],
    );
}

fn centered_rect(percent_x: u16, height: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(area.height.saturating_sub(height) / 2),
            Constraint::Length(height),
            Constraint::Min(0),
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
