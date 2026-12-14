use ratatui::prelude::*;
use ratatui::widgets::{Clear, Paragraph};

use crate::app::App;
use crate::ui::widgets::title_block;

pub fn draw(frame: &mut Frame, app: &App) {
    let palette = app.palette();
    let area = centered_rect(46, 7, frame.area());
    frame.render_widget(Clear, area);

    let block = title_block("Выход из аккаунта", palette);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Length(1)])
        .split(inner);

    frame.render_widget(
        Paragraph::new("Токены будут удалены.\nВыйти из аккаунта?")
            .style(Style::default().fg(palette.content_fg)),
        chunks[0],
    );
    frame.render_widget(
        Paragraph::new("y / Enter — выйти · n / Esc — отмена")
            .style(Style::default().fg(palette.hint)),
        chunks[1],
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
