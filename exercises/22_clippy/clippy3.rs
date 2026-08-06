// Đây là một số bản sửa Clippy dễ dàng hơn để bạn thấy được tiện ích của nó 📎
// TODO: Sửa tất cả các lint Clippy.
use std::mem;
#[rustfmt::skip]
#[allow(unused_variables, unused_assignments)]
fn main() {
    let my_option: Option<&str> = None;
    // Giả sử rằng bạn không biết giá trị của `my_option`.
    // Trong trường hợp `Some`, chúng ta muốn in giá trị của nó.
    if let Some(value) = my_option {
        println!("{}", value);
    }

    let my_arr = &[
        -1, -2, -3,
        -4, -5, -6
    ];
    println!("My array! Here it is: {my_arr:?}");

    let mut my_empty_vec = vec![1, 2, 3, 4, 5];
    my_empty_vec.clear();
    println!("This Vec is empty, see? {my_empty_vec:?}");

    let mut value_a = 45;
    let mut value_b = 66;
    // Hãy hoán đổi hai giá trị này!
    mem::swap(&mut value_a, &mut value_b);
    println!("value a: {value_a}; value b: {value_b}");
}
