// Lesson section 6: Channels as observers
// A worker thread reports progress over an mpsc channel.
// Deterministic: one sender, and a channel keeps per-sender order.

#![allow(dead_code)]
use std::sync::mpsc;
use std::thread;

#[derive(Debug)]
enum Event {
    Progress(u8),
    Done,
}

fn main() {
    let (tx, rx) = mpsc::channel();
    let worker = thread::spawn(move || {
        for p in [25, 50, 100] {
            tx.send(Event::Progress(p)).unwrap();
        }
        tx.send(Event::Done).unwrap();
    }); // tx is dropped when the thread ends, which ends the loop below

    for ev in rx {
        println!("{ev:?}");
    }
    worker.join().unwrap();
}

// expect-stdout:
// Progress(25)
// Progress(50)
// Progress(100)
// Done
