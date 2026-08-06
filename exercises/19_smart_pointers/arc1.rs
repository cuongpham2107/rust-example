// Trong bài tập này, chúng ta được cho một `Vec` gồm `u32` tên là `numbers` với
// các giá trị từ 0 đến 99. Chúng ta muốn sử dụng tập hợp số này trong 8
// luồng khác nhau đồng thời. Mỗi luồng sẽ tính tổng của mỗi giá trị thứ tám
// với một độ lệch.
//
// Luồng đầu tiên (độ lệch 0), sẽ tính tổng 0, 8, 16, …
// Luồng thứ hai (độ lệch 1), sẽ tính tổng 1, 9, 17, …
// Luồng thứ ba (độ lệch 2), sẽ tính tổng 2, 10, 18, …
// …
// Luồng thứ tám (độ lệch 7), sẽ tính tổng 7, 15, 23, …
//
// Mỗi luồng nên sở hữu một con trỏ đếm tham chiếu đến vector số.
// Nhưng `Rc` không an toàn với luồng. Do đó, chúng ta cần dùng `Arc`.
//
// Đừng bị phân tâm bởi cách spawn và join các luồng. Chúng ta sẽ thực hành
// điều đó sau trong các bài tập về luồng.

// Đừng sửa các dòng bên dưới.
#![forbid(unused_imports)]
use std::{sync::Arc, thread};

fn main() {
    let numbers: Vec<_> = (0..100u32).collect();

    // TODO: Định nghĩa `shared_numbers` bằng cách sử dụng `Arc`.
    // let shared_numbers = ???;
    let shared_numbers = Arc::new(numbers);
    let mut join_handles = Vec::new();

    for offset in 0..8 {
        // TODO: Định nghĩa `child_numbers` bằng cách sử dụng `shared_numbers`.
        // let child_numbers = ???;
        let child_numbers = Arc::clone(&shared_numbers);

        let handle = thread::spawn(move || {
            let sum: u32 = child_numbers.iter().filter(|&&n| n % 8 == offset).sum();
            println!("Sum of offset {offset} is {sum}");
        });

        join_handles.push(handle);
    }

    for handle in join_handles.into_iter() {
        handle.join().unwrap();
    }
}
