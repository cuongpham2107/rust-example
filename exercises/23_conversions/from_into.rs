// Trait `From` được sử dụng để chuyển đổi giá trị sang giá trị. Nếu `From` được
// triển khai, một triển khai của `Into` sẽ tự động được cung cấp.
// Bạn có thể đọc thêm về nó trong tài liệu:
// https://doc.rust-lang.org/std/convert/trait.From.html

#[derive(Debug)]
struct Person {
    name: String,
    age: u8,
}

// Chúng ta triển khai trait Default để sử dụng nó như phương án dự phòng khi
// chuỗi được cung cấp không thể chuyển đổi thành đối tượng `Person`.
impl Default for Person {
    fn default() -> Self {
        Self {
            name: String::from("John"),
            age: 30,
        }
    }
}

// TODO: Hoàn thành triển khai `From` này để có thể phân tích một `Person`
// từ một chuỗi có dạng "Mark,20".
// Lưu ý rằng bạn sẽ cần phân tích thành phần tuổi thành `u8` với cái gì đó
// như `"4".parse::<u8>()`.
//
// Các bước:
// 1. Tách chuỗi đã cho theo các dấu phẩy có trong đó.
// 2. Nếu thao tác tách trả về ít hơn hoặc nhiều hơn 2 phần tử, trả về
//    giá trị mặc định của `Person`.
// 3. Sử dụng phần tử đầu tiên từ thao tác tách làm tên.
// 4. Nếu tên trống, trả về giá trị mặc định của `Person`.
// 5. Phân tích phần tử thứ hai từ thao tác tách thành `u8` làm tuổi.
// 6. Nếu phân tích tuổi thất bại, trả về giá trị mặc định của `Person`.
impl From<&str> for Person {
    fn from(s: &str) -> Self {
        let parts: Vec<&str> = s.split(',').collect();
        if parts.len() != 2 {
            return Person::default();
        }
        let name = parts[0];
        if name.is_empty() {
            return Person::default();
        }
        let Ok(age) = parts[1].parse::<u8>() else {
            return Person::default();
        };
        Person {
            name: name.to_string(),
            age,
        }
    }
}

fn main() {
    // Sử dụng hàm `from`.
    let p1 = Person::from("Mark,20");
    println!("{p1:?}");

    // Vì `From` được triển khai cho Person, chúng ta có thể sử dụng `Into`.
    let p2: Person = "Gerald,70".into();
    println!("{p2:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default() {
        let dp = Person::default();
        assert_eq!(dp.name, "John");
        assert_eq!(dp.age, 30);
    }

    #[test]
    fn test_bad_convert() {
        let p = Person::from("");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_good_convert() {
        let p = Person::from("Mark,20");
        assert_eq!(p.name, "Mark");
        assert_eq!(p.age, 20);
    }

    #[test]
    fn test_bad_age() {
        let p = Person::from("Mark,twenty");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_missing_comma_and_age() {
        let p: Person = Person::from("Mark");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_missing_age() {
        let p: Person = Person::from("Mark,");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_missing_name() {
        let p: Person = Person::from(",1");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_missing_name_and_age() {
        let p: Person = Person::from(",");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_missing_name_and_invalid_age() {
        let p: Person = Person::from(",one");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_trailing_comma() {
        let p: Person = Person::from("Mike,32,");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }

    #[test]
    fn test_trailing_comma_and_some_string() {
        let p: Person = Person::from("Mike,32,dog");
        assert_eq!(p.name, "John");
        assert_eq!(p.age, 30);
    }
}
