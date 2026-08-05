#[derive(Debug, PartialEq, Eq)]
enum DivisionError {
    // Ví dụ: 42 / 0
    DivideByZero,
    // Trường hợp duy nhất cho `i64`: `i64::MIN / -1` vì kết quả là `i64::MAX + 1`
    IntegerOverflow,
    // Ví dụ: 5 / 2 = 2.5
    NotDivisible,
}

// TODO: Tính `a` chia cho `b` nếu `a` chia hết cho `b`.
// Ngược lại, trả về lỗi phù hợp.
fn divide(a: i64, b: i64) -> Result<i64, DivisionError> {
    if b == 0 {
        return Err(DivisionError::DivideByZero);
    }
    if a == i64::MIN && b == -1 {
        return Err(DivisionError::IntegerOverflow);
    }
    if a % b != 0 {
        return Err(DivisionError::NotDivisible);
    }
    Ok(a / b)
}

// TODO: Thêm kiểu trả về đúng và hoàn thành thân hàm.
// Đầu ra mong muốn: `Ok([1, 11, 1426, 3])`
// `collect()` ở đây chuyển iterator `Result<i64, E>` thành `Result<Vec<i64>, E>`.
// Cơ chế: nếu TẤT CẢ item đều là `Ok(v)` → gom các `v` vào Vec, bọc trong `Ok`.
//         nếu CÓ MỘT item là `Err(e)` → dừng ngay, trả về `Err(e)` đầu tiên.
// Dùng khi muốn "fail fast": hoặc lấy hết kết quả, hoặc báo lỗi.
fn result_with_list() -> Result<Vec<i64>, DivisionError> {
    let numbers = [27, 297, 38502, 81];
    let division_results = numbers.into_iter().map(|n| divide(n, 27));
    division_results.collect()
}

// TODO: Thêm kiểu trả về đúng và hoàn thành thân hàm.
// Đầu ra mong muốn: `[Ok(1), Ok(11), Ok(1426), Ok(3)]`
// `collect()` ở đây chuyển iterator `Result<i64, E>` thành `Vec<Result<i64, E>>`.
// Cơ chế: giữ nguyên từng `Ok`/`Err` vào vector, KHÔNG kiểm tra lỗi.
// Dùng khi muốn xử lý riêng từng kết quả (biết dòng nào lỗi, không bỏ sót).
fn list_of_results() -> Vec<Result<i64, DivisionError>> {
    let numbers = [27, 297, 38502, 81];
    let division_results = numbers.into_iter().map(|n| divide(n, 27));
    division_results.collect()
}

fn main() {
    // Bạn có thể thử nghiệm tại đây nếu muốn.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_success() {
        assert_eq!(divide(81, 9), Ok(9));
        assert_eq!(divide(81, -1), Ok(-81));
        assert_eq!(divide(i64::MIN, i64::MIN), Ok(1));
    }

    #[test]
    fn test_divide_by_0() {
        assert_eq!(divide(81, 0), Err(DivisionError::DivideByZero));
    }

    #[test]
    fn test_integer_overflow() {
        assert_eq!(divide(i64::MIN, -1), Err(DivisionError::IntegerOverflow));
    }

    #[test]
    fn test_not_divisible() {
        assert_eq!(divide(81, 6), Err(DivisionError::NotDivisible));
    }

    #[test]
    fn test_divide_0_by_something() {
        assert_eq!(divide(0, 81), Ok(0));
    }

    #[test]
    fn test_result_with_list() {
        assert_eq!(result_with_list().unwrap(), [1, 11, 1426, 3]);
    }

    #[test]
    fn test_list_of_results() {
        assert_eq!(list_of_results(), [Ok(1), Ok(11), Ok(1426), Ok(3)]);
    }
}
