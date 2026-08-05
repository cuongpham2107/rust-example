// Khi thực hiện các thao tác trên các phần tử trong một tập hợp, iterator là
// rất cần thiết. Module này giúp bạn làm quen với cấu trúc của việc sử dụng
// iterator và cách duyệt qua các phần tử trong một tập hợp có thể lặp.

fn main() {
    // Bạn có thể thử nghiệm tại đây nếu muốn.
}

#[cfg(test)]
mod tests {
    #[test]
    fn iterators() {
        let my_fav_fruits = ["banana", "custard apple", "avocado", "peach", "raspberry"];

        // TODO: Tạo một iterator từ mảng.
        let mut fav_fruits_iterator = my_fav_fruits.iter(); // iter => tạo ra một iterator từ mảng

        assert_eq!(fav_fruits_iterator.next(), Some(&"banana")); // phần tử tiếp theo có giá trị `Some(&"banana")`
        assert_eq!(fav_fruits_iterator.next(), Some(&"custard apple")); // TODO: Thay thế `todo!()`
        assert_eq!(fav_fruits_iterator.next(), Some(&"avocado"));
        assert_eq!(fav_fruits_iterator.next(), Some(&"peach")); // TODO: Thay thế `todo!()`
        assert_eq!(fav_fruits_iterator.next(), Some(&"raspberry"));
        assert_eq!(fav_fruits_iterator.next(), None); // TODO: Thay thế `todo!()`
    }
}
