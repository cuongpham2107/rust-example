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
                    Paragraph::new("San pham khong ton tai")
                        .block(Block::default().borders(Borders::ALL)),
                    area,
                );
                return;
            }
        };

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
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

        let name = Paragraph::new(format!("Ten: {}", product.name))
            .block(Block::default().borders(Borders::ALL).title("Ten"))
            .style(Style::default().fg(Color::Green));
        frame.render_widget(name, chunks[1]);

        let price = Paragraph::new(format!("Gia: ${:.2}", product.price))
            .block(Block::default().borders(Borders::ALL).title("Gia"))
            .style(Style::default().fg(Color::Cyan));
        frame.render_widget(price, chunks[2]);

        let desc = Paragraph::new(format!("Mo ta: {}", product.description))
            .block(Block::default().borders(Borders::ALL).title("Mo ta"));
        frame.render_widget(desc, chunks[3]);
    }
}
