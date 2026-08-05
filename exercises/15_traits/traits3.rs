trait Licensed {
    // TODO: Thêm triển khai mặc định cho `licensing_info` để
    // các struct bên dưới có thể chia sẻ hành vi mặc định đó
    // mà không cần lặp lại hàm.
    // Thông tin giấy phép mặc định nên là chuỗi "Default license".
    fn licensing_info(&self) -> String {
        String::from("Default license")
    }
}

struct SomeSoftware {
    version_number: i32,
}

struct OtherSoftware {
    version_number: String,
}

impl Licensed for SomeSoftware {} // Đừng sửa dòng này.
impl Licensed for OtherSoftware {} // Đừng sửa dòng này.

fn main() {
    // Bạn có thể thử nghiệm tại đây.
    let some_software = SomeSoftware { version_number: 1 };
    let other_software = OtherSoftware {
        version_number: "v2.0.0".to_string(),
    };
    println!("SomeSoftware: {}", some_software.licensing_info());
    println!("OtherSoftware: {}", other_software.licensing_info());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_licensing_info_the_same() {
        let licensing_info = "Default license";
        let some_software = SomeSoftware { version_number: 1 };
        let other_software = OtherSoftware {
            version_number: "v2.0.0".to_string(),
        };
        assert_eq!(some_software.licensing_info(), licensing_info);
        assert_eq!(other_software.licensing_info(), licensing_info);
    }
}
