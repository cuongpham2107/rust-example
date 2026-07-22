// ========== BÀI TẬP OWNERSHIP ==========
// Compile & chạy: cargo run --bin ownership_basics
// Mỗi bài có // FIX ME — sửa code để compile được

fn main() {
    println!("=== BÀI 1: Move ===");
    bài_1_move();

    println!("\n=== BÀI 2: Clone (khi cần giữ cả 2) ===");
    bài_2_clone();

    println!("\n=== BÀI 3: Borrow đọc (&T) ===");
    bài_3_borrow_read();

    println!("\n=== BÀI 4: Borrow sửa (&mut T) ===");
    bài_4_borrow_mut();

    println!("\n=== BÀI 5: Mượn nhiều lần ===");
    bài_5_many_borrows();

    println!("\n=== BÀI 6: Function ownership ===");
    bài_6_fn_ownership();

    println!("\n=== BÀI 7: Return ownership ===");
    bài_7_return();

    println!("\n=== BÀI 8: Scope & Drop ===");
    bài_8_scope();
}

fn bài_1_move() {
    let s1 = String::from("hello");
    // FIX ME: hiện tại s1 bị move, compile lỗi
    let s2 = s1.clone(); // TODO: sửa dòng này
    println!("s1: {s1}, s2: {s2}"); // Cả 2 phải in được

    // 2 cách sửa: clone hoặc borrow
    let s3 = &s1;
    println!("s3: {s3}");
}

fn bài_2_clone() {
    // Không clone — dùng borrow
    let data = vec![1, 2, 3, 4, 5];
    let sum: i32 = data.iter().sum(); // ✅ đọc là được
    let len = data.len(); // ✅ đọc là được
    println!("sum={sum}, len={len}, data={data:?}");
}

fn bài_3_borrow_read() {
    let s = String::from("Rust");
    // FIX ME: dùng & để mượn, không move
    let len = get_length(&s); // TODO: fix call
    println!("'{s}' has length {len}"); // s vẫn dùng được
}

fn get_length(s: &String) -> usize {
    s.len() // chỉ đọc, không sửa
}

fn bài_4_borrow_mut() {
    let mut s = String::from("Hello");
    // FIX ME: mượn quyền sửa
    add_exclamation(&mut s); // TODO: fix
    println!("{s}"); // Phải ra "Hello!"
    assert_eq!(s, "Hello!");
}

fn add_exclamation(s: &mut String) {
    s.push('!');
}

fn bài_5_many_borrows() {
    let mut s = String::from("data");
    // FIX ME: 2 dòng dưới compile lỗi — sửa 1 trong 2 cách
    let r1 = &s; // đọc
    println!("{r1}");
    let r2 = &mut s; // sửa
    r2.push_str("+more");
    println!("{r2}");
    // Gợi ý: r1 xong trước khi r2 bắt đầu — dùng scope
}

fn bài_6_fn_ownership() {
    let s = String::from("take me");
    // FIX ME: hàm take_ownership không trả lại — s bị move
    let s = take_ownership(s); // TODO: hứng lại ownership
    println!("still have: {s}");
}

fn take_ownership(s: String) -> String {
    println!("took: {s}");
    s // trả lại ownership
}

fn bài_7_return() {
    // FIX ME: tạo String bên trong hàm "create" và trả ra
    let s = create_greeting("Rustacean".to_string());
    println!("{s}"); // "Hello, Rustacean!"
}

// TODO: viết lại hàm này — hiện tại sai
fn create_greeting(name: String) -> String {
    // Gợi ý: format!("...", ...) trả về String
    format!("Hello, {name}!")
}

fn bài_8_scope() {
    let x = 42; // i32 implement Copy trait — không move, tự copy
    let y = x; // ✅ Copy (không phải move)
    println!("x={x}, y={y}"); // Cả 2 đều OK

    // FIX ME: tại sao String bị move mà i32 không?
    // Trả lời: ...
    // i32 implement Copy trait (stack-only), String không (heap allocation)
}

// ========== BÀI TẬP NÂNG CAO (tự làm) ==========
// 1. Viết hàm swap(a: &mut String, b: &mut String) — đổi chỗ 2 String
// 2. Viết hàm first_word(s: &str) -> &str — trả về từ đầu tiên
// 3. Giải thích tại sao không thể trả về &str từ String local trong hàm
