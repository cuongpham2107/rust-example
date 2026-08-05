// Lớp bọc mạnh mẽ này cung cấp khả năng lưu trữ một giá trị số nguyên dương.
// TODO: Viết lại bằng generic để nó hỗ trợ bọc BẤT KỲ kiểu nào.
struct Wrapper {
    value: u32,
}

// TODO: Sửa phần triển khai của struct để generic theo giá trị được bọc.
impl Wrapper {
    fn new(value: u32) -> Self {
        Wrapper { value }
    }
}

fn main() {
    // Bạn có thể thử nghiệm tại đây.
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
