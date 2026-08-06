// Bài này tương tự như bài tập `from_into` trước đó. Nhưng lần này, chúng ta sẽ
// triển khai `FromStr` và trả về lỗi thay vì dùng giá trị mặc định.
// Ngoài ra, khi triển khai `FromStr`, bạn có thể sử dụng phương thức `parse`
// trên chuỗi để tạo ra một đối tượng của kiểu đã triển khai. Bạn có thể đọc
// thêm về nó trong tài liệu:
// https://doc.rust-lang.org/std/str/trait.FromStr.html

use std::num::ParseIntError;
use std::str::FromStr;

use crate::ParsePersonError::{BadLen, NoName, ParseInt};

#[derive(Debug, PartialEq)]
struct Person {
    name: String,
    age: u8,
}

// Chúng ta sẽ sử dụng kiểu lỗi này cho triển khai `FromStr`.
#[derive(Debug, PartialEq)]
enum ParsePersonError {
    // Số lượng trường không đúng
    BadLen,
    // Trường tên trống
    NoName,
    // Lỗi được bọc từ parse::<u8>()
    ParseInt(ParseIntError),
}

// TODO: Hoàn thành triển khai `FromStr` này để có thể phân tích một `Person`
// từ một chuỗi có dạng "Mark,20".
// Lưu ý rằng bạn sẽ cần phân tích thành phần tuổi thành `u8` với cái gì đó
// như `"4".parse::<u8>()`.
//
// Các bước:
// 1. Tách chuỗi đã cho theo các dấu phẩy có trong đó.
// 2. Nếu thao tác tách trả về ít hơn hoặc nhiều hơn 2 phần tử, trả về
//    lỗi `ParsePersonError::BadLen`.
// 3. Sử dụng phần tử đầu tiên từ thao tác tách làm tên.
// 4. Nếu tên trống, trả về lỗi `ParsePersonError::NoName`.
// 5. Phân tích phần tử thứ hai từ thao tác tách thành `u8` làm tuổi.
// 6. Nếu phân tích tuổi thất bại, trả về lỗi `ParsePersonError::ParseInt`.
impl FromStr for Person {
    type Err = ParsePersonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split(',').collect();
        if parts.len() != 2 {
            return Err(BadLen);
        }
        let name = parts[0];
        if name.is_empty() {
            return Err(NoName);
        }
        let age = parts[1].parse::<u8>().map_err(ParseInt)?;
        Ok(Person {
            name: name.to_string(),
            age,
        })
    }
}

fn main() {
    let p = "Mark,20".parse::<Person>();
    println!("{p:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input() {
        assert_eq!("".parse::<Person>(), Err(BadLen));
    }

    #[test]
    fn good_input() {
        let p = "John,32".parse::<Person>();
        assert!(p.is_ok());
        let p = p.unwrap();
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 32);
    }

    #[test]
    fn missing_age() {
        assert!(matches!("John,".parse::<Person>(), Err(ParseInt(_))));
    }

    #[test]
    fn invalid_age() {
        assert!(matches!("John,twenty".parse::<Person>(), Err(ParseInt(_))));
    }

    #[test]
    fn missing_comma_and_age() {
        assert_eq!("John".parse::<Person>(), Err(BadLen));
    }

    #[test]
    fn missing_name() {
        assert_eq!(",1".parse::<Person>(), Err(NoName));
    }

    #[test]
    fn missing_name_and_age() {
        assert!(matches!(",".parse::<Person>(), Err(NoName | ParseInt(_))));
    }

    #[test]
    fn missing_name_and_invalid_age() {
        assert!(matches!(
            ",one".parse::<Person>(),
            Err(NoName | ParseInt(_)),
        ));
    }

    #[test]
    fn trailing_comma() {
        assert_eq!("John,32,".parse::<Person>(), Err(BadLen));
    }

    #[test]
    fn trailing_comma_and_some_string() {
        assert_eq!("John,32,man".parse::<Person>(), Err(BadLen));
    }
}
