#![allow(clippy::ptr_arg)]

// TODO: Sửa lỗi biên dịch mà không thay đổi gì ngoài việc thêm hoặc
// xóa tham chiếu (ký tự `&`).

// Không nên chiếm quyền sở hữu
fn get_char(data: &String) -> char {
    data.chars().last().unwrap() // chỉ đọc nền không cần owner
}

// Nên chiếm quyền sở hữu -
fn string_uppercase(mut data: String) {
    data = data.to_uppercase(); // to_uppercase() trả về một String mới nên cần gán lại data owner

    println!("{data}");
}

fn main() {
    let mut data = "Rust is great!".to_string();

    get_char(&mut data);

    string_uppercase(data);
}
