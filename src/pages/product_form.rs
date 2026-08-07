use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::{App, FormMode, Screen};

pub struct ProductForm;

impl ProductForm {
    pub fn new() -> Self {
        Self
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, app: &App) {
        let title = match app.current_screen {
            Screen::ProductForm(FormMode::Add) => "Thêm sản phẩm mới",
            Screen::ProductForm(FormMode::Edit(_)) => "Sửa sản phẩm",
            _ => "Sản phẩm",
        };

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Min(3),
            ])
            .split(area);

        // Tên
        let name_style = if app.form.active_field == 0 {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default()
        };
        let name = Paragraph::new(format!("Tên sản phẩm: {}|", app.form.name))
            .block(Block::default().borders(Borders::ALL).title("Tên"))
            .style(name_style);
        frame.render_widget(name, chunks[0]);

        // Giá
        let price_style = if app.form.active_field == 1 {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default()
        };
        let price = Paragraph::new(format!("Giá: {}|", app.form.price))
            .block(Block::default().borders(Borders::ALL).title("Giá"))
            .style(price_style);
        frame.render_widget(price, chunks[1]);

        // Mô tả
        let desc_style = if app.form.active_field == 2 {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default()
        };
        let desc = Paragraph::new(format!("Mô tả: {}|", app.form.description))
            .block(Block::default().borders(Borders::ALL).title("Mô tả"))
            .style(desc_style);
        frame.render_widget(desc, chunks[2]);

        // Danh mục
        let cat_name = app
            .form
            .selected_category_id
            .and_then(|cid| app.category_store.find_by_id(cid))
            .map(|c| c.name.as_str())
            .unwrap_or("Chưa chọn (nhấn c để chọn)");
        let cat = Paragraph::new(format!("Danh mục: {}", cat_name))
            .block(Block::default().borders(Borders::ALL).title("Danh mục"))
            .style(Style::default().fg(Color::Magenta));
        frame.render_widget(cat, chunks[3]);

        // Title
        let title_block = Paragraph::new(title)
            .block(Block::default().borders(Borders::ALL).style(Style::default().fg(Color::Yellow)));
        frame.render_widget(title_block, Rect { y: area.y, height: 1, ..area });
    }
}
