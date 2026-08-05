fn factorial(num: u64) -> u64 {
    // TODO: Hoàn thành hàm này để trả về giai thừa của `num`, được định nghĩa
    // là `1 * 2 * 3 * … * num`.
    // https://en.wikipedia.org/wiki/Factorial
    //
    // Không sử dụng:
    // - early return (sử dụng từ khóa `return` một cách tường minh)
    // Cố gắng không sử dụng:
    // - vòng lặp kiểu mệnh lệnh (for/while)
    // - biến bổ sung
    // Thử thách thêm, đừng sử dụng:
    // - đệ quy
    //
    let mut result = 1;
    for i in 1..=num {
        result *= i;
    }
    result
}

fn main() {
    // Bạn có thể thử nghiệm tại đây nếu muốn.
    println!("{}", factorial(19));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factorial_of_0() {
        assert_eq!(factorial(0), 1);
    }

    #[test]
    fn factorial_of_1() {
        assert_eq!(factorial(1), 1);
    }
    #[test]
    fn factorial_of_2() {
        assert_eq!(factorial(2), 2);
    }

    #[test]
    fn factorial_of_4() {
        assert_eq!(factorial(4), 24);
    }
}
