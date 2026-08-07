# TUI App — Boilerplate Template

Khung ứng dụng TUI (Terminal UI) tối giản với [Ratatui](https://ratatui.rs/) và [Crossterm](https://github.com/crossterm-rs/crossterm). Dùng làm điểm khởi đầu cho mọi ứng dụng terminal bằng Rust.

## 🚀 Chạy nhanh

```bash
cargo run
```

Nhấn `q` / `Esc` / `Ctrl-C` để thoát.

## 🧱 Kiến trúc

```
main.rs          ← vòng lặp chính, kết nối tất cả module
 ├── tui.rs      ← quản lý terminal (raw mode, alternate screen, panic hook)
 ├── event.rs    ← bắt sự kiện (bàn phím, chuột, resize, tick định kỳ)
 ├── app.rs      ← trạng thái ứng dụng
 ├── ui.rs       ← render giao diện (layout header/content/footer)
 ├── update.rs   ← xử lý phím → hành động
 └── widgets/
     ├── header.rs
     └── footer.rs
```

### Luồng dữ liệu

```
┌─────────┐    vẽ     ┌──────────┐    sự kiện    ┌───────────┐
│  ui.rs  │◄──────────│  main.rs │──────────────►│ event.rs  │
│ (ratatui│           │ (vòng    │               │ (mpsc     │
│  widget)│           │  lặp)    │               │  channel) │
└─────────┘           └────┬─────┘               └───────────┘
                           │
                           │ cập nhật
                           ▼
                      ┌─────────┐
                      │update.rs│──► app.rs
                      └─────────┘
```

1. **main.rs** khởi tạo `App`, `Terminal`, `EventHandler`, `Tui`
2. **Tui.enter()** bật raw mode + alternate screen, đặt panic hook
3. Vòng lặp chính:
   - `tui.draw()` → `ui::render()` vẽ header, nội dung, footer
   - `events.next()` → chặn đợi sự kiện tiếp theo từ luồng nền
   - `update()` → xử lý phím, cập nhật `App`
4. **Tui.exit()** khôi phục terminal

## 📦 Các file cần sửa khi bắt đầu dự án mới

| File | Mục đích |
|------|----------|
| `app.rs` | Thêm state cho ứng dụng (counter, todo list, form...) |
| `ui.rs` | Thêm layout/pages, render widget theo trạng thái |
| `update.rs` | Thêm handler cho các phím mới |
| `widgets/` | Tạo widget tái sử dụng (bảng, popup, form...) |
| `pages/` | Tạo thư mục pages cho từng màn hình |

## 🔧 Tech Stack

| Thư viện | Phiên bản | Vai trò |
|----------|-----------|---------|
| [ratatui](https://crates.io/crates/ratatui) | 0.30.2 | Render TUI widget |
| [crossterm](https://crates.io/crates/crossterm) | 0.29.0 | Đọc sự kiện bàn phím/chuột, quản lý terminal |
| [anyhow](https://crates.io/crates/anyhow) | 1.0.104 | Xử lý lỗi linh hoạt |
| [color-eyre](https://crates.io/crates/color-eyre) | 0.6.5 | Báo cáo lỗi có màu sắc |

## 📐 Các pattern Rust đáng chú ý

| Pattern | File | Mô tả |
|---------|------|-------|
| **MPSC Channel** | `event.rs` | Giao tiếp giữa luồng sự kiện và luồng chính |
| **Panic Hook** | `tui.rs` | Đảm bảo terminal được khôi phục khi panic |
| **Match guard** | `update.rs` | `KeyCode::Char('c') if modifiers == CONTROL` |

## 🔌 Từ đây có thể xây dựng

- **Todo list**: thêm model, store, pages với CRUD
- **Dashboard**: nhiều panel, real-time data qua `Event::Tick`
- **Form nhập liệu**: xử lý text input, nhiều field
- **Router nhiều màn hình**: enum `Screen` + match trong `ui.rs` và `update.rs`
- **Popup/Modal**: `Clear` widget + `centered_rect`
