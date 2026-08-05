// Sử dụng các kiểu lỗi tổng quát như `Box<dyn Error>` không được khuyến khích
// cho mã thư viện, nơi người gọi có thể muốn đưa ra quyết định dựa trên nội dung
// lỗi thay vì chỉ in ra hoặc lan truyền tiếp. Ở đây, ta định nghĩa một kiểu lỗi
// tùy chỉnh để người gọi có thể quyết định làm gì tiếp theo khi hàm của ta
// trả về lỗi.

use std::num::ParseIntError;

#[derive(PartialEq, Debug)]
enum CreationError {
    Negative,
    Zero,
}

// Một kiểu lỗi tùy chỉnh mà ta sẽ sử dụng trong `PositiveNonzeroInteger::parse`.
#[derive(PartialEq, Debug)]
enum ParsePosNonzeroError {
    Creation(CreationError),
    ParseInt(ParseIntError),
}

impl ParsePosNonzeroError {
    fn from_creation(err: CreationError) -> Self {
        Self::Creation(err)
    }

    // TODO: Thêm một hàm chuyển đổi lỗi khác tại đây.
    // fn from_parse_int(???) -> Self { ??? }
}

#[derive(PartialEq, Debug)]
struct PositiveNonzeroInteger(u64);

impl PositiveNonzeroInteger {
    fn new(value: i64) -> Result<Self, CreationError> {
        match value {
            x if x < 0 => Err(CreationError::Negative),
            0 => Err(CreationError::Zero),
            x => Ok(Self(x as u64)),
        }
    }

    fn parse(s: &str) -> Result<Self, ParsePosNonzeroError> {
        // TODO: sửa để trả về lỗi thích hợp thay vì panic
        // khi `parse()` trả về lỗi.
        let x: i64 = s.parse().map_err(|e| ParsePosNonzeroError::ParseInt(e))?;

        Self::new(x).map_err(ParsePosNonzeroError::from_creation)
    }
}

fn main() {
    // Bạn có thể thử nghiệm tại đây.
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_parse_error() {
        assert!(matches!(
            PositiveNonzeroInteger::parse("not a number"),
            Err(ParsePosNonzeroError::ParseInt(_)),
        ));
    }

    #[test]
    fn test_negative() {
        assert_eq!(
            PositiveNonzeroInteger::parse("-555"),
            Err(ParsePosNonzeroError::Creation(CreationError::Negative)),
        );
    }

    #[test]
    fn test_zero() {
        assert_eq!(
            PositiveNonzeroInteger::parse("0"),
            Err(ParsePosNonzeroError::Creation(CreationError::Zero)),
        );
    }

    #[test]
    fn test_positive() {
        let x = PositiveNonzeroInteger::new(42).unwrap();
        assert_eq!(x.0, 42);
        assert_eq!(PositiveNonzeroInteger::parse("42"), Ok(x));
    }
}
