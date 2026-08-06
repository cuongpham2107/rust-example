// Ép kiểu trong Rust được thực hiện thông qua việc sử dụng toán tử `as`.
// Lưu ý rằng toán tử `as` không chỉ được sử dụng khi ép kiểu. Nó cũng giúp
// đổi tên khi import.

fn average(values: &[f64]) -> f64 {
    let total = values.iter().sum::<f64>();
    // TODO: Thực hiện một chuyển đổi trước khi chia.
    let len = values.len() as f64;
    total / len
}

fn main() {
    let values = [3.5, 0.3, 13.0, 11.7];
    println!("{}", average(&values));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_proper_type_and_value() {
        assert_eq!(average(&[3.5, 0.3, 13.0, 11.7]), 7.125);
    }
}
