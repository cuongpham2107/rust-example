# Tổng hợp kiến thức Rust Quan Trọng

> Sau khi hoàn thành Rustlings — những thứ cần nhớ khi làm việc với Rust.

---

## 1. Ownership & Borrowing (CỐT LÕI)

```
Quy tắc Ownership:
  - Mỗi giá trị có ĐÚNG 1 owner tại 1 thời điểm
  - Khi owner ra khỏi scope → giá trị bị drop (giải phóng bộ nhớ)
  - Move = chuyển ownership, Clone = copy sâu dữ liệu

Quy tắc Borrowing:
  - Có THỂ có nhiều &T (immutable reference) cùng lúc
  - Chỉ có ĐÚNG 1 &mut T (mutable reference) tại 1 thời điểm
  - KHÔNG thể vừa có &T vừa có &mut T cùng lúc
```

```rust
// ❌ Sai: vừa mượn immutable vừa mutable
let mut v = vec![1, 2, 3];
let r1 = &v;        // immutable borrow
let r2 = &mut v;    // compile error!

// ✅ Đúng: immutable borrow kết thúc trước khi mutable borrow
let r1 = &v;
println!("{}", r1.len());  // r1 dùng xong
let r2 = &mut v;           // giờ mới mượn mutable
```

> **Chú ý:** Đây là khái niệm KHÓ NHẤT với người mới. Dành thời gian làm quen — lỗi borrow checker là bạn của bạn, không phải kẻ thù.

---

## 2. Lifetimes

```rust
// Lifetime annotation bắt buộc khi:
// - Hàm trả về reference
// - Có nhiều tham số reference
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
// 'a = intersection (thời gian sống NGẮN NHẤT của x và y)
```

> **Mẹo:** Production code dùng `String` (owned) thay vì `&str` cho struct/DTO. Chỉ dùng lifetime khi cần tối ưu zero-copy.

---

## 3. Smart Pointers (Chọn đúng công cụ)

```
Cần share giữa nhiều thread?
  ├── YES → Arc<T>  (muốn ghi? Arc<Mutex<T>>)
  └── NO  → Cần share giữa nhiều owner trong 1 thread?
             ├── YES → Rc<T>  (muốn ghi? Rc<RefCell<T>>)
             └── NO  → Đệ quy hoặc dữ liệu lớn?
                        ├── YES → Box<T>
                        └── NO  → Đôi khi clone, đôi khi mượn?
                                   ├── YES → Cow<T>
                                   └── NO  → stack là đủ

|   | Box<T> | Rc<T> | Arc<T> | Cow<T> |
|---|---|---|---|---|
| Owner | 1 | Nhiều | Nhiều | 1 |
| Thread | ✅ | ❌ | ✅ | ✅ |
| Clone cost | Không clone được | Tăng counter | Atomic counter | Chỉ khi ghi |
| Điển hình | Tree, trait obj | Graph 1 thread | Share thread | String xử lý lười |
```

> **Quan trọng:** `Arc<Mutex<T>>` là pattern cơ bản nhất cho shared mutable state giữa nhiều thread.

---

## 4. Error Handling

```rust
// Option<T>: có hoặc không có giá trị
// Result<T, E>: thành công hoặc thất bại
// Toán tử ?: nếu Err thì return sớm, nếu Ok thì unwrap

fn do_stuff() -> Result<i32, MyError> {
    let x = fallible_op()?;   // ? truyền lỗi lên trên
    Ok(x * 2)
}

// Pattern matching
match result {
    Ok(val) => { /* dùng val */ }
    Err(e) => { /* xử lý lỗi */ }
}

// if let: khi chỉ quan tâm 1 trường hợp
if let Some(val) = maybe_val {
    println!("Got: {val}");
}
```

>  **Quy tắc vàng:**
>  - Dùng `Result` cho lỗi có thể phục hồi (file not found, network error)
>  - Dùng `panic!` cho lỗi không thể phục hồi (bug lập trình, invariant bị phá vỡ)
>  - KHÔNG dùng `.unwrap()` trong production code — dùng `?` hoặc pattern matching
>  - Trong test và example code, `.unwrap()` là bình thường

---

## 5. Traits & Generics

```rust
// Generic: viết code 1 lần, dùng cho nhiều kiểu
fn largest<T: PartialOrd>(list: &[T]) -> &T { ... }

// Trait: định nghĩa hành vi chung
trait Summary {
    fn summarize(&self) -> String;
}

// impl Trait trong tham số (cú pháp gọn)
fn notify(item: impl Summary) { ... }

// Trait bound với + (AND)
fn process(item: impl Read + Write) { ... }

// Trait object (dynamic dispatch) — khi cần collection đa kiểu
let shapes: Vec<Box<dyn Shape>> = vec![
    Box::new(Circle { r: 5.0 }),
    Box::new(Rectangle { w: 2.0, h: 3.0 }),
];
```

>  **Khi nào dùng gì?**
>  - Generic `<T: Trait>`: compile-time, hiệu suất cao, mỗi kiểu sinh 1 bản code riêng (monomorphization)
>  - Trait object `&dyn Trait` / `Box<dyn Trait>`: runtime, linh hoạt hơn, có 1 chút overhead

---

## 6. Iterators (Dùng thay for loop)

```rust
// Thay vì:
let mut result = Vec::new();
for x in data {
    result.push(x * 2);
}

// Dùng iterator:
let result: Vec<_> = data.iter().map(|x| x * 2).collect();
```

>  **Các method quan trọng:**
>  - `.iter()` — mượn tham chiếu &T
>  - `.into_iter()` — lấy ownership
>  - `.map()` — biến đổi từng phần tử
>  - `.filter()` — lọc
>  - `.collect()` — thu thập thành collection
>  - `.flat_map()` — làm phẳng nested iterator
>  - `.fold()` / `.reduce()` — tích lũy
>  - `.any()` / `.all()` — kiểm tra điều kiện

> **Lưu ý:** `.collect()` có thể tạo ra nhiều kiểu khác nhau (Vec, String, Result, HashMap...) tùy vào type annotation.

---

## 7. Concurrency

```rust
// Thread: chạy code song song
let handle = thread::spawn(|| { ... });
handle.join().unwrap();  // đợi thread kết thúc

// Channel (mpsc): giao tiếp giữa thread
let (tx, rx) = mpsc::channel();
thread::spawn(move || { tx.send(data).unwrap(); });
let received = rx.recv().unwrap();

// Mutex: bảo vệ dữ liệu shared
let counter = Arc::new(Mutex::new(0));
let c = Arc::clone(&counter);
thread::spawn(move || {
    let mut num = c.lock().unwrap();
    *num += 1;
});
// MutexGuard tự unlock khi drop
```

>  **Nguyên tắc:**
>  - Ưu tiên message passing (channel) hơn shared memory
>  - Khi bắt buộc shared memory → `Arc<Mutex<T>>`
>  - `lock()` block thread hiện tại → chỉ giữ lock trong thời gian ngắn nhất có thể

---

## 8. Pattern Matching & Enums

```rust
enum Message { Quit, Move { x: i32, y: i32 }, Write(String) }

match msg {
    Message::Quit => { /* thoát */ }
    Message::Move { x, y } => { /* di chuyển đến (x, y) */ }
    Message::Write(text) => { /* ghi text */ }
}

// Match PHẢI bao phủ tất cả trường hợp (exhaustive)
// Dùng _ => {} cho các case còn lại nếu cần
```

---

## 9. Conversions (From/Into, TryFrom/TryInto)

```rust
// From<T>: chuyển đổi KHÔNG thể thất bại
impl From<i32> for MyType { fn from(val: i32) -> Self { ... } }
let x: MyType = 42.into();  // Into tự động có nếu có From

// TryFrom<T>: chuyển đổi CÓ THỂ thất bại
impl TryFrom<&str> for MyType {
    type Error = String;
    fn try_from(s: &str) -> Result<Self, Self::Error> { ... }
}

// AsRef<T> / AsMut<T>: chuyển tham chiếu rẻ
fn process(s: impl AsRef<str>) { let s: &str = s.as_ref(); }
// Nhận cả &str và String mà không cần clone
```

---

## 10. Testing & Tooling

```rust
#[test]
fn test_something() { assert_eq!(2 + 2, 4); }

#[test]
#[should_panic]           // test này ĐÚNG nếu nó panic
fn test_panic() { panic!("expected"); }

// Chạy: cargo test
// Clippy: cargo clippy   (lint, code quality)
// Format: cargo fmt       (định dạng code)
```

---

## 11. Clippy — Người Review Code Tự Động

```
Clippy phát hiện:
  - Code xấu, không idiomatic (style)
  - Lỗi logic nghi ngờ (correctness)
  - Code thừa (complexity, perf)

Chạy thường xuyên: cargo clippy
Trong CI: cargo clippy -- -D warnings   (chặn merge nếu có warning)
```

---

## 12. Những Lỗi Phổ Biến Người Mới Mắc

| Lỗi | Nguyên nhân | Cách sửa |
|-----|------------|----------|
| `use of moved value` | Dùng biến sau khi move | Clone hoặc mượn tham chiếu |
| `cannot borrow as mutable` | Đã có immutable borrow | Sắp xếp lại scope |
| `does not live long enough` | Reference sống ngắn hơn owner | Chuyển ownership, không trả ref |
| `the trait bound is not satisfied` | Thiếu trait bound | Thêm `T: Trait` |
| `mismatched types: expected String, found &str` | Nhầm String vs &str | `.to_string()` hoặc `.as_str()` |
| `.unwrap()` panic | Lạm dụng unwrap | Dùng `?` hoặc pattern matching |

---

## 13. Tư Duy "Pro Rust"

1. **Compiler là bạn.** Khi compiler báo lỗi, nó đang cứu bạn khỏi bug runtime. Đọc kỹ error message — Rust compiler có message tốt nhất trong các ngôn ngữ.

2. **Code đơn giản trước, tối ưu sau.** Dùng `String` thay `&str`, `clone()` khi cần. Chỉ chuyển sang lifetime/reference khi profiler bảo cần.

3. **Iterator > for loop.** Code ngắn hơn, rõ ý định hơn, compiler tối ưu tốt hơn.

4. **`Result<T, E>` thay vì exception.** Lỗi là giá trị, không phải side effect. Dùng `?` cho code sạch.

5. **Học cách đọc Rustdoc.** Mọi thứ đều có trong docs: `std::vec::Vec`, `std::option::Option`...

6. **Clippy là mentor.** Chạy thường xuyên, đọc gợi ý, học từ nó.

7. **Test-Driven Development.** Viết test TRƯỚC khi code — Rust làm điều này cực kỳ tự nhiên với `#[test]` và module test.

8. **Đừng chiến đấu với borrow checker.** Nếu phải dùng quá nhiều lifetime/`Rc<RefCell>`, có thể thiết kế đang sai. Xem xét lại ownership model.

9. **Pattern matching > if/else lồng.** `match`, `if let`, `while let` — code rõ ràng, compiler kiểm tra exhaustive.

10. **Theo dõi Rust Release.** Rust ra bản mới mỗi 6 tuần. Đọc blog Rust để cập nhật tính năng mới.

---

## Tài nguyên tiếp theo

- **Rust Book**: https://doc.rust-lang.org/book/ (đọc Chương 10-20)
- **Rust by Example**: https://doc.rust-lang.org/rust-by-example/
- **Rustlings**: https://github.com/rust-lang/rustlings (làm lại sau 1 tháng!)
- **Bài tập nâng cao**: https://github.com/rust-lang/rust-by-example
- **Async Rust**: https://rust-lang.github.io/async-book/
- **This Week in Rust**: https://this-week-in-rust.org/ (tin tức hàng tuần)
