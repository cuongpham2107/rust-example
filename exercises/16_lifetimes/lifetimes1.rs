// Trình biên dịch Rust cần biết cách kiểm tra xem các tham chiếu được cung cấp có
// hợp lệ hay không, để có thể thông báo cho lập trình viên nếu một tham chiếu có
// nguy cơ ra khỏi phạm vi trước khi được sử dụng. Hãy nhớ rằng, tham chiếu là mượn
// và không sở hữu dữ liệu của chính nó. Điều gì xảy ra nếu chủ sở hữu ra khỏi phạm vi?

// TODO: Sửa lỗi biên dịch bằng cách cập nhật chữ ký hàm.
fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn main() {
    // Bạn có thể thử nghiệm tại đây nếu muốn.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_longest() {
        assert_eq!(longest("abcd", "123"), "abcd");
        assert_eq!(longest("abc", "1234"), "1234");
    }
}
