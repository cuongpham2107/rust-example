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
            Screen::ProductForm(FormMode::Add) => "Them san pham moi",
            Screen::ProductForm(FormMode::Edit(_)) => "Sua san pham",
            _ => "San pham",
        };

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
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
        let name = Paragraph::new(format!("Ten san pham: {}|", app.form.name))
            .block(Block::default().borders(Borders::ALL).title("Ten"))
            .style(name_style);
        frame.render_widget(name, chunks[0]);

        // Giá
        let price_style = if app.form.active_field == 1 {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default()
        };
        let price = Paragraph::new(format!("Gia: {}|", app.form.price))
            .block(Block::default().borders(Borders::ALL).title("Gia"))
            .style(price_style);
        frame.render_widget(price, chunks[1]);

        // Mô tả
        let desc_style = if app.form.active_field == 2 {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default()
        };
        let desc = Paragraph::new(format!("Mo ta: {}|", app.form.description))
            .block(Block::default().borders(Borders::ALL).title("Mo ta"))
            .style(desc_style);
        frame.render_widget(desc, chunks[2]);

        // Title
        let title_block = Paragraph::new(title).block(Block::default().borders(Borders::ALL).style(Style::default().fg(Color::Yellow)));
        frame.render_widget(title_block, Rect { y: area.y, height: 1, ..area });
    }
}
