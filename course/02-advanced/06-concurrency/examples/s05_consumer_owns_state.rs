// Lesson section 5: Ownership moves with the message (a consumer thread owns the state)

use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<u64>();
    let consumer = thread::spawn(move || {
        let mut total = 0;
        for n in rx {
            total += n; // runs until every Sender is gone
        }
        total
    });
    for n in 1..=100 {
        tx.send(n).unwrap();
    }
    drop(tx);
    let total = consumer.join().unwrap();
    println!("{total}");
    assert_eq!(total, 5050);
}

// expect-stdout:
// 5050
