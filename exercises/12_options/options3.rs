#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let optional_point = Some(Point { x: 100, y: 200 });

    // TODO: Sửa lỗi biên dịch bằng cách thêm gì đó vào câu lệnh match này.
    // Mượn optional_point để đọc
    match &optional_point {
        Some(p) => println!("Coordinates are {},{}", p.x, p.y),
        _ => panic!("No match!"),
    }

    println!("{optional_point:?}"); // Đừng sửa dòng này.
}
