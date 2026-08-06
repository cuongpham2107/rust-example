fn main() {
    my_macro!();
}

// TODO: Sửa lỗi biên dịch bằng cách di chuyển toàn bộ định nghĩa của macro này.
#[macro_export]
macro_rules! my_macro {
    () => {
        println!("Check out my macro!");
    };
}
