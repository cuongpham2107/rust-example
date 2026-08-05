// Dựa trên bài tập trước, chúng ta muốn tất cả các luồng hoàn thành công việc
// của chúng. Nhưng lần này, các luồng được tạo ra cần chịu trách nhiệm cập nhật
// một giá trị được chia sẻ: `JobStatus.jobs_done`

use std::{sync::Arc, thread, time::Duration};

struct JobStatus {
    jobs_done: u32,
}

fn main() {
    // TODO: `Arc` là chưa đủ nếu bạn muốn một trạng thái được chia sẻ **có thể thay đổi**.
    let status = Arc::new(JobStatus { jobs_done: 0 });

    let mut handles = Vec::new();
    for _ in 0..10 {
        let status_shared = Arc::clone(&status);
        let handle = thread::spawn(move || {
            thread::sleep(Duration::from_millis(250));

            // TODO: Bạn phải thực hiện một hành động trước khi cập nhật giá trị được chia sẻ.
            status_shared.jobs_done += 1;
        });
        handles.push(handle);
    }

    // Đợi cho tất cả các công việc hoàn thành.
    for handle in handles {
        handle.join().unwrap();
    }

    // TODO: In giá trị của `JobStatus.jobs_done`.
    println!("Jobs done: {}", todo!());
}
