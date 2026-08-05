// `Vec<T>` là generic theo kiểu `T`. Trong hầu hết các trường hợp, trình biên dịch
// có thể suy luận `T`, ví dụ sau khi đẩy một giá trị với kiểu cụ thể vào vector.
// Nhưng trong bài tập này, trình biên dịch cần trợ giúp thông qua chú thích kiểu.

fn main() {
    // TODO: Sửa lỗi biên dịch bằng cách chú thích kiểu cho vector
    // `Vec<T>`. Chọn `T` là một kiểu số nguyên có thể được tạo từ
    // `u8` và `i8`.
    let mut numbers: Vec<i16> = Vec::new();

    // Đừng sửa các dòng bên dưới.
    let n1: u8 = 42;
    numbers.push(n1.into());
    let n2: i8 = -1;
    numbers.push(n2.into());

    println!("{numbers:?}");
}
