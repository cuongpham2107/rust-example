fn main() {
    let cat = ("Furry McFurson", 3.5);

    // TODO: Giải cấu trúc (destructure) tuple `cat` trong một câu lệnh để println hoạt động.
    // let /* your pattern here */ = cat;
    let (name, age) = cat;
    println!("{name} is {age} years old");
}
