use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::{App, FormMode, Screen};

pub struct CategoryForm;

impl CategoryForm {
    pub fn new() -> Self {
        Self
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, app: &App) {
        let title = match app.current_screen {
            Screen::CategoryForm(FormMode::Add) => "Thêm danh mục mới",
            Screen::CategoryForm(FormMode::Edit(_)) => "Sửa danh mục",
            _ => "Danh mục",
        };

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Min(0)])
            .split(area);

        let name = Paragraph::new(format!("Tên danh mục: {}|", app.category_form.name))
            .block(Block::default().borders(Borders::ALL).title("Tên"))
            .style(Style::default().fg(Color::Cyan));

        frame.render_widget(name, chunks[0]);

        let title_block = Paragraph::new(title)
            .block(Block::default().borders(Borders::ALL).style(Style::default().fg(Color::Yellow)));
        frame.render_widget(title_block, Rect { y: area.y, height: 1, ..area });
    }
}
