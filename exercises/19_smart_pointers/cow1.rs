// Bài tập này khám phá smart pointer `Cow` (Clone-On-Write). Nó có thể
// bao bọc và cung cấp quyền truy cập bất biến vào dữ liệu mượn và clone dữ liệu
// một cách lười biếng khi cần thay đổi hoặc sở hữu. Kiểu này được thiết kế để
// làm việc với dữ liệu mượn tổng quát thông qua trait `Borrow`.

use std::borrow::Cow;

fn abs_all(input: &mut Cow<[i32]>) {
    for ind in 0..input.len() {
        let value = input[ind];
        if value < 0 {
            // Clone thành vector nếu chưa được sở hữu.
            input.to_mut()[ind] = -value;
        }
    }
}

fn main() {
    // Bạn có thể thử nghiệm tại đây nếu muốn.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_mutation() {
        // Clone xảy ra vì `input` cần được thay đổi.
        let vec = vec![-1, 0, 1];
        let mut input = Cow::from(&vec);
        abs_all(&mut input);
        assert!(matches!(input, Cow::Owned(_)));
    }

    #[test]
    fn reference_no_mutation() {
        // Không clone xảy ra vì `input` không cần được thay đổi.
        let vec = vec![0, 1, 2];
        let mut input = Cow::from(&vec);
        abs_all(&mut input);
        // TODO: Thay thế `todo!()` bằng `Cow::Owned(_)` hoặc `Cow::Borrowed(_)`.
        assert!(matches!(input, Cow::Borrowed(_)));
    }

    #[test]
    fn owned_no_mutation() {
        // Chúng ta cũng có thể truyền `vec` không có `&` để `Cow` sở hữu trực tiếp.
        // Trong trường hợp này, không có thay đổi nào xảy ra (tất cả các số đều đã
        // là giá trị tuyệt đối) và do đó cũng không clone. Nhưng kết quả vẫn là
        // owned vì nó chưa từng được mượn hoặc thay đổi.
        let vec = vec![0, 1, 2];
        let mut input = Cow::from(vec);
        abs_all(&mut input);
        // TODO: Thay thế `todo!()` bằng `Cow::Owned(_)` hoặc `Cow::Borrowed(_)`.
        assert!(matches!(input, Cow::Owned(_)));
    }

    #[test]
    fn owned_mutation() {
        // Tất nhiên điều này cũng đúng nếu có thay đổi xảy ra (không phải tất cả
        // các số đều là giá trị tuyệt đối). Trong trường hợp này, lời gọi `to_mut()`
        // trong hàm `abs_all` trả về tham chiếu đến cùng dữ liệu như trước.
        let vec = vec![-1, 0, 1];
        let mut input = Cow::from(vec);
        abs_all(&mut input);
        // TODO: Thay thế `todo!()` bằng `Cow::Owned(_)` hoặc `Cow::Borrowed(_)`.
        assert!(matches!(input, Cow::Owned(_)));
    }
}
