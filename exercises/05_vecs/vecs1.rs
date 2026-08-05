fn array_and_vec() -> ([i32; 4], Vec<i32>) {
    let a = [10, 20, 30, 40]; // Mảng

    // TODO: Tạo một vector tên `v` chứa các phần tử giống hệt như trong mảng `a`.
    // Dùng macro vec!.
    // let v = ???;
    let v = vec![10, 20, 30, 40];
    (a, v)
}

fn main() {
    // Bạn có thể thử nghiệm tại đây nếu muốn.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_array_and_vec_similarity() {
        let (a, v) = array_and_vec();
        assert_eq!(a, *v);
    }
}
