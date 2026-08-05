// Ký tự (`char`)

fn main() {
    // Lưu ý là dùng dấu nháy _đơn_, khác với dấu nháy kép
    // mà bạn hay thấy trước đây.
    let my_first_initial = 'C';
    if my_first_initial.is_alphabetic() {
        println!("Alphabetical!");
    } else if my_first_initial.is_numeric() {
        println!("Numerical!");
    } else {
        println!("Neither alphabetic nor numeric!");
    }

    // TODO: Tương tự ví dụ trước, hãy khai báo một biến tên `your_character`
    // bên dưới với ký tự yêu thích của bạn.
    // Thử một chữ cái, thử một chữ số (trong dấu nháy đơn), thử một ký tự đặc biệt,
    // thử một ký tự từ ngôn ngữ khác, thử một emoji 😉
    // let your_character = '';
    let your_character = '😉';
    if your_character.is_alphabetic() {
        println!("Alphabetical!");
    } else if your_character.is_numeric() {
        println!("Numerical!");
    } else {
        println!("Neither alphabetic nor numeric!");
    }
}
