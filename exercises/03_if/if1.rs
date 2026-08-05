fn bigger(a: i32, b: i32) -> i32 {
    // TODO: Hoàn thành hàm này để trả về số lớn hơn!
    // Nếu hai số bằng nhau, có thể trả về bất kỳ số nào.
    // Không sử dụng:
    // - lời gọi hàm khác
    // - biến bổ sung
    if a > b { a } else { b }
}

fn main() {
    // Bạn có thể thử nghiệm ở đây nếu muốn.
    bigger(10, 8);
}

// Đừng bận tâm dòng này nhé :)
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_is_bigger_than_eight() {
        assert_eq!(10, bigger(10, 8));
    }

    #[test]
    fn fortytwo_is_bigger_than_thirtytwo() {
        assert_eq!(42, bigger(32, 42));
    }

    #[test]
    fn equal_numbers() {
        assert_eq!(42, bigger(42, 42));
    }
}
