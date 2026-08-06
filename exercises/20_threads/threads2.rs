// Dựa trên bài tập trước, chúng ta muốn tất cả các luồng hoàn thành công việc
// của chúng. Nhưng lần này, các luồng được tạo ra cần chịu trách nhiệm cập nhật
// một giá trị được chia sẻ: `JobStatus.jobs_done`

use std::{
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

struct JobStatus {
    jobs_done: u32,
}

fn main() {
    // Arc<Mutex<JobStatus>>: Arc để share giữa nhiều thread, Mutex để ghi an toàn.
    // Nếu chỉ dùng Arc<JobStatus> thì chỉ đọc được, không ghi được.
    let status = Arc::new(Mutex::new(JobStatus { jobs_done: 0 }));
    //               ^^^^^^
    //               Mutex bảo vệ JobStatus, chỉ cho 1 thread truy cập tại 1 thời điểm

    let mut handles = Vec::new();
    for _ in 0..10 {
        // Arc::clone: tăng atomic counter, KHÔNG copy dữ liệu.
        // Mỗi thread nhận 1 Arc handle riêng, cùng trỏ về Mutex<JobStatus> trong heap.
        let status_shared = Arc::clone(&status);
        let handle = thread::spawn(move || {
            thread::sleep(Duration::from_millis(250));

            // lock(): gọi Mutex::lock, nếu thread khác đang giữ lock thì chờ.
            // Khi lock được, trả về MutexGuard<JobStatus> cho phép &mut JobStatus.
            // unwrap(): nếu thread giữ lock bị panic thì error ở đây.
            let mut status = status_shared.lock().unwrap();
            status.jobs_done += 1;
            // status (MutexGuard) bị drop ở đây → tự động unlock Mutex
        });
        handles.push(handle);
    }

    // Đợi cho tất cả các công việc hoàn thành.
    for handle in handles {
        handle.join().unwrap();
    }

    // join() đảm bảo TẤT CẢ thread đã kết thúc trước khi đọc kết quả.
    // Vẫn cần lock() để đọc jobs_done vì Mutex không phân biệt đọc/ghi.
    println!("Jobs done: {}", status.lock().unwrap().jobs_done);
}
