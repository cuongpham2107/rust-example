// TODO: Sửa lỗi biên dịch trong hàm `main` mà không thay đổi hàm này.
fn is_a_color_word(attempt: &str) -> bool {
    attempt == "green" || attempt == "blue" || attempt == "red"
}

fn main() {
    let word = String::from("green"); // Đừng sửa dòng này.

    //Chuyển đổi String thành &str
    if is_a_color_word(word.as_str()) {
        println!("That is a color word I know!");
    } else {
        println!("That is not a color word I know.");
    }
}
