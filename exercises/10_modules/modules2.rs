// Bạn có thể đưa đường dẫn module vào phạm vi và đặt tên mới cho chúng bằng
// từ khóa `use` và `as`.

mod delicious_snacks {
    // TODO: Thêm hai câu lệnh `use` sau sau khi sửa chúng.
    // use self::fruits::PEAR as ???;
    // use self::veggies::CUCUMBER as ???;

    pub mod fruits {
        pub const PEAR: &str = "Pear";
        pub const APPLE: &str = "Apple";
    }

    pub mod veggies {
        pub const CUCUMBER: &str = "Cucumber";
        pub const CARROT: &str = "Carrot";
    }
}

fn main() {
    println!(
        "favorite snacks: {} and {}",
        delicious_snacks::fruits::PEAR,
        delicious_snacks::veggies::CUCUMBER,
    );
}
