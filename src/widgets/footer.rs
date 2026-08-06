use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::{App, Screen};

pub struct Footer;

impl Footer {
    pub fn new() -> Self {
        Self
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, app: &App) {
        let hints = match app.current_screen {
            Screen::ProductList => vec![
                Span::styled("(a) Them", Style::default().fg(Color::Green)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(Enter) Xem chi tiet", Style::default().fg(Color::Cyan)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(j/k) Di chuyen", Style::default().fg(Color::Yellow)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(q) Thoat", Style::default().fg(Color::Red)),
            ],
            Screen::ProductForm(_) => vec![
                Span::styled("(Tab) Chuyen o", Style::default().fg(Color::Green)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(Enter) Luu", Style::default().fg(Color::Cyan)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(Esc) Huy", Style::default().fg(Color::Red)),
            ],
            Screen::ProductDetail(_) => vec![
                Span::styled("(e) Sua", Style::default().fg(Color::Green)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(d) Xoa", Style::default().fg(Color::Red)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(Esc) Quay lai", Style::default().fg(Color::Yellow)),
            ],
            Screen::DeleteConfirm(_) => vec![
                Span::styled("(y) Xac nhan xoa", Style::default().fg(Color::Red)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(n) Huy", Style::default().fg(Color::Green)),
            ],
            Screen::Exiting => vec![Span::styled(
                "Dang thoat...",
                Style::default().fg(Color::DarkGray),
            )],
        };

        let footer = Paragraph::new(Line::from(hints))
            .block(Block::default().borders(Borders::ALL));

        frame.render_widget(footer, area);
    }
}
