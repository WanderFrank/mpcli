use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Clear, Paragraph};

use crate::theme::Palette;

pub fn fill_canvas(frame: &mut Frame, area: Rect, palette: Palette) {
    if palette.canvas_bg.is_some() {
        frame.render_widget(Block::default().style(palette.canvas_style()), area);
    }
}

/// Erase underlying widgets, then paint the theme canvas (for modal overlays).
pub fn clear_canvas(frame: &mut Frame, area: Rect, palette: Palette) {
    frame.render_widget(Clear, area);
    fill_canvas(frame, area, palette);
}

pub fn title_block(title: &str, palette: Palette) -> Block<'_> {
    Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(palette.text(palette.border))
        .style(palette.canvas_style())
}

pub fn status_line(text: &str, palette: Palette) -> Paragraph<'_> {
    Paragraph::new(text).style(palette.text(palette.status))
}
