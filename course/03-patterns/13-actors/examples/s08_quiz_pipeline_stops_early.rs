// Lesson section 8: Pipelines and async actors
// Quiz: the consumer takes 2 items and drops its Receiver. Does the producer stop?

use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::sync_channel::<u32>(1);
    let producer = thread::spawn(move || {
        let mut sent = 0;
        for n in 0.. {
            if tx.send(n).is_err() {
                break;
            }
            sent += 1;
        }
        sent
    });
    let firsts: Vec<u32> = rx.iter().take(2).collect();
    drop(rx);
    let sent = producer.join().unwrap();
    println!("{firsts:?}, producer stopped after at least 2 sends: {}", sent >= 2);
}

// expect-stdout:
// [0, 1], producer stopped after at least 2 sends: true
