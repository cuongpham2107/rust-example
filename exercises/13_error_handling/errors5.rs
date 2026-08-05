// Bài tập này là phiên bản sửa đổi của bài `errors4`. Nó sử dụng một số
// khái niệm mà ta chưa học đến, như `Box` và trait `From`. Hiện tại
// không cần hiểu chi tiết về chúng, nhưng bạn có thể đọc trước nếu muốn.
// Tạm thời, hãy nghĩ về kiểu `Box<dyn ???>` như một kiểu
// "Tôi muốn bất cứ thứ gì làm được ???".
//
// Tóm lại, trường hợp sử dụng Box này dành cho khi bạn muốn sở hữu một
// giá trị và bạn chỉ quan tâm rằng nó là kiểu triển khai một trait cụ thể.
// Để làm vậy, `Box` được khai báo với kiểu `Box<dyn Trait>` trong đó
// `Trait` là trait mà trình biên dịch tìm kiếm trên mọi giá trị được dùng
// trong ngữ cảnh đó. Với bài tập này, ngữ cảnh đó là các lỗi tiềm năng
// có thể được trả về trong một `Result`.

use std::error::Error;
use std::fmt;

#[derive(PartialEq, Debug)]
enum CreationError {
    Negative,
    Zero,
}

// Điều này là cần thiết để `CreationError` có thể triển khai `Error`.
impl fmt::Display for CreationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let description = match *self {
            CreationError::Negative => "number is negative",
            CreationError::Zero => "number is zero",
        };
        f.write_str(description)
    }
}

impl Error for CreationError {}

#[derive(PartialEq, Debug)]
struct PositiveNonzeroInteger(u64);

impl PositiveNonzeroInteger {
    fn new(value: i64) -> Result<PositiveNonzeroInteger, CreationError> {
        match value {
            x if x < 0 => Err(CreationError::Negative),
            0 => Err(CreationError::Zero),
            x => Ok(PositiveNonzeroInteger(x as u64)),
        }
    }
}

// TODO: Thêm kiểu trả về đúng `Result<(), Box<dyn ???>>`. Ta có thể dùng gì
// để mô tả cả hai lỗi? Có trait nào mà cả hai lỗi đều triển khai không?
fn main() -> Result<(), Box<dyn Error>> {
    let pretend_user_input = "42";
    let x: i64 = pretend_user_input.parse()?;
    println!("output={:?}", PositiveNonzeroInteger::new(x)?);
    Ok(())
}
