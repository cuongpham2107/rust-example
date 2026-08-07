use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub struct Header;

impl Header {
    pub fn render(frame: &mut Frame, area: Rect) {
        let header = Paragraph::new("TUI App")
            .block(Block::default().borders(Borders::ALL).style(Style::default().fg(Color::Cyan)))
            .style(Style::default().fg(Color::Cyan));

        frame.render_widget(header, area);
    }
}
