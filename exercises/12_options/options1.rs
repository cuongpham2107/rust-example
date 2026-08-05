// Hàm này trả về lượng kem còn lại trong tủ lạnh.
// Nếu trước 22:00 (hệ 24 giờ), thì còn 5 muỗng kem. Đến 22:00,
// có người ăn hết, nên không còn muỗng kem nào (giá trị 0). Trả về `None` nếu
// `hour_of_day` lớn hơn 23.
fn maybe_ice_cream(hour_of_day: u16) -> Option<u16> {
    // TODO: Hoàn thành phần thân hàm.
    if hour_of_day < 22 {
        Some(5)
    } else if hour_of_day >= 22 && hour_of_day <= 23 {
        Some(0)
    } else {
        None
    }
}

fn main() {
    // Bạn có thể thử nghiệm tại đây.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_value() {
        // TODO: Sửa bài kiểm tra này. Làm thế nào để lấy giá trị bên trong
        // Option?
        let ice_creams = maybe_ice_cream(12);

        assert_eq!(ice_creams, Some(5)); // Đừng sửa dòng này.
    }

    #[test]
    fn check_ice_cream() {
        assert_eq!(maybe_ice_cream(0), Some(5));
        assert_eq!(maybe_ice_cream(9), Some(5));
        assert_eq!(maybe_ice_cream(18), Some(5));
        assert_eq!(maybe_ice_cream(22), Some(0));
        assert_eq!(maybe_ice_cream(23), Some(0));
        assert_eq!(maybe_ice_cream(24), None);
        assert_eq!(maybe_ice_cream(25), None);
    }
}
