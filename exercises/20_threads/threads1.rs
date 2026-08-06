// Chương trình này tạo nhiều luồng, mỗi luồng chạy ít nhất 250ms và
// mỗi luồng trả về thời gian mà nó đã mất để hoàn thành. Chương trình nên
// đợi cho đến khi tất cả các luồng đã hoàn thành và thu thập các
// giá trị trả về của chúng vào một vector.

use std::{
    thread,
    time::{Duration, Instant},
};

fn main() {
    let mut handles = Vec::new();
    for i in 0..10 {
        let handle = thread::spawn(move || {
            let start = Instant::now();
            thread::sleep(Duration::from_millis(250));
            println!("Thread {i} done");
            start.elapsed().as_millis()
        });
        handles.push(handle);
    }

    let mut results = Vec::new();
    for handle in handles {
        // TODO: Thu thập kết quả của tất cả các luồng vào vector `results`.
        // Sử dụng struct `JoinHandle` được trả về bởi `thread::spawn`.
        let result = handle.join().unwrap();
        results.push(result);
    }

    if results.len() != 10 {
        panic!("Oh no! Some thread isn't done yet!");
    }

    println!();
    for (i, result) in results.into_iter().enumerate() {
        println!("Thread {i} took {result}ms");
    }
}
