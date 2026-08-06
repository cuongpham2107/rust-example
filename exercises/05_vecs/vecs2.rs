fn vec_loop(input: &[i32]) -> Vec<i32> {
    let mut output = Vec::new();

    for element in input {
        // TODO: Nhân mỗi phần tử trong slice `input` với 2 rồi đẩy vào
        // vector `output`.
        output.push(*element * 2)
    }

    output
}

fn vec_map_example(input: &[i32]) -> Vec<i32> {
    // Một ví dụ về việc thu thập vector sau khi ánh xạ (map).
    // Ta ánh xạ mỗi phần tử của slice `input` thành giá trị của nó cộng thêm 1.
    // Nếu đầu vào là `[1, 2, 3]`, đầu ra sẽ là `[2, 3, 4]`.
    input.iter().map(|element| element + 1).collect()
}

fn vec_map(input: &[i32]) -> Vec<i32> {
    // TODO: Ở đây, ta cũng muốn nhân mỗi phần tử trong slice `input`
    // với 2, nhưng dùng ánh xạ iterator thay vì tự đẩy vào một vector
    // rỗng.
    // Xem ví dụ trong hàm `vec_map_example` ở trên.
    // input.iter().map(|element| *element * 2).collect()
    input.iter().map(|e| *e * 2).collect()
}

fn main() {
    // Bạn có thể thử nghiệm tại đây nếu muốn.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec_loop() {
        let input = [2, 4, 6, 8, 10];
        let ans = vec_loop(&input);
        assert_eq!(ans, [4, 8, 12, 16, 20]);
    }

    #[test]
    fn test_vec_map_example() {
        let input = [1, 2, 3];
        let ans = vec_map_example(&input);
        assert_eq!(ans, [2, 3, 4]);
    }

    #[test]
    fn test_vec_map() {
        let input = [2, 4, 6, 8, 10];
        let ans = vec_map(&input);
        assert_eq!(ans, [4, 8, 12, 16, 20]);
    }
}
