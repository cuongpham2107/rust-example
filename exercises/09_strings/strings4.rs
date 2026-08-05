// Các lời gọi hàm này nên được thay thế bằng lời gọi `string_slice` hoặc `string`.
fn placeholder() {}

fn string_slice(arg: &str) {
    println!("{arg}");
}

fn string(arg: String) {
    println!("{arg}");
}

// TODO: Đây là một loạt các giá trị - một số là `String`, một số là `&str`.
// Nhiệm vụ của bạn là thay thế `placeholder(…)` bằng `string_slice(…)`
// hoặc `string(…)` tùy thuộc vào kiểu của từng giá trị.
fn main() {
    string_slice("blue");

    string("red".to_string());

    string(String::from("hi"));

    string("rust is fun!".to_owned());

    string_slice("nice weather".into());

    string(format!("Interpolation {}", "Station"));

    // CẢNH BÁO: Đây là chỉ mục byte, không phải chỉ mục ký tự.
    // Có thể dùng `s.chars().nth(INDEX)` để lập chỉ mục ký tự.
    string_slice(&String::from("abc")[0..1]);

    string_slice("  hello there ".trim());

    string("Happy Monday!".replace("Mon", "Tues"));

    string("mY sHiFt KeY iS sTiCkY".to_lowercase());
}
