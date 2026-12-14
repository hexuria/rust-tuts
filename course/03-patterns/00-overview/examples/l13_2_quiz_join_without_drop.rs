// Overview lesson 13: Actors and message passing (quiz)

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn total() -> u32 {
    let (tx, rx) = mpsc::channel::<u32>();
    let actor = thread::spawn(move || rx.iter().sum::<u32>());
    for n in 1..=3 { tx.send(n).unwrap(); }
    actor.join().unwrap()
}

// Not on the page: total() runs on a helper thread so the example cannot hang.
fn main() {
    let (done_tx, done_rx) = mpsc::channel();
    thread::spawn(move || done_tx.send(total()).unwrap());
    match done_rx.recv_timeout(Duration::from_millis(500)) {
        Ok(n) => println!("{n}"),
        Err(_) => println!("still blocked after 500 ms"),
    }
}

// expect-stdout:
// still blocked after 500 ms
