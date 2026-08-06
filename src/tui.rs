use std::{io, panic};

use color_eyre::Result;
use ratatui::crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};

pub type CrosstermTerminal = ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::Stderr>>;

use crate::{app::App, event::EventHandler, ui};

/// Biểu diễn của một giao diện người dùng đầu cuối (TUI).
///
/// Chịu trách nhiệm thiết lập terminal,
/// khởi tạo giao diện và xử lý các sự kiện vẽ.
pub struct Tui {
    /// Giao diện tới Terminal.
    terminal: CrosstermTerminal,
    /// Trình xử lý sự kiện đầu cuối.
    pub events: EventHandler,
}

impl Tui {
    /// Tạo một thực thể mới của [`Tui`].
    pub fn new(terminal: CrosstermTerminal, events: EventHandler) -> Self {
        Self { terminal, events }
    }

    /// Khởi tạo giao diện terminal.
    ///
    /// Bật chế độ raw và thiết lập các thuộc tính của terminal.
    pub fn enter(&mut self) -> Result<()> {
        terminal::enable_raw_mode()?;
        execute!(io::stderr(), EnterAlternateScreen, EnableMouseCapture)?;

        // Định nghĩa một panic hook tùy chỉnh để khôi phục thuộc tính terminal.
        // Nhờ đó, terminal sẽ không bị rối nếu xảy ra lỗi không mong muốn.
        let panic_hook = panic::take_hook();
        panic::set_hook(Box::new(move |panic| {
            Self::reset().expect("không thể khôi phục terminal");
            panic_hook(panic);
        }));

        self.terminal.hide_cursor()?;
        self.terminal.clear()?;
        Ok(())
    }

    /// Vẽ giao diện terminal bằng cách [`kết xuất`] các widget.
    ///
    /// [`Draw`]: tui::Terminal::draw
    /// [`kết xuất`]: crate::ui:render
    pub fn draw(&mut self, app: &mut App) -> Result<()> {
        self.terminal.draw(|frame| ui::render(app, frame))?;
        Ok(())
    }

    /// Khôi phục giao diện terminal về trạng thái ban đầu.
    ///
    /// Hàm này cũng được dùng trong panic hook để hoàn nguyên
    /// các thuộc tính terminal nếu có lỗi không mong muốn xảy ra.
    fn reset() -> Result<()> {
        terminal::disable_raw_mode()?;
        execute!(io::stderr(), LeaveAlternateScreen, DisableMouseCapture)?;
        Ok(())
    }

    /// Thoát khỏi giao diện terminal.
    ///
    /// Tắt chế độ raw và hoàn nguyên các thuộc tính của terminal.
    pub fn exit(&mut self) -> Result<()> {
        Self::reset()?;
        self.terminal.show_cursor()?;
        Ok(())
    }
}
