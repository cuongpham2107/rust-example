struct ColorRegularStruct {
    // TODO: Thêm các trường mà bài kiểm tra `regular_structs` mong đợi.
    // Các trường nên có kiểu dữ liệu gì? Giá trị tối thiểu và tối đa cho màu RGB là bao nhiêu?
    red: u8,
    green: u8,
    blue: u8,
}

struct ColorTupleStruct(
    /* TODO: Thêm các trường mà bài kiểm tra `tuple_structs` mong đợi */
    u8,
    u8,
    u8,
);

#[derive(Debug)]
struct UnitStruct;

fn main() {
    // Bạn có thể tùy ý thử nghiệm ở đây.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regular_structs() {
        // TODO: Khởi tạo một regular struct.
        let green = ColorRegularStruct {
            red: 0,
            green: 255,
            blue: 0,
        };

        assert_eq!(green.red, 0);
        assert_eq!(green.green, 255);
        assert_eq!(green.blue, 0);
    }

    #[test]
    fn tuple_structs() {
        // TODO: Khởi tạo một tuple struct.
        let green = ColorTupleStruct(0, 255, 0);

        assert_eq!(green.0, 0);
        assert_eq!(green.1, 255);
        assert_eq!(green.2, 0);
    }

    #[test]
    fn unit_structs() {
        // TODO: Khởi tạo một unit struct.
        let unit_struct = UnitStruct;
        let message = format!("{unit_struct:?}s are fun!");

        assert_eq!(message, "UnitStructs are fun!");
    }
}
