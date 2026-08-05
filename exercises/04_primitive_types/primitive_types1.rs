// Boolean (`bool`)

fn main() {
    let is_morning = true;
    if is_morning {
        println!("Good morning!");
    }

    // TODO: Định nghĩa một biến boolean tên `is_evening` trước câu lệnh `if` bên dưới.
    // Giá trị của biến phải là phủ định (đối lập) của `is_morning`.
    // let …
    let is_evening = !is_morning;
    if is_evening {
        println!("Good evening!");
    }
}
