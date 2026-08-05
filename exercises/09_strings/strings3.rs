fn trim_me(input: &str) -> &str {
    // TODO: Xóa khoảng trắng ở cả hai đầu của một chuỗi.
    input.trim()
}

fn compose_me(input: &str) -> String {
    // TODO: Thêm " world!" vào chuỗi! Có nhiều cách để làm điều này.
    format!("{} world!", input)
}

fn replace_me(input: &str) -> String {
    // TODO: Thay thế "cars" trong chuỗi bằng "balloons".
    input.replace("cars", "balloons") // sửa cars thành balloons
}

fn main() {
    println!("{}", trim_me("Cường.    "));
    println!("{}", compose_me("Hello"));
    println!("{}", replace_me("I think cars are cool"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trim_a_string() {
        assert_eq!(trim_me("Hello!     "), "Hello!");
        assert_eq!(trim_me("  What's up!"), "What's up!");
        assert_eq!(trim_me("   Hola!  "), "Hola!");
        assert_eq!(trim_me("Hi!"), "Hi!");
    }

    #[test]
    fn compose_a_string() {
        assert_eq!(compose_me("Hello"), "Hello world!");
        assert_eq!(compose_me("Goodbye"), "Goodbye world!");
    }

    #[test]
    fn replace_a_string() {
        assert_eq!(
            replace_me("I think cars are cool"),
            "I think balloons are cool",
        );
        assert_eq!(
            replace_me("I love to look at cars"),
            "I love to look at balloons",
        );
    }
}
