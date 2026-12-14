use ratatui::prelude::*;
use ratatui::widgets::{Clear, List, ListItem, ListState, Paragraph};

use crate::app::App;
use crate::theme::ColorTheme;
use crate::ui::widgets::title_block;

pub fn draw(frame: &mut Frame, app: &App) {
    let palette = app.palette();
    let area = centered_rect(56, 60, frame.area());
    frame.render_widget(Clear, area);

    let title = format!("Тема · сейчас: {}", app.config.color_theme.label());
    let block = title_block(&title, palette);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(2)])
        .split(inner);

    let items: Vec<ListItem> = ColorTheme::ALL
        .iter()
        .map(|theme| {
            let mark = if *theme == app.config.color_theme {
                "●"
            } else {
                " "
            };
            let zebra = if theme.palette().has_zebra() {
                " · полосы"
            } else {
                ""
            };
            ListItem::new(format!(
                "{mark} {} — {}{zebra}",
                theme.label(),
                theme.description()
            ))
        })
        .collect();

    let list = List::new(items)
        .highlight_style(palette.highlight_style())
        .highlight_symbol("› ");

    let mut state = ListState::default().with_selected(Some(app.theme_selected));
    frame.render_stateful_widget(list, chunks[0], &mut state);

    frame.render_widget(
        Paragraph::new("Enter — выбрать · Esc — закрыть")
            .style(Style::default().fg(palette.hint)),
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
