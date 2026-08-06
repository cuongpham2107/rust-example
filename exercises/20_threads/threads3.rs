use std::{sync::mpsc, thread, time::Duration};

struct Queue {
    first_half: Vec<u32>,
    second_half: Vec<u32>,
}

impl Queue {
    fn new() -> Self {
        Self {
            first_half: vec![1, 2, 3, 4, 5],
            second_half: vec![6, 7, 8, 9, 10],
        }
    }
}

fn send_tx(q: Queue, tx: mpsc::Sender<u32>) {
    // TODO: Chúng ta muốn gửi `tx` cho cả hai luồng. Nhưng hiện tại, nó bị di chuyển
    // vào luồng đầu tiên. Làm thế nào bạn có thể giải quyết vấn đề này?
    let Queue {
        first_half,
        second_half,
    } = q;
    let tx2 = tx.clone();
    thread::spawn(move || {
        for val in first_half {
            println!("Sending {val:?}");
            tx.send(val).unwrap();
            thread::sleep(Duration::from_millis(250));
        }
    });

    thread::spawn(move || {
        for val in second_half {
            println!("Sending {val:?}");
            tx2.send(val).unwrap();
            thread::sleep(Duration::from_millis(250));
        }
    });
}

fn main() {
    // mpsc::channel: Multiple Producer, Single Consumer
    // tx (sender) clone được → gửi từ nhiều thread
    // rx (receiver) → nhận tuần tự tất cả giá trị
    let (tx, rx) = mpsc::channel();
    let queue = Queue::new();

    // 2 thread cùng gửi dữ liệu qua cùng 1 channel
    send_tx(queue, tx);

    // Nhận dữ liệu: vòng lặp for tự động dừng khi tất cả sender bị drop
    println!("Receiving:");
    let mut received = Vec::new();
    for value in rx {
        println!("  Got: {}", value);
        received.push(value);
    }
    received.sort();
    println!("All received (sorted): {:?}", received);
    // Output: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threads3() {
        let (tx, rx) = mpsc::channel();
        let queue = Queue::new();

        send_tx(queue, tx);

        let mut received = Vec::with_capacity(10);
        for value in rx {
            received.push(value);
        }

        received.sort();
        assert_eq!(received, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
    }
}
