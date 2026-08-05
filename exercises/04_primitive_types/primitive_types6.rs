fn main() {
    // Bạn có thể thử nghiệm tại đây nếu muốn.
}

#[cfg(test)]
mod tests {
    #[test]
    fn indexing_tuple() {
        let numbers = (1, 2, 3);

        // TODO: Dùng chỉ mục tuple để truy cập phần tử thứ hai của `numbers`
        // và gán nó cho một biến tên `second`.
        // let second = ???;
        let second = numbers.1;
        assert_eq!(second, 2, "This is not the 2nd number in the tuple!");
    }
}
