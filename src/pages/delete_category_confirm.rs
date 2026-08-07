use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

use crate::app::App;

pub struct DeleteCategoryConfirm;

impl DeleteCategoryConfirm {
    pub fn new() -> Self {
        Self
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, app: &App) {
        let category_id = match app.current_screen {
            crate::app::Screen::CategoryDeleteConfirm(id) => id,
            _ => return,
        };

        let category = match app.category_store.find_by_id(category_id) {
            Some(c) => c,
            None => return,
        };

        let overlay = Paragraph::new("")
            .block(Block::default().style(Style::default().bg(Color::DarkGray)));
        frame.render_widget(overlay, area);

        let popup_area = centered_rect(50, 30, area);
        frame.render_widget(Clear, popup_area);

        let msg = Paragraph::new(format!(
            "Xoá danh mục \"{}\" (ID: {})?\n\n\
             (y) Xác nhận  |  (n) Huỷ",
            category.name, category.id
        ))
        .block(Block::default().borders(Borders::ALL).title("Xác nhận xoá"))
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
