// TODO: Sửa lỗi biên dịch mà không đưa định nghĩa macro ra khỏi
// module này.

mod macros {
    #[macro_export]
    macro_rules! my_macro {
        () => {
            println!("Check out my macro!");
        };
    }
}

fn main() {
    my_macro!();
}
