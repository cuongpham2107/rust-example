## TUI Quản Lý Sản Phẩm - Ứng dụng CRUD giao diện dòng lệnh bằng Rust

Ứng dụng **quản lý sản phẩm** chạy trên terminal, xây dựng với [Ratatui](https://ratatui.rs/) và [Crossterm](https://github.com/crossterm-rs/crossterm).

### 🚀 Chạy nhanh

```bash
cargo run
```

### 🎮 Điều khiển

| Màn hình | Phím | Hành động |
|----------|------|-----------|
| **Danh sách** | `j` / `↓` | Chọn xuống |
| | `k` / `↑` | Chọn lên |
| | `a` | Thêm sản phẩm mới |
| | `Enter` | Xem chi tiết |
| | `q` / `Esc` | Thoát |
| **Form nhập** | `Tab` / `Shift+Tab` | Chuyển ô nhập (tên → giá → mô tả) |
| | Gõ text | Nhập dữ liệu |
| | `Backspace` | Xoá ký tự |
| | `Enter` | Lưu sản phẩm |
| | `Esc` | Huỷ, quay lại danh sách |
| **Chi tiết** | `e` | Sửa sản phẩm |
| | `d` | Xoá sản phẩm |
| | `Esc` | Quay lại danh sách |
| **Xác nhận xoá** | `y` | Xác nhận xoá |
| | `n` | Huỷ, quay lại chi tiết |

### 🧱 Kiến trúc

```
main.rs              ← vòng lặp chính, kết nối tất cả module
 ├── tui.rs          ← quản lý terminal (raw mode, alternate screen, panic hook)
 ├── event.rs        ← bắt sự kiện (bàn phím, chuột, resize, tick định kỳ)
 ├── app.rs          ← trạng thái ứng dụng (screen, form, list_state)
 ├── ui.rs           ← router render → chọn page theo current_screen
 ├── update.rs       ← router phím → xử lý theo từng màn hình
 │
 ├── models/
 │   └── product.rs  ← Product { id, name, price, description }
 │
 ├── store/
 │   └── product_store.rs  ← In-memory CRUD (Vec<Product>)
 │
 ├── pages/
 │   ├── product_list.rs   ← Bảng danh sách sản phẩm (Table + TableState)
 │   ├── product_form.rs   ← Form nhập liệu thêm/sửa sản phẩm
 │   ├── product_detail.rs ← Xem chi tiết sản phẩm
 │   └── delete_confirm.rs ← Popup xác nhận xoá
 │
 └── widgets/
     ├── header.rs   ← Thanh tiêu đề "QUẢN LÝ SẢN PHẨM"
     └── footer.rs   ← Hiển thị key hints theo từng màn hình
```

#### Luồng dữ liệu

```
┌─────────┐    vẽ     ┌──────────┐    sự kiện    ┌───────────┐
│  ui.rs  │◄──────────│  main.rs │──────────────►│ event.rs  │
│ (router │           │ (vòng    │               │ (mpsc     │
│  →pages)│           │  lặp)    │               │  channel) │
└─────────┘           └────┬─────┘               └───────────┘
                           │
                           │ cập nhật
                           ▼
                      ┌─────────┐
                      │update.rs│──► app.rs (navigate/form/crud)
                      └─────────┘
```

1. **main.rs** khởi tạo `App`, `Terminal`, `EventHandler`, `Tui`
2. **Tui.enter()** bật raw mode + alternate screen, đặt panic hook
3. Vòng lặp chính:
   - `tui.draw()` → `ui::render()` — route đến page tương ứng với `app.current_screen`
   - `events.next()` → chặn đợi sự kiện tiếp theo từ luồng nền
   - `update()` → route đến handler tương ứng: `handle_product_list`, `handle_product_form`, ...
4. **Tui.exit()** khôi phục terminal về trạng thái bình thường

### 📦 Chi tiết từng module

#### `src/app.rs` — Trạng thái ứng dụng

```rust
pub enum Screen {
    ProductList,
    ProductForm(FormMode),    // Add | Edit(id)
    ProductDetail(usize),     // id sản phẩm
    DeleteConfirm(usize),     // id sản phẩm
    Exiting,
}

pub struct App {
    pub should_quit: bool,
    pub current_screen: Screen,   // màn hình hiện tại → ui router
    pub form: FormState,          // dữ liệu form đang nhập
    pub store: ProductStore,      // kho dữ liệu in-memory
    pub list_state: TableState,   // trạng thái chọn dòng trong bảng
}
```

#### `src/models/product.rs` — Model sản phẩm

```rust
pub struct Product {
    pub id: usize,
    pub name: String,
    pub price: f64,
    pub description: String,
}
```

#### `src/store/product_store.rs` — Kho dữ liệu

CRUD trên `Vec<Product>`:

- `list() → &[Product]` — lấy toàn bộ danh sách
- `find_by_id(id) → Option<&Product>` — tìm theo ID
- `add(name, price, desc) → &Product` — thêm sản phẩm mới, tự sinh ID
- `update(id, name, price, desc) → bool` — cập nhật sản phẩm
- `delete(id) → Option<Product>` — xoá sản phẩm

#### `src/ui.rs` — Router render

```rust
match app.current_screen {
    Screen::ProductList    → ProductList::render(frame, area, app)
    Screen::ProductForm(_) → ProductForm::render(frame, area, app)
    Screen::ProductDetail(_) → ProductDetail::render(frame, area, app)
    Screen::DeleteConfirm(_) → DeleteConfirm::render(frame, area, app)
    Screen::Exiting        → (không vẽ gì)
}
```

Layout: `Header (3 dòng) | Nội dung (Min) | Footer (3 dòng)`

#### `src/update.rs` — Router phím

```rust
match app.current_screen {
    Screen::ProductList    → handle_product_list(app, key)
    Screen::ProductForm(_) → handle_product_form(app, key)
    Screen::ProductDetail(_) → handle_product_detail(app, key)
    Screen::DeleteConfirm(_) → handle_delete_confirm(app, key)
    Screen::Exiting        → (bỏ qua)
}
```

#### `src/pages/product_list.rs` — Bảng sản phẩm

Dùng `Table` widget của ratatui:
- `row_highlight_style` làm nổi bật dòng được chọn
- `highlight_symbol ">> "` đánh dấu dòng active
- `TableState` được lưu trong `App` → không bị reset khi render lại

#### `src/pages/product_form.rs` — Form nhập liệu

3 ô nhập (tên, giá, mô tả), active field được highlight màu cyan:
- `Tab` / `BackTab` chuyển giữa các ô
- `Backspace` xoá ký tự
- `Char(c)` thêm ký tự vào field đang active
- `Enter` parse giá thành `f64`, kiểm tra tên không rỗng → lưu

#### `src/pages/delete_confirm.rs` — Popup xác nhận

Popup centered với nền mờ (DarkGray) + `Clear` widget:
- Hiển thị tên + ID + giá sản phẩm
- `y` xoá, `n` quay lại detail

### 🔧 Tech Stack

| Thư viện | Phiên bản | Vai trò |
|----------|-----------|---------|
| [ratatui](https://crates.io/crates/ratatui) | 0.30.2 | Render TUI widget |
| [crossterm](https://crates.io/crates/crossterm) | 0.29.0 | Đọc sự kiện bàn phím/chuột, quản lý terminal |
| [anyhow](https://crates.io/crates/anyhow) | 1.0.104 | Xử lý lỗi linh hoạt |
| [color-eyre](https://crates.io/crates/color-eyre) | 0.6.5 | Báo cáo lỗi có màu sắc |

### 📐 Các pattern Rust đáng chú ý

| Pattern | File | Mô tả |
|---------|------|-------|
| **MPSC Channel** | `event.rs` | Giao tiếp giữa luồng sự kiện và luồng chính |
| **Panic Hook** | `tui.rs` | Đảm bảo terminal được khôi phục khi panic |
| **Enum Router** | `ui.rs` + `update.rs` | Dùng `match` enum `Screen` để route render + key handler |
| **Stateful Widget** | `product_list.rs` | `TableState` lưu trong `App`, truyền `&mut` vào render |
| **Form State** | `app.rs` | 3 field dạng String, `active_field` để highlight ô đang nhập |
| **Popup Pattern** | `delete_confirm.rs` | `Clear` + `centered_rect` để vẽ popup giữa màn hình |
| **In-memory Store** | `product_store.rs` | `Vec<Product>` + auto-increment `next_id` |
| **Match guard** | `update.rs` | `KeyCode::Char('c') if modifiers == CONTROL` |

### 🔌 Mở rộng

Từ nền tảng này, có thể mở rộng thành:
- **Lưu file JSON**: serialize `Vec<Product>` với `serde_json`, load/save khi start/exit
- **Tìm kiếm/sắp xếp**: thêm ô search, filter bảng live
- **Phân trang**: `Constraint::Percentage` + `TableState.offset` cho bảng dài
- **Validation form**: kiểm tra giá > 0, tên không trùng lặp
- **Undo/Redo**: lưu history thao tác vào `Vec<Action>`
