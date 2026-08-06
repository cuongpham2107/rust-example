use std::{
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use color_eyre::Result;
use ratatui::crossterm::event::{self, Event as CrosstermEvent, KeyEvent, MouseEvent};

/// Các sự kiện đầu cuối (terminal).
#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// Nhịp định kỳ của terminal.
    Tick,
    /// Phím được nhấn.
    Key(KeyEvent),
    /// Chuột được nhấn/lăn.
    Mouse(MouseEvent),
    /// Terminal được thay đổi kích thước.
    Resize(u16, u16),
}

/// Trình xử lý sự kiện đầu cuối.
#[derive(Debug)]
pub struct EventHandler {
    /// Kênh gửi sự kiện.
    #[allow(dead_code)]
    sender: mpsc::Sender<Event>,
    /// Kênh nhận sự kiện.
    receiver: mpsc::Receiver<Event>,
    /// Luồng xử lý sự kiện (chạy nền).
    #[allow(dead_code)]
    handler: thread::JoinHandle<()>,
}

impl EventHandler {
    /// Tạo một thực thể mới của [`EventHandler`].
    pub fn new(tick_rate: u64) -> Self {
        let tick_rate = Duration::from_millis(tick_rate);
        let (sender, receiver) = mpsc::channel();
        let handler = {
            let sender = sender.clone();
            thread::spawn(move || {
                let mut last_tick = Instant::now();
                loop {
                    let timeout = tick_rate
                        .checked_sub(last_tick.elapsed())
                        .unwrap_or(tick_rate);

                    if event::poll(timeout).expect("không thể chờ sự kiện") {
                        match event::read().expect("không thể đọc sự kiện") {
                            CrosstermEvent::Key(e) => {
                                if e.kind == event::KeyEventKind::Press {
                                    sender.send(Event::Key(e))
                                } else {
                                    Ok(()) // bỏ qua KeyEventKind::Release trên Windows
                                }
                            }
                            CrosstermEvent::Mouse(e) => sender.send(Event::Mouse(e)),
                            CrosstermEvent::Resize(w, h) => sender.send(Event::Resize(w, h)),
                            _ => unimplemented!(),
                        }
                        .expect("không thể gửi sự kiện terminal")
                    }

                    if last_tick.elapsed() >= tick_rate {
                        sender.send(Event::Tick).expect("không thể gửi sự kiện tick");
                        last_tick = Instant::now();
                    }
                }
            })
        };
        Self {
            sender,
            receiver,
            handler,
        }
    }

    /// Nhận sự kiện tiếp theo từ luồng xử lý.
    ///
    /// Hàm này sẽ luôn chặn luồng hiện tại nếu
    /// không có dữ liệu khả dụng và vẫn có thể có thêm dữ liệu được gửi đến.
    pub fn next(&self) -> Result<Event> {
        Ok(self.receiver.recv()?)
    }
}
