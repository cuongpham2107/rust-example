// Bạn có thể dùng từ khóa `use` để đưa đường dẫn module từ bất kỳ đâu
// và đặc biệt là từ thư viện chuẩn vào phạm vi của bạn.

// TODO: Đưa `SystemTime` và `UNIX_EPOCH` từ module `std::time` vào
// phạm vi của bạn. Điểm thưởng nếu bạn có thể làm điều đó trong một dòng!
// use ???;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(n) => println!("1970-01-01 00:00:00 UTC was {} seconds ago!", n.as_secs()),
        Err(_) => panic!("SystemTime before UNIX EPOCH!"),
    }
}
