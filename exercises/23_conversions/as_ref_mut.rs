// AsRef và AsMut cho phép chuyển đổi tham chiếu sang tham chiếu với chi phí thấp.
// Đọc thêm về chúng tại https://doc.rust-lang.org/std/convert/trait.AsRef.html và
// https://doc.rust-lang.org/std/convert/trait.AsMut.html.

// Lấy số byte (không phải số ký tự) trong đối số đã cho
// (`.len()` trả về số byte trong một chuỗi).
// TODO: Thêm trait `AsRef` một cách phù hợp làm trait bound.
fn byte_counter<T>(arg: T) -> usize {
    arg.as_ref().len()
}

// Lấy số ký tự (không phải số byte) trong đối số đã cho.
// TODO: Thêm trait `AsRef` một cách phù hợp làm trait bound.
fn char_counter<T>(arg: T) -> usize {
    arg.as_ref().chars().count()
}

// Bình phương một số bằng cách sử dụng `as_mut()`.
// TODO: Thêm trait bound phù hợp.
fn num_sq<T>(arg: &mut T) {
    // TODO: Triển khai thân hàm.
}

fn main() {
    // Bạn có thể tùy ý thử nghiệm ở đây.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn different_counts() {
        let s = "Café au lait";
        assert_ne!(char_counter(s), byte_counter(s));
    }

    #[test]
    fn same_counts() {
        let s = "Cafe au lait";
        assert_eq!(char_counter(s), byte_counter(s));
    }

    #[test]
    fn different_counts_using_string() {
        let s = String::from("Café au lait");
        assert_ne!(char_counter(s.clone()), byte_counter(s));
    }

    #[test]
    fn same_counts_using_string() {
        let s = String::from("Cafe au lait");
        assert_eq!(char_counter(s.clone()), byte_counter(s));
    }

    #[test]
    fn mut_box() {
        let mut num: Box<u32> = Box::new(3);
        num_sq(&mut num);
        assert_eq!(*num, 9);
    }
}
