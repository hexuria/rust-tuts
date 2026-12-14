// Lesson section 6: Channels as observers
// Quiz: the original Sender keeps rx.iter() waiting forever.

use std::sync::mpsc;
use std::thread;

pub fn run() -> u32 {
    let (tx, rx) = mpsc::channel();
    for i in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || tx.send(i).unwrap());
    }
    rx.iter().sum()
}

// Not in the README: show that run() never returns without hanging the example. It runs
// on a helper thread; after 500 ms it is still waiting on rx.iter(), because the original
// tx is alive inside run itself. The process then exits anyway.
fn main() {
    let (done_tx, done_rx) = mpsc::channel();
    thread::spawn(move || done_tx.send(run()).unwrap());
    match done_rx.recv_timeout(std::time::Duration::from_millis(500)) {
        Ok(n) => println!("returned {n}"),
        Err(_) => println!("still waiting after 500 ms"),
    }
}

// expect-stdout:
// still waiting after 500 ms
