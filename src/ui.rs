use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::App;
use crate::widgets::{footer::Footer, header::Header};

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0), Constraint::Length(3)])
        .split(frame.area());

    Header::render(frame, layout[0]);

    // Nội dung chính — placeholder
    let content = Paragraph::new("Chào mừng đến với TUI App!\n\nBắt đầu xây dựng ứng dụng của bạn từ đây.")
        .block(Block::default().borders(Borders::ALL).title("Home"))
        .style(Style::default().fg(Color::White));

    frame.render_widget(content, layout[1]);

    Footer::render(frame, layout[2], app);
}
