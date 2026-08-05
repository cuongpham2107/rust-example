struct Rectangle {
    width: i32,
    height: i32,
}

impl Rectangle {
    // Đừng sửa hàm này.
    fn new(width: i32, height: i32) -> Self {
        if width <= 0 || height <= 0 {
            // Trả về `Result` sẽ tốt hơn ở đây. Nhưng chúng ta muốn học
            // cách kiểm thử các hàm có thể panic.
            panic!("Rectangle width and height must be positive");
        }

        Rectangle { width, height }
    }
}

fn main() {
    // Bạn có thể thử nghiệm tại đây nếu muốn.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correct_width_and_height() {
        // TODO: Bài kiểm thử này nên kiểm tra xem hình chữ nhật có kích thước
        // mà chúng ta truyền vào hàm khởi tạo hay không.
        let rect = Rectangle::new(10, 20);
        assert_eq!(rect.width, 10); // Kiểm tra chiều rộng
        assert_eq!(rect.height, 20); // Kiểm tra chiều cao
    }

    // TODO: Bài kiểm thử này nên kiểm tra xem chương trình có panic không khi
    // chúng ta cố tạo hình chữ nhật với chiều rộng âm.
    #[test]
    #[should_panic]
    fn negative_width() {
        let _rect = Rectangle::new(-10, 10);
    }

    // TODO: Bài kiểm thử này nên kiểm tra xem chương trình có panic không khi
    // chúng ta cố tạo hình chữ nhật với chiều cao âm.
    #[test]
    #[should_panic]
    fn negative_height() {
        let _rect = Rectangle::new(10, -10);
    }
}
