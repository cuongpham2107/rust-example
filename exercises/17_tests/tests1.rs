// Kiểm thử rất quan trọng để đảm bảo rằng code của bạn làm đúng những gì bạn nghĩ
// nó nên làm.

fn is_even(n: i64) -> bool {
    n % 2 == 0
}

fn main() {
    // Bạn có thể thử nghiệm tại đây nếu muốn.
}

#[cfg(test)]
mod tests {
    // TODO: Nhập `is_even`. Bạn có thể dùng wildcard để nhập mọi thứ trong
    // module bên ngoài.

    #[test]
    fn you_can_assert() {
        // TODO: Kiểm thử hàm `is_even` với một vài giá trị.
        assert!();
        assert!();
    }
}
