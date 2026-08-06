// Tại thời điểm biên dịch, Rust cần biết một kiểu chiếm bao nhiêu không gian.
// Điều này trở nên khó khăn với các kiểu đệ quy, nơi một giá trị có thể chứa
// một giá trị khác cùng kiểu như một phần của chính nó. Để giải quyết vấn đề này,
// chúng ta có thể dùng `Box` - một smart pointer dùng để lưu dữ liệu trên heap,
// đồng thời cho phép chúng ta bọc một kiểu đệ quy.
//
// Kiểu đệ quy chúng ta triển khai trong bài tập này là "cons list", một cấu trúc
// dữ liệu thường thấy trong các ngôn ngữ lập trình hàm. Mỗi phần tử trong
// cons list chứa hai thành phần: Giá trị của phần tử hiện tại và phần tử tiếp theo.
// Phần tử cuối cùng là một giá trị gọi là `Nil`.

// TODO: Sử dụng `Box` trong định nghĩa enum để code biên dịch được.
#[derive(PartialEq, Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

// TODO: Tạo một cons list rỗng.
fn create_empty_list() -> List {
    List::Nil
}

// TODO: Tạo một cons list không rỗng.
fn create_non_empty_list() -> List {
    List::Cons(42, Box::new(List::Cons(53, Box::new(List::Nil))))
}

fn main() {
    println!("This is an empty cons list: {:?}", create_empty_list());
    println!(
        "This is a non-empty cons list: {:?}",
        create_non_empty_list(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_empty_list() {
        assert_eq!(create_empty_list(), List::Nil);
    }

    #[test]
    fn test_create_non_empty_list() {
        assert_ne!(create_empty_list(), create_non_empty_list());
    }
}
