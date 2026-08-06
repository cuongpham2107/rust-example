# TUI Quan Ly San Pham - Ung dung CRUD giao dien dong lenh bang Rust

Ung dung **quan ly san pham** chay tren terminal, xay dung voi [Ratatui](https://ratatui.rs/) va [Crossterm](https://github.com/crossterm-rs/crossterm).

## 🚀 Chay nhanh

```bash
cargo run
```

## 🎮 Dieu khien

| Man hinh | Phim | Hanh dong |
|----------|------|-----------|
| **Danh sach** | `j` / `↓` | Chon xuong |
| | `k` / `↑` | Chon len |
| | `a` | Them san pham moi |
| | `Enter` | Xem chi tiet |
| | `q` / `Esc` | Thoat |
| **Form nhap** | `Tab` / `Shift+Tab` | Chuyen o nhap (ten → gia → mo ta) |
| | Go text | Nhap du lieu |
| | `Backspace` | Xoa ky tu |
| | `Enter` | Luu san pham |
| | `Esc` | Huy, quay lai danh sach |
| **Chi tiet** | `e` | Sua san pham |
| | `d` | Xoa san pham |
| | `Esc` | Quay lai danh sach |
| **Xac nhan xoa** | `y` | Xac nhan xoa |
| | `n` | Huy, quay lai chi tiet |

## 🧱 Kien truc

```
main.rs              ← vong lap chinh, ket noi tat ca module
 ├── tui.rs          ← quan ly terminal (raw mode, alternate screen, panic hook)
 ├── event.rs        ← bat su kien (ban phim, chuot, resize, tick dinh ky)
 ├── app.rs          ← trang thai ung dung (screen, form, list_state)
 ├── ui.rs           ← router render → chon page theo current_screen
 ├── update.rs       ← router phim → xu ly theo tung man hinh
 │
 ├── models/
 │   └── product.rs  ← Product { id, name, price, description }
 │
 ├── store/
 │   └── product_store.rs  ← In-memory CRUD (Vec<Product>)
 │
 ├── pages/
 │   ├── product_list.rs   ← Bang danh sach san pham (Table + TableState)
 │   ├── product_form.rs   ← Form nhap lieu them/sua san pham
 │   ├── product_detail.rs ← Xem chi tiet san pham
 │   └── delete_confirm.rs ← Popup xac nhan xoa
 │
 └── widgets/
     ├── header.rs   ← Thanh tieu de "QUAN LY SAN PHAM"
     └── footer.rs   ← Hien thi key hints theo tung man hinh
```

### Luong du lieu

```
┌─────────┐    ve     ┌──────────┐    su kien    ┌───────────┐
│  ui.rs  │◄──────────│  main.rs │──────────────►│ event.rs  │
│ (router │           │ (vong    │               │ (mpsc     │
│  →pages)│           │  lap)    │               │  channel) │
└─────────┘           └────┬─────┘               └───────────┘
                           │
                           │ cap nhat
                           ▼
                      ┌─────────┐
                      │update.rs│──► app.rs (navigate/form/crud)
                      └─────────┘
```

1. **main.rs** khoi tao `App`, `Terminal`, `EventHandler`, `Tui`
2. **Tui.enter()** bat raw mode + alternate screen, dat panic hook
3. Vong lap chinh:
   - `tui.draw()` → `ui::render()` — route den page tuong ung voi `app.current_screen`
   - `events.next()` → chan doi su kien tiep theo tu luong nen
   - `update()` → route den handler tuong ung: `handle_product_list`, `handle_product_form`, ...
4. **Tui.exit()** khoi phuc terminal ve trang thai binh thuong

## 📦 Chi tiet tung module

### `src/app.rs` — Trang thai ung dung

```rust
pub enum Screen {
    ProductList,
    ProductForm(FormMode),    // Add | Edit(id)
    ProductDetail(usize),     // id san pham
    DeleteConfirm(usize),     // id san pham
    Exiting,
}

pub struct App {
    pub should_quit: bool,
    pub current_screen: Screen,   // man hinh hien tai → ui router
    pub form: FormState,          // du lieu form dang nhap
    pub store: ProductStore,      // kho du lieu in-memory
    pub list_state: TableState,   // trang thai chon dong trong bang
}
```

### `src/models/product.rs` — Model san pham

```rust
pub struct Product {
    pub id: usize,
    pub name: String,
    pub price: f64,
    pub description: String,
}
```

### `src/store/product_store.rs` — Kho du lieu

CRUD tren `Vec<Product>`:

- `list() → &[Product]` — lay toan bo danh sach
- `find_by_id(id) → Option<&Product>` — tim theo ID
- `add(name, price, desc) → &Product` — them san pham moi, tu sinh ID
- `update(id, name, price, desc) → bool` — cap nhat san pham
- `delete(id) → Option<Product>` — xoa san pham

### `src/ui.rs` — Router render

```rust
match app.current_screen {
    Screen::ProductList    → ProductList::render(frame, area, app)
    Screen::ProductForm(_) → ProductForm::render(frame, area, app)
    Screen::ProductDetail(_) → ProductDetail::render(frame, area, app)
    Screen::DeleteConfirm(_) → DeleteConfirm::render(frame, area, app)
    Screen::Exiting        → (khong ve gi)
}
```

Layout: `Header (3 dong) | Noi dung (Min) | Footer (3 dong)`

### `src/update.rs` — Router phim

```rust
match app.current_screen {
    Screen::ProductList    → handle_product_list(app, key)
    Screen::ProductForm(_) → handle_product_form(app, key)
    Screen::ProductDetail(_) → handle_product_detail(app, key)
    Screen::DeleteConfirm(_) → handle_delete_confirm(app, key)
    Screen::Exiting        → (bo qua)
}
```

### `src/pages/product_list.rs` — Bang san pham

Dung `Table` widget cua ratatui:
- `row_highlight_style` lam noi bat dong duoc chon
- `highlight_symbol ">> "` danh dau dong active
- `TableState` duoc luu trong `App` → khong bi reset khi render lai

### `src/pages/product_form.rs` — Form nhap lieu

3 o nhap (ten, gia, mo ta), active field duoc highlight mau cyan:
- `Tab` / `BackTab` chuyen giua cac o
- `Backspace` xoa ky tu
- `Char(c)` them ky tu vao field dang active
- `Enter` parse gia thanh `f64`, kiem tra ten khong rong → luu

### `src/pages/delete_confirm.rs` — Popup xac nhan

Popup centered voi nen mo (DarkGray) + `Clear` widget:
- Hien thi ten + ID + gia san pham
- `y` xoa, `n` quay lai detail

## 🔧 Tech Stack

| Thu vien | Phien ban | Vai tro |
|----------|-----------|---------|
| [ratatui](https://crates.io/crates/ratatui) | 0.30.2 | Render TUI widget |
| [crossterm](https://crates.io/crates/crossterm) | 0.29.0 | Doc su kien ban phim/chuot, quan ly terminal |
| [anyhow](https://crates.io/crates/anyhow) | 1.0.104 | Xu ly loi linh hoat |
| [color-eyre](https://crates.io/crates/color-eyre) | 0.6.5 | Bao cao loi co mau sac |

## 📐 Cac pattern Rust dang chu y

| Pattern | File | Mo ta |
|---------|------|-------|
| **MPSC Channel** | `event.rs` | Giao tiep giua luong su kien va luong chinh |
| **Panic Hook** | `tui.rs` | Dam bao terminal duoc khoi phuc khi panic |
| **Enum Router** | `ui.rs` + `update.rs` | Dung `match` enum `Screen` de route render + key handler |
| **Stateful Widget** | `product_list.rs` | `TableState` luu trong `App`, truyen `&mut` vao render |
| **Form State** | `app.rs` | 3 field dang String, `active_field` de highlight o dang nhap |
| **Popup Pattern** | `delete_confirm.rs` | `Clear` + `centered_rect` de ve popup giua man hinh |
| **In-memory Store** | `product_store.rs` | `Vec<Product>` + auto-increment `next_id` |
| **Match guard** | `update.rs` | `KeyCode::Char('c') if modifiers == CONTROL` |

## 🔌 Mo rong

Tu nen tang nay, co the mo rong thanh:
- **Luu file JSON**: serialize `Vec<Product>` voi `serde_json`, load/save khi start/exit
- **Tim kiem/sap xep**: them o search, filter bang live
- **Phan trang**: `Constraint::Percentage` + `TableState.offset` cho bang dai
- **Validation form**: kiem tra gia > 0, ten khong trung lap
- **Undo/Redo**: luu history thao tac vao `Vec<Action>`
