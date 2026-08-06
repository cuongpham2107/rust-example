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
    // 1. Regular Struct: truy cập field bằng tên
    let red = ColorRegularStruct { red: 255, green: 0, blue: 0 };
    println!("Red: r={} g={} b={}", red.red, red.green, red.blue);

    // 2. Tuple Struct: truy cập field bằng index
    let blue = ColorTupleStruct(0, 0, 255);
    println!("Blue: r={} g={} b={}", blue.0, blue.1, blue.2);

    // 3. Unit Struct: không có field, thường dùng làm marker
    let unit = UnitStruct;
    println!("Unit struct: {:?}", unit);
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
