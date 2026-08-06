fn main() {
    let mut res = 42;
    let option = Some(12);
    // TODO: Sửa lint Clippy.
    if let Some(x) = option {
        res += x;
    }

    println!("{res}");
}
