use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::App;

pub struct ProductDetail;

impl ProductDetail {
    pub fn new() -> Self {
        Self
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, app: &App) {
        let product_id = match app.current_screen {
            crate::app::Screen::ProductDetail(id) => id,
            _ => return,
        };

        let product = match app.store.find_by_id(product_id) {
            Some(p) => p,
            None => {
                frame.render_widget(
                    Paragraph::new("Sản phẩm không tồn tại")
                        .block(Block::default().borders(Borders::ALL)),
                    area,
                );
                return;
            }
        };

        let cat_name = product
            .category_id
            .and_then(|cid| app.category_store.find_by_id(cid))
            .map(|c| c.name.as_str())
            .unwrap_or("—");

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Min(0),
            ])
            .split(area);

        let id = Paragraph::new(format!("ID: {}", product.id))
            .block(Block::default().borders(Borders::ALL).title("ID"))
            .style(Style::default().fg(Color::Yellow));
        frame.render_widget(id, chunks[0]);

        let name = Paragraph::new(format!("Tên: {}", product.name))
            .block(Block::default().borders(Borders::ALL).title("Tên"))
            .style(Style::default().fg(Color::Green));
        frame.render_widget(name, chunks[1]);

        let price = Paragraph::new(format!("Giá: ${:.2}", product.price))
            .block(Block::default().borders(Borders::ALL).title("Giá"))
            .style(Style::default().fg(Color::Cyan));
        frame.render_widget(price, chunks[2]);

        let cat = Paragraph::new(format!("Danh mục: {}", cat_name))
            .block(Block::default().borders(Borders::ALL).title("Danh mục"))
            .style(Style::default().fg(Color::Magenta));
        frame.render_widget(cat, chunks[3]);

        let desc = Paragraph::new(format!("Mô tả: {}", product.description))
            .block(Block::default().borders(Borders::ALL).title("Mô tả"));
        frame.render_widget(desc, chunks[4]);
    }
}
