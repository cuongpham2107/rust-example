fn main() {
    // Bạn có thể thử nghiệm tại đây.
}

#[cfg(test)]
mod tests {
    #[test]
    fn simple_option() {
        let target = "rustlings";
        let optional_target = Some(target);

        // TODO: Biến câu lệnh này thành if-let với giá trị là `Some`.
        //
        // word = optional_target {
        //     assert_eq!(word, target);
        // }

        if let Some(word) = optional_target {
            assert_eq!(word, target);
        }
    }

    #[test]
    fn layered_option() {
        let range = 10;
        let mut optional_integers: Vec<Option<i8>> = vec![None];

        for i in 1..=range {
            optional_integers.push(Some(i));
        }

        let mut cursor = range;

        // TODO: Biến câu lệnh này thành while-let. Nhớ rằng `Vec::pop()`
        // thêm một lớp `Option` nữa. Bạn có thể dùng khớp mẫu lồng nhau
        // trong câu lệnh if-let và while-let.
        while let Some(integer) = optional_integers.pop() {
            if let Some(value) = integer {
                assert_eq!(value, cursor);
                cursor -= 1;
            }
        }

        assert_eq!(cursor, 0);
    }
}
