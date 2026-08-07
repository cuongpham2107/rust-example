use ratatui::{
    layout::{Constraint, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, Row, Table},
    Frame,
};

use crate::app::App;

pub struct ProductList;

impl ProductList {
    pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
        let products = app.store.list();
        let header = Row::new(vec!["ID", "Tên", "Giá", "Danh mục", "Mô tả"])
            .style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))
            .height(1);

        let rows: Vec<Row> = products
            .iter()
            .map(|p| {
                let cat_name = p
                    .category_id
                    .and_then(|cid| app.category_store.find_by_id(cid))
                    .map(|c| c.name.as_str())
                    .unwrap_or("—");
                Row::new(vec![
                    p.id.to_string(),
                    p.name.clone(),
                    format!("${:.2}", p.price),
                    cat_name.to_string(),
                    p.description.clone(),
                ])
            })
            .collect();

        let widths = [
            Constraint::Length(5),
            Constraint::Length(18),
            Constraint::Length(12),
            Constraint::Length(14),
            Constraint::Min(10),
        ];

        let table = Table::new(rows, widths)
            .header(header)
            .block(Block::default().title("Danh sách sản phẩm").borders(Borders::ALL))
            .row_highlight_style(Style::default().fg(Color::Black).bg(Color::Cyan))
            .highlight_symbol(">> ");

        frame.render_stateful_widget(table, area, &mut app.list_state);

        if products.is_empty() {
            let msg = Line::from("Chưa có sản phẩm nào. Nhấn (a) để thêm.");
            frame.render_widget(msg, area);
        } else {
            let count = format!(
                "{}/{} sản phẩm",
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
