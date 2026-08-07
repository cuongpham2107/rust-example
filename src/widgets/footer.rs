use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::{App, Screen};

pub struct Footer;

impl Footer {
    pub fn new() -> Self {
        Self
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, app: &App) {
        let hints = match app.current_screen {
            Screen::ProductList => vec![
                Span::styled("(a) Thêm", Style::default().fg(Color::Green)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(Enter) Xem chi tiết", Style::default().fg(Color::Cyan)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(c) Danh mục", Style::default().fg(Color::Magenta)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(j/k) Di chuyển", Style::default().fg(Color::Yellow)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(q) Thoát", Style::default().fg(Color::Red)),
            ],
            Screen::ProductForm(_) => vec![
                Span::styled("(Tab) Chuyển ô", Style::default().fg(Color::Green)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(c) Chọn danh mục", Style::default().fg(Color::Magenta)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(Enter) Lưu", Style::default().fg(Color::Cyan)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(Esc) Huỷ", Style::default().fg(Color::Red)),
            ],
            Screen::ProductDetail(_) => vec![
                Span::styled("(e) Sửa", Style::default().fg(Color::Green)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(d) Xoá", Style::default().fg(Color::Red)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(Esc) Quay lại", Style::default().fg(Color::Yellow)),
            ],
            Screen::DeleteConfirm(_) => vec![
                Span::styled("(y) Xác nhận xoá", Style::default().fg(Color::Red)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(n) Huỷ", Style::default().fg(Color::Green)),
            ],
            Screen::CategoryList => vec![
                Span::styled("(a) Thêm danh mục", Style::default().fg(Color::Green)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(Enter) Sửa", Style::default().fg(Color::Cyan)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(d) Xoá", Style::default().fg(Color::Red)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(j/k) Di chuyển", Style::default().fg(Color::Yellow)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(Esc) Quay lại", Style::default().fg(Color::Yellow)),
            ],
            Screen::CategoryForm(_) => vec![
                Span::styled("(Enter) Lưu", Style::default().fg(Color::Cyan)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(Esc) Huỷ", Style::default().fg(Color::Red)),
            ],
            Screen::CategoryDeleteConfirm(_) => vec![
                Span::styled("(y) Xác nhận xoá", Style::default().fg(Color::Red)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(n) Huỷ", Style::default().fg(Color::Green)),
            ],
            Screen::CategorySelect => vec![
                Span::styled("(j/k) Di chuyển", Style::default().fg(Color::Yellow)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(Enter) Chọn", Style::default().fg(Color::Cyan)),
                Span::styled(" | ", Style::default().fg(Color::White)),
                Span::styled("(Esc) Huỷ", Style::default().fg(Color::Red)),
            ],
            Screen::Exiting => vec![Span::styled(
                "Đang thoát...",
                Style::default().fg(Color::DarkGray),
            )],
        };

        let footer = Paragraph::new(Line::from(hints)).block(Block::default().borders(Borders::ALL));

        frame.render_widget(footer, area);
    }
}
