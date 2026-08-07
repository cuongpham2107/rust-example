use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::App;

pub struct Footer;

impl Footer {
    pub fn render(frame: &mut Frame, area: Rect, _app: &App) {
        let hints = vec![
            Span::styled("(q) Thoát", Style::default().fg(Color::Red)),
            Span::styled(" | ", Style::default().fg(Color::White)),
            Span::styled("(Esc) Thoát", Style::default().fg(Color::Red)),
        ];

        let footer = Paragraph::new(Line::from(hints)).block(Block::default().borders(Borders::ALL));

        frame.render_widget(footer, area);
    }
}
