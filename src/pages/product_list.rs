use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, Row, Table},
};

use crate::app::App;

pub struct ProductList;

impl ProductList {
    pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
        let products = app.store.list();
        let header = Row::new(vec!["ID", "Ten", "Gia", "Mo ta"])
            .style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )
            .height(1);

        let rows: Vec<Row> = products
            .iter()
            .map(|p| {
                Row::new(vec![
                    p.id.to_string(),
                    p.name.clone(),
                    format!("${:.2}", p.price),
                    p.description.clone(),
                ])
            })
            .collect();

        let widths = [
            Constraint::Length(5),
            Constraint::Length(20),
            Constraint::Length(12),
            Constraint::Min(10),
        ];

        let table = Table::new(rows, widths)
            .header(header)
            .block(
                Block::default()
                    .title("Danh sach san pham")
                    .borders(Borders::ALL),
            )
            .row_highlight_style(Style::default().fg(Color::Black).bg(Color::Cyan))
            .highlight_symbol(">> ");

        frame.render_stateful_widget(table, area, &mut app.list_state);

        if products.is_empty() {
            let msg = Line::from("Chua co san pham nao. Nhan (a) de them.");
            frame.render_widget(msg, area);
        } else {
            let count = format!(
                "{}/{} san pham",
                app.list_state.selected().map_or(0, |i| i + 1),
                products.len()
            );
            let hint_area = Rect {
                y: area.y + area.height.saturating_sub(1),
                height: 1,
                ..area
            };
            frame.render_widget(count, hint_area);
        }
    }
}
