// TODO: Hàm này từ chối tạo văn bản để in lên thẻ tên nếu
// bạn truyền vào một chuỗi rỗng. Sẽ tốt hơn nếu nó giải thích vấn đề
// là gì thay vì chỉ trả về `None`. May mắn thay, Rust có một cấu trúc
// tương tự `Option` có thể dùng để biểu thị các tình huống lỗi. Hãy sửa
// chữ ký và phần thân hàm để trả về `Result<String, String>` thay vì
// `Option<String>`.
fn generate_nametag_text(name: String) -> Result<String, String> {
    if name.is_empty() {
        // Không cho phép tên rỗng
        Err("Empty names aren't allowed".to_string())
    } else {
        Ok(format!("Hi! My name is {name}"))
    }
}

fn main() {
    let name = String::from("Cương");
    let result = generate_nametag_text(name);
    println!("{:?}", result);
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_nametag_text_for_a_nonempty_name() {
        assert_eq!(
            generate_nametag_text("Beyoncé".to_string()).as_deref(),
            Ok("Hi! My name is Beyoncé"),
        );
    }

    #[test]
    fn explains_why_generating_nametag_text_fails() {
        assert_eq!(
            generate_nametag_text(String::new())
                .as_ref()
                .map_err(|e| e.as_str()),
            Err("Empty names aren't allowed"),
        );
    }
}
