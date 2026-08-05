// Tính lũy thừa của 2 bằng phép dịch bit.
// `1 << n` tương đương với "2 mũ n".
fn power_of_2(n: u8) -> u64 {
    1 << n
}

fn main() {
    // Bạn có thể thử nghiệm tại đây nếu muốn.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn you_can_assert_eq() {
        // TODO: Kiểm thử hàm `power_of_2` với một vài giá trị.
        assert_eq!(power_of_2(1), 2);
        assert_eq!(power_of_2(2), 4);
        assert_eq!(power_of_2(3), 8);
        assert_eq!(power_of_2(4), 16);
    }
}
