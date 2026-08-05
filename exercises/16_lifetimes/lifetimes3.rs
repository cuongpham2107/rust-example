// Lifetime cũng cần thiết khi struct chứa tham chiếu.

// TODO: Sửa các lỗi biên dịch về struct.
struct Book {
    author: &str,
    title: &str,
}

fn main() {
    let book = Book {
        author: "George Orwell",
        title: "1984",
    };

    println!("{} by {}", book.title, book.author);
}
