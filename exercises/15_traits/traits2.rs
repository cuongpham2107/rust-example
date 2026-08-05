trait AppendBar {
    fn append_bar(self) -> Self;
}

// TODO: Triển khai trait `AppendBar` cho một vector chứa chuỗi.
// `append_bar` sẽ đẩy chuỗi "Bar" vào vector.
impl AppendBar for Vec<String> {
    fn append_bar(mut self) -> Self {
        self.push(String::from("Bar"));
        self
    }
}

fn main() {
    // Bạn có thể thử nghiệm tại đây.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_vec_pop_eq_bar() {
        let mut foo = vec![String::from("Foo")].append_bar();
        assert_eq!(foo.pop().unwrap(), "Bar");
        assert_eq!(foo.pop().unwrap(), "Foo");
    }
}
