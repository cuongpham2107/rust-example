// TODO: Sửa lỗi biên dịch mà không thay đổi chữ ký hàm.
fn current_favorite_color() -> String {
    "blue".to_string()
}

fn main() {
    let answer = current_favorite_color();
    println!("My current favorite color is {answer}");
}
