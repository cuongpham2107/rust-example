use ratatui::{
    layout::{Constraint, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Row, Table},
    Frame,
};

use crate::app::App;

pub struct CategoryList;

impl CategoryList {
    pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
        let categories = app.category_store.list();
        let header = Row::new(vec!["ID", "Tên danh mục"])
            .style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))
            .height(1);

        let rows: Vec<Row> = categories
            .iter()
            .map(|c| Row::new(vec![c.id.to_string(), c.name.clone()]))
            .collect();

        let widths = [Constraint::Length(5), Constraint::Min(20)];

        let table = Table::new(rows, widths)
            .header(header)
            .block(Block::default().title("Danh sách danh mục").borders(Borders::ALL))
            .row_highlight_style(Style::default().fg(Color::Black).bg(Color::Cyan))
            .highlight_symbol(">> ");

        frame.render_stateful_widget(table, area, &mut app.category_list_state);
    }
}
