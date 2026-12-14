use ratatui::prelude::*;
use ratatui::widgets::{Clear, Paragraph};

use crate::app::{App, LoginField};
use crate::theme::Palette;
use crate::ui::widgets::{status_line, title_block};

pub fn draw(frame: &mut Frame, app: &App) {
    let palette = app.palette();
    let area = centered_rect(60, 14, frame.area());
    frame.render_widget(Clear, area);

    let block = title_block("mpcli · вход в Мегаплан", palette);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(inner);

    frame.render_widget(
        Paragraph::new("Host (например https://account.megaplan.ru)")
            .style(Style::default().fg(palette.hint)),
        chunks[0],
    );
    frame.render_widget(
        field_line(
            &app.login_host,
            app.login_field == LoginField::Host,
            false,
            palette,
        ),
        chunks[1],
    );

    frame.render_widget(
        Paragraph::new("Логин").style(Style::default().fg(palette.hint)),
        chunks[2],
    );
    frame.render_widget(
        field_line(
            &app.login_username,
            app.login_field == LoginField::Username,
            false,
            palette,
        ),
        chunks[3],
    );

    frame.render_widget(
        Paragraph::new("Пароль").style(Style::default().fg(palette.hint)),
        chunks[4],
    );
    frame.render_widget(
        field_line(
            &app.login_password,
            app.login_field == LoginField::Password,
            true,
            palette,
        ),
        chunks[5],
    );

    let hint = if app.login_busy {
        "Подключение…"
    } else {
        "Tab — поле · Enter — войти · q — выход"
    };
    frame.render_widget(
        Paragraph::new(hint).style(Style::default().fg(palette.hint)),
        chunks[6],
    );

    if let Some(err) = &app.login_error {
        frame.render_widget(
            Paragraph::new(err.as_str()).style(Style::default().fg(palette.error)),
            chunks[7],
        );
    }

    frame.render_widget(status_line(&app.status, palette), chunks[8]);
}

fn field_line(value: &str, focused: bool, secret: bool, palette: Palette) -> Paragraph<'static> {
    let display = if secret {
        "*".repeat(value.chars().count())
    } else {
        value.to_string()
    };
    let style = if focused {
        Style::default()
            .fg(palette.field_focus_fg)
            .bg(palette.field_focus_bg)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(palette.field_fg)
    };
    let text = if display.is_empty() && focused {
        " ".to_string()
    } else {
        display
    };
    Paragraph::new(text).style(style)
}

fn centered_rect(percent_x: u16, height: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(height),
            Constraint::Fill(1),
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
