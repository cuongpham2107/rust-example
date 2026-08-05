// Lớp bọc mạnh mẽ này cung cấp khả năng lưu trữ một giá trị số nguyên dương.
// TODO: Viết lại bằng generic để nó hỗ trợ bọc BẤT KỲ kiểu nào.
#[derive(Debug)]
struct Wrapper<T> {
    value: T,
}

// TODO: Sửa phần triển khai của struct để generic theo giá trị được bọc.
impl<T> Wrapper<T> {
    fn new(value: T) -> Self {
        Wrapper { value }
    }
}

fn main() {
    // Bạn có thể thử nghiệm tại đây.
    let wrapper_u32 = Wrapper::new(42);
    println!("{:?}", wrapper_u32);
    let wrapper_str = Wrapper::new("Foo");
    println!("{:?}", wrapper_str);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_u32_in_wrapper() {
        assert_eq!(Wrapper::new(42).value, 42);
    }

    #[test]
    fn store_str_in_wrapper() {
        assert_eq!(Wrapper::new("Foo").value, "Foo");
    }
}
