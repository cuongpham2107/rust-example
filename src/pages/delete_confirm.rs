use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph, Clear},
    Frame,
};

use crate::app::App;

pub struct DeleteConfirm;

impl DeleteConfirm {
    pub fn new() -> Self {
        Self
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, app: &App) {
        let product_id = match app.current_screen {
            crate::app::Screen::DeleteConfirm(id) => id,
            _ => return,
        };

        let product = match app.store.find_by_id(product_id) {
            Some(p) => p,
            None => return,
        };

        // Làm mờ nền
        let overlay = Paragraph::new("").block(Block::default().style(Style::default().bg(Color::DarkGray)));
        frame.render_widget(overlay, area);

        // Popup ở giữa
        let popup_area = centered_rect(50, 30, area);
        frame.render_widget(Clear, popup_area);

        let _popup_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Length(2)])
            .split(popup_area);

        let msg = Paragraph::new(format!(
            "Xoa san pham \"{}\" (ID: {})?\n\
             Gia: ${:.2}\n\n\
             (y) Xac nhan  |  (n) Huy",
            product.name, product.id, product.price
        ))
        .block(Block::default().borders(Borders::ALL).title("Xac nhan xoa"))
        .style(Style::default().fg(Color::Red));

        frame.render_widget(msg, popup_area);
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
