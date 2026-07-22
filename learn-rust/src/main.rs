// ============================================================================
// LEARN RUST — BÀI TẬP CODING TIẾNG VIỆT
// Đối tượng: người biết C# / TypeScript / Go
// Chạy từng section trong main() để xem output
// ============================================================================

// ---------------------------------------------------------------------------
// SECTION 1: OWNERSHIP & MOVE SEMANTICS
// Từ C# / TS / Go bạn quenGC tự dọn bộ nhớ.
// Rust theo dõi ownership lúc compile — KHÔNG CÓ GC lúc runtime.
// ---------------------------------------------------------------------------

fn section1_ownership() {
    println!("──── Section 1: Ownership ────");

    // ── Kiểu Copy (chỉ nằm trên stack, clone rẻ) ──────────────────────
    // Các kiểu này implement trait Copy:
    //   integers (i32, i64, u32, ...), floats (f32, f64), bool, char,
    //   tuples gồm các kiểu Copy, function pointers.

    let x: i32 = 42;
    let y = x; // COPY — cả x và y đều dùng được (không phải move)
    println!("Copy: x={x}, y={y}");

    let flag = true;
    let flag2 = flag;
    println!("Copy bool: flag={flag}, flag2={flag2}");

    // ── Move semantics (có heap allocation, chỉ 1 owner) ──────────────────
    // Kiểu String, Vec<T>, Box<T> cấp phát trên heap.
    // Khi gán biến, ownership được chuyển — biến nguồn bị INVALID.

    let s1 = String::from("hello");
    // let s2 = s1;           // ❌ s1 bị MOVE vào s2 — s1 không dùng được nữa
    // println!("{s1}");     // ❌ borrow of moved value

    let s2 = s1.clone(); // ✅ clone thủ công → tạo bản sao trên heap
    println!("Move→Clone: s1={s1}, s2={s2}");

    // Tương đương C#/TS: cả 2 biến trỏ cùng 1 object, GC đếm references.
    // Go: cả 2 biến trỏ cùng 1 string header.
    //
    // Rust khác ở chỗ:
    //   • Stack: pointer, length, capacity (3 words = 24 bytes)
    //   • Heap: characters
    //   • Move = shallow copy stack descriptor,
    //            nhưng Rust INVALIDATE biến nguồn để tránh double-free.

    // ── Truyền ownership vào hàm ─────────────────────────────────
    let message = String::from("take me");
    let returned = take_and_return(message);
    println!("Returned: {returned}");

    // ── Ownership trong collection ───────────────────────────────────────
    let mut names = vec![
        String::from("Alice"),
        String::from("Bob"),
        String::from("Carol"),
    ];

    // vec.push lấy ownership của tham số
    names.push(String::from("Dave"));
    println!("Names: {names:?}");

    // Lấy ra khỏi Vec — lôi 1 phần tử ra
    let taken = names.pop();
    println!("Popped: {:?}", taken); // Option<String>
}

// Hàm này nhận ownership và TRẢ LẠI ownership
fn take_and_return(s: String) -> String {
    println!("  Inside fn: {s}");
    s // ownership trả về cho caller
}

// ──────────────────────────────────────────────────────────────────────────
// TODO #1: Hoán đổi 2 String bằng mutable references.
// Gợi ý: cần &mut String. Không dùng std::mem::swap.
// ──────────────────────────────────────────────────────────────────────────
fn todo1_swap(a: &mut String, b: &mut String) {
    let temp = std::mem::replace(a, String::new());
    std::mem::replace(b, temp);
    // Đơn giản hơn: std::mem::swap(a, b) — nhưng thử tự implement
}

// ---------------------------------------------------------------------------
// SECTION 2: BORROWING — REFERENCES (MƯỢN)
// ---------------------------------------------------------------------------
// Rule 1: CHO PHÉP vô số immutable borrows (&T) cùng lúc.
// Rule 2: CHỈ ĐƯỢC 1 mutable borrow (&mut T) tại 1 thời điểm.
// Rule 3: Không thể vừa có immutable borrow và mutable borrow cùng lúc.

fn section2_borrowing() {
    println!("\n──── Section 2: Borrowing ────");

    // ── Immutable borrow — chỉ đọc ─────────────────────────────
    let greeting = String::from("Hello, Rust!");

    let len = calculate_length(&greeting); // mượn với &
    println!("Length of '{greeting}': {len}");
    println!("greeting still usable: {greeting}");

    // Tương đương C#: truyền reference ngầm định (mọi class đều là reference).
    // Go: tương tự — strings được reference ngầm định.

    // ── Mutable borrow — đọc/ghi ──────────────────────────────
    let mut text = String::from("hello");

    // Signature nói: nhận &mut String — caller phải truyền mutable reference
    append_world(&mut text);

    println!("After mutate: {text}");
}

fn calculate_length(s: &String) -> usize {
    s.len()
    // s bị drop ở đây (borrow kết thúc, không có gì để free)
}

fn append_world(s: &mut String) {
    s.push_str(", world!");
    // Biến của caller bị thay đổi ngay tại chỗ.
}

// ──────────────────────────────────────────────────────────────────────────
// TODO #2: Trích xuất từ đầu tiên — trả về slice của input string.
// Signature: first_word(s: &str) -> &str
// Gợi ý: dùng .split_whitespace().next()
// ──────────────────────────────────────────────────────────────────────────
fn todo2_first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

// ──────────────────────────────────────────────────────────────────────────
// TODO #3: Tại sao code này KHÔNG compile?
//
//     fn broken() -> &String {
//         let s = String::from("dangling");
//         &s
//     }
//
// Giải thích: s là local, nó bị drop khi hàm kết thúc.
// Reference sẽ trỏ vào vùng nhớ đã bị giải phóng.
// ──────────────────────────────────────────────────────────────────────────

// ---------------------------------------------------------------------------
// SECTION 3: LIFETIMES — BẢO VỆ CỦA BORROW CHECKER
// ---------------------------------------------------------------------------
// Hầu hết lifetime annotations được compiler TỰ SUY LUẬN.
// Bạn chỉ cần viết khi trả về reference phụ thuộc vào NHIỀU input.

fn section3_lifetimes() {
    println!("\n──── Section 3: Lifetimes ────");

    // ── Case đơn giản — compiler tự suy lifetime ────────────────────────
    let text = String::from("hello rust");
    let word = first_word_inferred(&text);
    println!("First word (inferred): '{word}'");
    println!("text still alive: {text}");

    // ── Nhiều inputs — compiler cần bạn giúp ─────────────────────
    let short = "Hi";
    let long = "Hello, Rustaceans!";

    let longest = longest_str(short, long);
    println!("Longest string: '{longest}'");

    // ── Struct chứa references ───────────────────────────────────
    let full_name = String::from("Nguyen Van A");
    let user = UserProfile::new("alice123", &full_name);

    println!("User: {} ({})", user.username, user.display_name);

    // ── Ví dụ lifetime mismatch ──────────────────────────────────────
    // Code này compile được vì user bị drop TRƯỚC khi full_name ra khỏi scope.
    // Nếu bạn cố dùng user.display_name SAU KHI full_name bị drop,
    // borrow checker sẽ từ chối.
}

// Hai định nghĩa dưới đây là HOÀN TOÀN GIỐNG NHAU — lifetime elision
// nghĩa là bạn có thể bỏ qua 'a khi compiler có thể tự suy được.
fn first_word_inferred(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

// Lifetime rõ ràng: reference trả về sống lâu nhất bằng
// cái input nào CHẾT SỚM HƠN trong 2 inputs.
fn longest_str<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

// ──────────────────────────────────────────────────────────────────────────
// TODO #4: Viết hàm chọn string dài hơn trong 2 &str.
// Thử gọi nó với 2 local strings có lifetime khác nhau.
// Sửa case có thể sửa được.
// ──────────────────────────────────────────────────────────────────────────

// Struct mượn data từ bên ngoài
struct UserProfile<'a> {
    username: &'a str,
    display_name: &'a str, // mượn từ owner
}

impl<'a> UserProfile<'a> {
    fn new(username: &'a str, display_name: &'a str) -> Self {
        Self { username, display_name }
    }
}

// ──────────────────────────────────────────────────────────────────────────
// TODO #5: Tại sao không thể viết như sau?
//
//     struct SelfRef {
//         data: String,
//         slice: &str,
//     }
//
// Vì &str borrow từ nơi nào đó *bên ngoài* struct.
// Nếu SelfRef own `data`, nó không thể own slice cùng lúc —
// lifetimes cần SelfRef<'a> với 'a là lifetime của chính SelfRef,
// mà Rust không thể biểu diễn điều này nếu không dùng unsafe.
// Giải pháp: dùng String owned cho cả 2 field khi data bắt đầu từ bên trong.
// ──────────────────────────────────────────────────────────────────────────

// ---------------------------------------------------------------------------
// SECTION 4: SMART POINTERS — Box, Rc, Arc, Cell, RefCell
// ---------------------------------------------------------------------------

fn section4_smart_pointers() {
    println!("\n──── Section 4: Smart Pointers ────");

    // ── Box<T> — cấp phát heap, single ownership ─────────────────────
    box_example();

    // ── Rc<T> — reference counting, single-thread shared read ──
    rc_example();

    // ── Arc<T> — atomic reference counting, multi-thread shared ──
    arc_example();

    // ── Cell<T> — interior mutability cho Copy types ───────────────────
    cell_example();

    // ── RefCell<T> — interior mutability với runtime borrow check ─────
    refcell_example();
}

fn box_example() {
    // Box đưa data lên heap (single owner).
    // Dùng khi:
    //   • recursive types
    //   • trait objects: Box<dyn Trait>
    //   • data lớn muốn move mà không copy

    let b = Box::new(42); // Box<i32> — integer cấp phát heap
    println!("Box<i32>: {b}");

    // Ví dụ recursive type
    let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
    println!("List: {:?}", list);

    // Box<T> auto-derefs — thường có thể dùng *b để truy cập inner value.
}

#[derive(Debug)]
enum List<T> {
    Cons(T, Box<List<T>>),
    Nil,
}

fn rc_example() {
    use std::rc::Rc;

    // Rc<T>: shared, immutable ownership.
    // Dùng khi nhiều phần code cần đọc chung data.
    // KHÔNG thread-safe — dùng Arc<T> cho threads.

    let data = Rc::new(vec![1, 2, 3]);
    println!("Rc strong count: {}", Rc::strong_count(&data));

    let _a = Rc::clone(&data); // rẻ: chỉ tăng refcount
    let _b = Rc::clone(&data);

    println!("After 2 clones, count: {}", Rc::strong_count(&data));
    // data, a, b đều trỏ CÙNG 1 vec — chỉ 1 allocation
}

fn arc_example() {
    use std::sync::{Arc, Mutex};
    use std::thread;

    // Arc<T>: giống Rc nhưng thread-safe (atomic operations).
    // Kết hợp với Mutex để shared mutable state xuyên threads.
    // Tương đương: C# lock / Go sync.Mutex

    let counter = Arc::new(Mutex::new(0u64));
    let mut handles = vec![];

    for _ in 0..5 {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut num = c.lock().expect("mutex poisoned");
            *num += 1;
        }));
    }

    for h in handles {
        h.join().expect("thread panicked");
    }

    println!("Arc<Mutex<u64>> final count: {}", *counter.lock().unwrap());
}

fn cell_example() {
    use std::cell::Cell;

    // Cell<T>: interior mutability cho Copy types only.
    // Safe lúc compile, zero-cost.
    // Method &self mutate giá trị bên trong qua Cell.

    struct Counter {
        count: Cell<u32>, // Cell wrap Copy type
    }

    impl Counter {
        fn new() -> Self {
            Counter { count: Cell::new(0) }
        }

        fn increment(&self) {
            self.count.set(self.count.get() + 1);
        }

        fn get(&self) -> u32 {
            self.count.get()
        }
    }

    let c = Counter::new();
    c.increment();
    c.increment();
    println!("Cell counter: {}", c.get());
    // Lưu ý: c là immutable (let c = Counter::new() — không có mut),
    // nhưng ta vẫn mutate state qua Cell interior.
}

fn refcell_example() {
    use std::cell::RefCell;

    // RefCell<T>: interior mutability cho NON-Copy types.
    // Runtime borrow checking (panics nếu vi phạm rules).

    struct Cache {
        items: RefCell<Vec<String>>, // Vec không Copy — phải dùng RefCell
    }

    impl Cache {
        fn new() -> Self {
            Cache { items: RefCell::new(vec![]) }
        }

        fn add(&self, item: String) {
            self.items.borrow_mut().push(item);
        }

        fn len(&self) -> usize {
            self.items.borrow().len()
        }
    }

    let cache = Cache::new();
    cache.add(String::from("a"));
    cache.add(String::from("b"));
    println!("RefCell cache len: {}", cache.len());

    // Ví dụ runtime panic — bỏ comment để xem panic:
    // let r1 = cache.items.borrow();
    // let r2 = cache.items.borrow_mut(); // 💥 panic: already borrowed
}

// ---------------------------------------------------------------------------
// SECTION 5: ENUMS & PATTERN MATCHING + GUARDS
// ---------------------------------------------------------------------------

fn section5_enums_patterns() {
    println!("\n──── Section 5: Enums, Patterns, Guards ────");

    // Rust enum là algebraic data types — mỗi variant có thể mang data khác nhau.
    // Tưởng tượng: TypeScript discriminated unions + memory safety của Rust.

    let state = ConnectionState::Connecting { attempt: 2 };

    match state {
        // ── Match guard (điều kiện if) ─────────────────────────────────
        ConnectionState::Connecting { attempt } if attempt > 5 => {
            println!("Too many attempts, giving up");
        }
        ConnectionState::Connecting { attempt } => {
            println!("Still connecting (attempt {attempt})...");
        }

        // ── Destructuring enum data ─────────────────────────────────────
        ConnectionState::Connected { ref session_id } => {
            println!("Connected! session={session_id}");
        }

        ConnectionState::Failed { ref reason, retries } => {
            println!("Failed after {retries} retries: {reason}");
        }

        ConnectionState::Disconnected => {
            println!("Disconnected");
        }
    }

    // ── if-let: shortcut cho match 1 variant ────────────────────
    if let ConnectionState::Connected { session_id } = &state {
        println!("Connected with session {session_id}");
    } else {
        println!("Not connected");
    }

    // ── Option<T> cũng là enum ─────────────────────────────────────
    let maybe_name: Option<&str> = find_username(42);
    match maybe_name {
        Some(name) => println!("Found user: {name}"),
        None => println!("User 42 not found"),
    }

    // ── Result<T, E> cũng là enum ──────────────────────────────────
    let parse_result: Result<i32, _> = "42".parse::<i32>();
    match parse_result {
        Ok(n) => println!("Parsed: {n}"),
        Err(e) => println!("Parse failed: {e}"),
    }

    // Dùng ? operator trong hàm trả về Result
}

// Enum với data khác nhau trong mỗi variant
enum ConnectionState {
    Disconnected,
    Connecting { attempt: u32 },
    Connected { session_id: String },
    Failed { reason: String, retries: u32 },
}

// Option<T> và Result<T, E> có sẵn trong std — không cần tự implement.
// Nhưng để hiểu bản chất, đây là chúng trông như thế nào:

enum MyOption<T> {
    Some(T),
    None,
}

enum MyResult<T, E> {
    Ok(T),
    Err(E),
}

fn find_username(user_id: u64) -> Option<&'static str> {
    match user_id {
        1 => Some("alice"),
        2 => Some("bob"),
        _ => None,
    }
}

// ──────────────────────────────────────────────────────────────────────────
// TODO #6: Thêm guard vào match này để in "retry" cho
// Failed variants với retries < 3.
// ──────────────────────────────────────────────────────────────────────────
fn todo6_guards(state: &ConnectionState) {
    match state {
        ConnectionState::Connected { .. } => println!("connected"),
        _ => println!("other state"),
    }
}

// ---------------------------------------------------------------------------
// SECTION 6: CUSTOM ERROR TYPES + THISERROR
// ---------------------------------------------------------------------------
// Trong C# bạn throw typed exceptions. Trong Rust: trả về typed Result<T, E>.
// Library crates: tự định nghĩa error enum (thiserror).
// Application code: dùng anyhow cho flexible error context.

fn section6_errors() {
    println!("\n──── Section 6: Errors ────");

    // Dùng custom error type cho application-level code
    match load_user(42) {
        Ok(user) => println!("User: {}, age={}", user.name, user.age),
        Err(e) => eprintln!("Error: {e}"),
    }

    // Error với context chain
    match read_config() {
        Ok(cfg) => println!("Config loaded: {cfg:?}"),
        Err(e) => eprintln!("Config failed: {e}"),
    }
}

// Custom error enum — mỗi variant là 1 loại lỗi riêng
// TODO #8: Thay bằng thiserror sau khi thêm crate.
// Bây giờ tự implement Debug + Display + Error.
use std::fmt;

#[derive(Debug)]
enum AppError {
    UserNotFound(u64),
    InvalidAge { age: u8 },
    ConfigRead(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::UserNotFound(id) => write!(f, "user not found: {}", id),
            AppError::InvalidAge { age } => write!(f, "user has invalid age: {}", age),
            AppError::ConfigRead(msg) => write!(f, "config error: {}", msg),
        }
    }
}

impl std::error::Error for AppError {}

type AppResult<T> = Result<T, AppError>;

struct User {
    user_id: u64,
    name: String,
    age: u8,
}

fn load_user(id: u64) -> AppResult<User> {
    // Giả lập: chỉ id 42 là valid user
    if id == 42 {
        Ok(User {
            user_id: 42,
            name: "Alice".into(),
            age: 30,
        })
    } else {
        Err(AppError::UserNotFound(id))
    }
}

fn read_config() -> AppResult<String> {
    std::fs::read_to_string("/tmp/nonexistent-config.toml")
        .map_err(|e| AppError::ConfigRead(e.to_string()))
}

// ---------------------------------------------------------------------------
// SECTION 7: GUARDS IN MATCH — ĐIỀU KIỆN TRÊN CÁNH MATCH
// ---------------------------------------------------------------------------
// Match guards là điều kiện `if` trên cánh match.
// Được đánh giá SAU KHI pattern match, TRƯỚC khi chọn cánh.

enum Event {
    Click { x: i32, y: i32, button: u8 },
    KeyPress(char),
    Resize { width: u32, height: u32 },
}

fn handle_event(event: &Event) {
    match event {
        // Guard: chỉ match click ở góc trên-trái (âm)
        Event::Click { x, y, button } if *x < 0 || *y < 0 => {
            println!("Negative-coordinate click (button {button})");
        }

        // Guard: chỉ match right-click (button == 2)
        Event::Click { x, y, button } if *button == 2 => {
            println!("Right click at ({x}, {y})");
        }

        Event::Click { x, y, button } => {
            println!("Click at ({x}, {y}), button={button}");
        }

        Event::KeyPress(c) if c.is_ascii_uppercase() => {
            println!("Upper key pressed: '{c}'");
        }

        Event::KeyPress(c) => {
            println!("Key pressed: '{c}'");
        }

        Event::Resize { width, height } if *width == 0 || *height == 0 => {
            println!("Dangerous resize to zero: {}x{width}", height);
        }

        Event::Resize { width, height } => {
            println!("Resized to {width}x{height}");
        }
    }
}

// ──────────────────────────────────────────────────────────────────────────
// TODO #7: Sửa guards trên để:
//   • Left-clicks ở góc (x>0, y>0) in message khác.
//   • Resize có width == height in "Square resize: {w}x{h}".
// ──────────────────────────────────────────────────────────────────────────

// ---------------------------------------------------------------------------
// SECTION 8: MODULES + UNIT TESTS
// ---------------------------------------------------------------------------
// Project Rust thực tế chia code thành modules. Mỗi module có thể có
// tests trong block #[cfg(test)].

// File này là src/main.rs. Để tạo module:
//   src/utils.rs → thêm `mod utils;` ở đầu main.rs
//   src/utils/mod.rs → `pub mod utils;` trong main.rs
//
// Cargo test tìm:
//   • #[cfg(test)] mod tests { ... } trong mỗi file
//   • tests/*_test.rs là integration tests (mỗi file là 1 binary riêng)

// Ví dụ: module nhỏ với hàm toán học
mod math {
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn divide(a: f64, b: f64) -> Result<f64, &'static str> {
        if b == 0.0 {
            Err("division by zero")
        } else {
            Ok(a / b)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_add() {
            assert_eq!(add(2, 3), 5);
            assert_eq!(add(-1, 1), 0);
        }

        #[test]
        fn test_divide_ok() {
            let result = divide(10.0, 2.0);
            assert!(result.is_ok());
            assert_eq!(result.unwrap(), 5.0);
        }

        #[test]
        fn test_divide_by_zero() {
            let result = divide(10.0, 0.0);
            assert!(result.is_err());
            assert_eq!(result.unwrap_err(), "division by zero");
        }

        #[test]
        #[should_panic]
        fn test_panic_example() {
            panic!("this test is expected to panic");
        }
    }
}

fn section8_modules_and_tests() {
    println!("\n──── Section 8: Modules & Tests ────");

    let sum = math::add(10, 20);
    println!("math::add(10, 20) = {sum}");

    match math::divide(22.0, 7.0) {
        Ok(v) => println!("math::divide(22, 7) = {v}"),
        Err(e) => println!("math::divide error: {e}"),
    }

    println!("Chạy `cargo test` để chạy các unit tests trong module trên.");
}

// ---------------------------------------------------------------------------
// SECTION 9: STATE MACHINE — ENUM PATTERN
// ---------------------------------------------------------------------------

fn section9_state_machine() {
    println!("\n──── Section 9: State Machine via Enum ────");

    let states = vec![
        MachineState::Idle,
        MachineState::Processing { step: 1, of: 5 },
        MachineState::Processing { step: 3, of: 5 },
        MachineState::Paused,
        MachineState::Complete,
        MachineState::Error {
            code: 500,
            message: "out of memory".into(),
        },
    ];

    for state in &states {
        match state {
            MachineState::Idle => println!("  idle — waiting for input"),
            MachineState::Processing { step, of } => {
                println!("  processing: step {step} of {of}");
            }
            MachineState::Paused => {
                println!("  paused — press resume");
            }
            MachineState::Complete => {
                println!("  done ✓");
            }
            MachineState::Error { code, message } => {
                println!("  error {code}: {message}");
            }
        }
    }
}

// Rust idiom: làm cho các trạng thái BẤT HỢP LỆ không thể biểu diễn được
// Không có trạng thái hợp lệ nào có step > "of" — nó đơn giản là không tồn tại.
#[derive(Debug)]
enum MachineState {
    Idle,
    Processing { step: u32, of: u32 },
    Paused,
    Complete,
    Error { code: u32, message: String },
}

// ---------------------------------------------------------------------------
// SECTION 10: ITERATORS & CLOSURES
// Từ C# LINQ / TS .map/.filter / Go for-range
// ---------------------------------------------------------------------------

fn section10_iterators() {
    println!("\n──── Section 10: Iterators & Closures ────");

    let scores = vec![("alice", 88), ("bob", 92), ("carol", 75)];

    // Iterators là lazy — không có việc gì xảy ra cho tới .collect(), .count(), .sum(), ...
    // Tương đương: C# LINQ, TS Array methods, Python generators

    let passing: Vec<&str> = scores
        .iter()
        .filter(|(_, score)| *score >= 80)
        .map(|(name, _)| *name)
        .collect();

    println!("Passing students: {:?}", passing);

    // Closures: syntax |x| expr (bạn đã phát hiện ra rồi)
    let squares: Vec<i32> = (1..=5).map(|n| n * n).collect();
    println!("Squares: {squares:?}");

    // Closure capture semantics (tự động trong Rust vs JS/C# closures)
    let threshold = 80; // biến local
    let count = scores.iter().filter(|(_, s)| *s >= threshold).count();
    println!("Count of passing: {count}");
    // threshold được capture bằng immutable borrow tự động.
}

// ---------------------------------------------------------------------------
// SECTION 11: TRAITS — Shared Behavior
// ---------------------------------------------------------------------------
// Trait = Rust's interface system. Định nghĩa behavior mà types có thể implement.
// Tương đương: TS interfaces, C# interfaces, Go interfaces.

// ── 11.1: Trait definition + implementation ──

trait Describable {
    fn describe(&self) -> String;
    
    // Default implementation (optional)
    fn short_desc(&self) -> String {
        format!("{}...", &self.describe()[..3.min(self.describe().len())])
    }
}

struct Person {
    name: String,
    age: u32,
}

impl Describable for Person {
    fn describe(&self) -> String {
        format!("Person {} (age {})", self.name, self.age)
    }
}

struct Item {
    name: String,
    price: f64,
}

impl Describable for Item {
    fn describe(&self) -> String {
        format!("Item {}: ${:.2}", self.name, self.price)
    }
}

fn section11_traits() {
    println!("\n──── Section 11: Traits ────");

    let person = Person { name: "Alice".into(), age: 30 };
    let item = Item { name: "Widget".into(), price: 9.99 };

    // Duck typing: nếu implement Trait thì dùng được
    println!("{}", person.describe());
    println!("{}", person.short_desc());
    println!("{}", item.describe());
    println!("{}", item.short_desc());

    // ── 11.2: Trait bounds trên generic function ──
    // Tương đương: TS <T extends Describable>, C# where T : IDescribable
    
    fn print_desc<T: Describable>(thing: &T) {
        println!("[generic] {}", thing.describe());
    }

    print_desc(&person);
    print_desc(&item);

    // Nhiều bounds: T: Display + Send + 'static
    // Từ tiếng Anh: "T implements Display AND Send AND lives for 'static"

    // ── 11.3: Trait objects (dynamic dispatch) ──
    // Khi cần collection heterogeneous (khác types)
    
    let things: Vec<&dyn Describable> = vec![&person, &item];
    for _thing in things {
        println!("[dyn] {}", item.describe());
        // Dynamic dispatch: slower than generics, nhưng linh hoạt
        // Tương đương: interface[] trong C#, any[] có interface trong TS
    }

    // ── 11.4: Common standard traits ──
    #[derive(Debug, Clone, PartialEq)]
    struct Point {
        x: i32,
        y: i32,
    }

    let p1 = Point { x: 1, y: 2 };
    let p2 = Point { x: 1, y: 2 };
    
    // Debug: {:?} format
    println!("Point debug: {:?}", p1);
    println!("Point pretty: {:#?}", p1);
    
    // Clone: tạo copy (deep copy cho heap data)
    let p3 = p1.clone();
    println!("Clone: {:?} == {:?}? {}", p1, p3, p1 == p3);
    
    // PartialEq: == và != hoạt động
    println!("p1 == p2? {}", p1 == p2);

    // ── 11.5: Impl Trait syntax (return trait without naming concrete type) ──
    fn make_sound() -> impl Describable {
        // Return type là "some type that implements Describable"
        // Caller không cần biết concrete type là gì
        Person { name: "Mystery".into(), age: 99 }
    }
    
    let mystery = make_sound();
    println!("[impl Trait] {}", mystery.describe());
}

// ---------------------------------------------------------------------------
// SECTION 12: 'STATIC LIFETIME & ADVANCED BOUNDS
// ---------------------------------------------------------------------------
// Lifetime là một trong những khái niệm khó nhất với newcomer.
// Mục tiêu: không còn nhầm lẫn với 'static

// ── 12.1: 'static nghĩa là gì? ──
// Có 2 nghĩa của 'static trong Rust:
//
//   1. "có thể sống mãi mãi" — String literals
//      let s: &'static str = "hello";
//      * Literals được lưu trong binary data segment, sống suốt runtime
//      * Đây là cách dễ nhất để có 'static
//
//   2. "không có lifetime reference nào" — owned data
//      Box<T>, Vec<T>, String, HashMap<K,V> đều là 'static
//      Vì chúng sở hữu data trong heap, không borrow từ đâu cả

fn section12_static_lifetime() {
    println!("\n──── Section 12: 'static Lifetime ────");

    // Nghĩa 1: String literals
    let msg: &'static str = "I live forever";
    println!("Literal: {msg}");

    // Nghĩa 2: Owned data
    let owned = String::from("I own my data");
    let _ref_to_owned: &String = &owned;
    // ref_to_owned có lifetime ngắn, KHÔNG phải 'static
    
    // Tuy nhiên, owned String TỰ THÂN nó là 'static:
    // String::from(...) trả về String, không phải &String
    let _boxed: Box<String> = Box::new(String::from("boxed"));
    // Box<String> là 'static vì nó own data, không borrow

    // ── 12.2: Khi nào GẶP 'static trong thực tế ──

    // Case A: thread::spawn YÊU CẦU 'static
    // Vì thread có thể chạy lâu hơn function hiện tại
    std::thread::spawn(|| {
        println!("Thread running...");
    }).join().unwrap();
    // Nếu thử closure borrow data local, sẽ lỗi compile:
    //   let data = String::from("hello");
    //   std::thread::spawn(|| println!("{}", data)); // ❌ data không phải 'static
    
    // Solution: move ownership vào closure
    let data = String::from("hello");
    std::thread::spawn(move || {
        println!("Thread got: {data}");
        // data moved vào closure, closure trở thành 'static
    }).join().unwrap();

    // Case B: Arc<Mutex<T>> cho shared ownership
    use std::sync::{Arc, Mutex};
    
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    
    for _ in 0..3 {
        let counter = Arc::clone(&counter);
        handles.push(std::thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        }));
    }
    
    for handle in handles {
        handle.join().unwrap();
    }
    println!("Counter: {}", *counter.lock().unwrap());
    // Arc<T> là 'static vì nó clone reference count, không borrow thread stack

    // ── 12.3: Lifetime bounds ──
    // Syntax: T: 'static nghĩa là "type T phải sống đủ lâu ('static hoặc lâu hơn)"
    // Thường dùng trong generic constraints với trait objects
    
    fn register_handler<H>(handler: H)
    where
        H: Fn() + 'static,  // Handler phải là 'static (tương tự thread::spawn)
    {
        // Lưu handler để gọi sau này...
        let _ = handler;
        println!("Handler registered");
    }

    // OK: closure không borrow gì → tự 'static
    register_handler(|| println!("handler 1"));
    
    let _msg2 = String::from("temporary");
    // register_handler(|| println!("{}", msg2)); // ❌ LỖI: msg2 không 'static
    
    // Solution: clone vào closure
    let msg3 = String::from("persistent");
    register_handler(move || println!("handler 2: {msg3}"));

    // ── 12.4: Lifetime elision (Rust tự suy luận) ──
    // Bạn không cần ghi lifetime nếu compiler tự infer được:
    //
    // fn first_word(s: &str) -> &str  <=>  fn first_word<'a>(s: &'a str) -> &'a str
    //
    // Rules:
    //   1. Mỗi input lifetime riêng → trở thành output lifetime
    //   2. Nếu chỉ có 1 input lifetime → output lấy lifetime đó
    //   3. Nếu có &self hoặc &mut self → output lấy lifetime của self
    
    fn first_word(s: &str) -> &str {
        s.split_whitespace().next().unwrap_or("")
    }
    
    let text = String::from("hello rust world");
    let word = first_word(&text);
    println!("First word: '{word}'");
    
    // ── 12.5: Tóm tắt: Lifetime anchor points ──
    // • Literals: &'static str (mãi mãi)
    // • Owned (String, Box, Vec, HashMap): tự 'static (không borrow)
    // • References: có lifetime ngắn, phải shorter than owner
    // • thread::spawn: YÊU CẦU 'static hoặc move ownership
    // • Generic bounds: T: 'static nghĩa là T không có non-static references
}

// ---------------------------------------------------------------------------
// ENTRY POINT — chạy tất cả sections
// ---------------------------------------------------------------------------

fn main() {
    section1_ownership();
    section2_borrowing();

    // Show todo2 result
    let word = todo2_first_word("hello rust world");
    println!("\n[TODO2] first word: '{word}'");

    section3_lifetimes();
    section4_smart_pointers();
    section5_enums_patterns();

    // Show todo6 with different states
    println!("\n[TODO6] Guards demo:");
    todo6_guards(&ConnectionState::Connected {
        session_id: "s_abc123".into(),
    });
    todo6_guards(&ConnectionState::Failed {
        reason: "out of memory".into(),
        retries: 3,
    });

    section6_errors();
    println!("\n[Guards] Event handling:");
    handle_event(&Event::Click {
        x: 10,
        y: 20,
        button: 2,
    }); // right-click
    handle_event(&Event::Click {
        x: -5,
        y: 20,
        button: 1,
    }); // negative x, guard triggers
    handle_event(&Event::Resize {
        width: 0,
        height: 100,
    }); // dangerous resize
    handle_event(&Event::KeyPress('A')); // uppercase, guard triggers
    handle_event(&Event::KeyPress('a')); // lowercase, no guard match
    handle_event(&Event::Resize {
        width: 400,
        height: 400,
    }); // square — no guard match, use fallback

    section8_modules_and_tests();
    section9_state_machine();
    section10_iterators();
    section11_traits();
    section12_static_lifetime();

    println!("\n✓ All sections executed. Run `cargo test` for unit tests.");
}
