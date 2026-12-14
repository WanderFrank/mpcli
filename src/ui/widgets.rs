use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::theme::Palette;

pub fn title_block(title: &str, palette: Palette) -> Block<'_> {
    Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(Style::default().fg(palette.border))
}

pub fn status_line(text: &str, palette: Palette) -> Paragraph<'_> {
    Paragraph::new(text).style(Style::default().fg(palette.status))
}
