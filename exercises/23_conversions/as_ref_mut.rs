// AsRef và AsMut cho phép chuyển đổi tham chiếu sang tham chiếu với chi phí thấp.
// Đọc thêm về chúng tại https://doc.rust-lang.org/std/convert/trait.AsRef.html và
// https://doc.rust-lang.org/std/convert/trait.AsMut.html.

// Lấy số byte (không phải số ký tự) trong đối số đã cho
// (`.len()` trả về số byte trong một chuỗi).
// TODO: Thêm trait `AsRef` một cách phù hợp làm trait bound.
fn byte_counter<T: AsRef<str>>(arg: T) -> usize {
    arg.as_ref().len()
}

// Lấy số ký tự (không phải số byte) trong đối số đã cho.
fn char_counter<T: AsRef<str>>(arg: T) -> usize {
    arg.as_ref().chars().count()
}

// Bình phương một số bằng cách sử dụng `as_mut()`.
fn num_sq<T: AsMut<u32>>(arg: &mut T) {
    let num = arg.as_mut();
    *num = (*num).pow(2);
}

fn main() {
    // AsRef: chuyển &T → &U với chi phí thấp (không clone)
    // Cả &str và String đều impl AsRef<str> → hàm generic dùng được cả 2
    let s1 = "Café au lait"; // &str
    let s2 = String::from("Cafe au lait"); // String

    // TODO: byte_counter & char_counter chưa có trait bound → sẽ compile sau khi sửa
    // println!("&str  : {} bytes, {} chars", byte_counter(s1), char_counter(s1));
    // println!("String: {} bytes, {} chars", byte_counter(&s2), char_counter(&s2));

    // AsMut: cho phép mượn mutable qua tham chiếu
    // TODO: hoàn thành num_sq trước khi chạy demo bên dưới
    // let mut num = Box::new(7u32);
    // num_sq(&mut num);
    // println!("After (7²): {}", num);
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
