// Struct chứa dữ liệu, nhưng cũng có thể có logic. Trong bài tập này, chúng ta đã
// định nghĩa struct `Package` và muốn kiểm tra một số logic gắn liền với nó.

#[derive(Debug)]
struct Package {
    sender_country: String,
    recipient_country: String,
    weight_in_grams: u32,
}

impl Package {
    fn new(sender_country: String, recipient_country: String, weight_in_grams: u32) -> Self {
        if weight_in_grams < 10 {
            // Đây không phải là cách bạn nên xử lý lỗi trong Rust, nhưng chúng ta sẽ
            // học về xử lý lỗi sau.
            panic!("Can't ship a package with weight below 10 grams");
        }

        Self {
            sender_country,
            recipient_country,
            weight_in_grams,
        }
    }

    // TODO: Thêm kiểu trả về chính xác cho chữ ký hàm.
    fn is_international(&self) -> bool {
        // TODO: Đọc các bài kiểm tra sử dụng phương thức này để tìm hiểu khi nào một gói
        // hàng được coi là quốc tế.
        self.sender_country != self.recipient_country
    }

    // TODO: Thêm kiểu trả về chính xác cho chữ ký hàm.
    fn get_fees(&self, cents_per_gram: u32) -> u32 {
        // TODO: Tính phí của gói hàng.
        self.weight_in_grams * cents_per_gram
    }
}

fn main() {
    // Struct + impl: đóng gói dữ liệu và logic trong cùng 1 kiểu
    let pkg = Package::new(
        String::from("Vietnam"),
        String::from("Japan"),
        500,
    );

    println!("Package: {:?}", pkg);
    println!("Is international? {}", pkg.is_international());  // true (khác nước)
    println!("Shipping fee: {} cents", pkg.get_fees(3));       // 500g × 3 = 1500

    // Gói nội địa
    let local = Package::new(
        String::from("Vietnam"),
        String::from("Vietnam"),
        200,
    );
    println!("Local package international? {}", local.is_international()); // false
    println!("Local shipping fee: {} cents", local.get_fees(5)); // 200g × 5 = 1000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic]
    fn fail_creating_weightless_package() {
        let sender_country = String::from("Spain");
        let recipient_country = String::from("Austria");

        Package::new(sender_country, recipient_country, 5);
    }

    #[test]
    fn create_international_package() {
        let sender_country = String::from("Spain");
        let recipient_country = String::from("Russia");

        let package = Package::new(sender_country, recipient_country, 1200);

        assert!(package.is_international());
    }

    #[test]
    fn create_local_package() {
        let sender_country = String::from("Canada");
        let recipient_country = sender_country.clone();

        let package = Package::new(sender_country, recipient_country, 1200);

        assert!(!package.is_international());
    }

    #[test]
    fn calculate_transport_fees() {
        let sender_country = String::from("Spain");
        let recipient_country = String::from("Spain");

        let cents_per_gram = 3;

        let package = Package::new(sender_country, recipient_country, 1500);

        assert_eq!(package.get_fees(cents_per_gram), 4500);
        assert_eq!(package.get_fees(cents_per_gram * 2), 9000);
    }
}
