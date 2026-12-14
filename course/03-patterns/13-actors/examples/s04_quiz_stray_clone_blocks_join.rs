// Lesson section 4: Lifecycle and shutdown
// Quiz: a forgotten clone of the handle keeps the mailbox open, so join never returns.

use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::Duration;

#[derive(Clone)]
struct Handle {
    tx: Sender<u32>,
}

fn run() -> u32 {
    let (tx, rx) = mpsc::channel::<u32>();
    let actor = thread::spawn(move || rx.iter().sum::<u32>());
    let handle = Handle { tx };
    let workers = vec![handle.clone(), handle.clone()];
    for w in &workers {
        w.tx.send(1).unwrap();
    }
    drop(handle);
    actor.join().unwrap()
}

// Not in the README: run() goes on a helper thread so the example cannot hang.
// If it has not returned after 500 ms it never will; main then exits anyway.
fn main() {
    let (done_tx, done_rx) = mpsc::channel();
    thread::spawn(move || done_tx.send(run()).unwrap());
    match done_rx.recv_timeout(Duration::from_millis(500)) {
        Ok(n) => println!("returned {n}"),
        Err(_) => println!("still blocked after 500 ms"),
    }
}

// expect-stdout:
// still blocked after 500 ms
