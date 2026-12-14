use ratatui::prelude::*;
use ratatui::widgets::{Clear, Paragraph};

use crate::app::{App, Screen};
use crate::ui::widgets::title_block;

pub fn draw(frame: &mut Frame, app: &App) {
    let palette = app.palette();
    let area = centered_rect(60, 8, frame.area());
    frame.render_widget(Clear, area);

    let (title, active_query, input) = match app.screen {
        Screen::Chats => (
            "Поиск по чатам",
            app.chat_search.as_str(),
            app.chat_search_input.as_str(),
        ),
        _ => (
            "Поиск по ленте",
            app.feed_search.as_str(),
            app.feed_search_input.as_str(),
        ),
    };

    let block = title_block(title, palette);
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

    let active = if active_query.is_empty() {
        "сейчас: без поиска".to_string()
    } else {
        format!("сейчас: «{active_query}»")
    };
    frame.render_widget(
        Paragraph::new(active).style(Style::default().fg(palette.hint)),
        chunks[0],
    );

    let input = if input.is_empty() {
        " ".to_string()
    } else {
        input.to_string()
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
