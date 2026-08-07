use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Clear, Row, Table},
    Frame,
};

use crate::app::App;

pub struct CategorySelect;

impl CategorySelect {
    pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
        // Làm mờ nền
        let overlay = ratatui::widgets::Paragraph::new("")
            .block(Block::default().style(Style::default().bg(Color::DarkGray)));
        frame.render_widget(overlay, area);

        let popup_area = centered_rect(60, 60, area);
        frame.render_widget(Clear, popup_area);

        let categories = app.category_store.list();
        let header = Row::new(vec!["ID", "Tên danh mục"])
            .style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))
            .height(1);

        let rows: Vec<Row> = categories
            .iter()
            .map(|c| Row::new(vec![c.id.to_string(), c.name.clone()]))
            .collect();

        let widths = [Constraint::Length(5), Constraint::Min(15)];

        let table = Table::new(rows, widths)
            .header(header)
            .block(Block::default().title("Chọn danh mục (Enter)").borders(Borders::ALL))
            .row_highlight_style(Style::default().fg(Color::Black).bg(Color::Cyan))
            .highlight_symbol(">> ");

        frame.render_stateful_widget(table, popup_area, &mut app.category_list_state);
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
