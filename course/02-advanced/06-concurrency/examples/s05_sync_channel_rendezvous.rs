// Lesson section 5: Bounded channels, backpressure and rendezvous

use std::sync::mpsc::{self, TrySendError};
use std::thread;

fn main() {
    // Bounded buffer of 2: the third try_send would block, so it reports Full.
    let (tx, rx) = mpsc::sync_channel::<u32>(2);
    tx.try_send(1).unwrap();
    tx.try_send(2).unwrap();
    assert_eq!(tx.try_send(3), Err(TrySendError::Full(3)));
    assert_eq!(rx.recv().unwrap(), 1);
    tx.try_send(3).unwrap();

    // Capacity 0: a rendezvous. send blocks until a receiver takes the value.
    let (tx, rx) = mpsc::sync_channel::<&str>(0);
    assert_eq!(tx.try_send("nobody waiting"), Err(TrySendError::Full("nobody waiting")));
    let h = thread::spawn(move || {
        tx.send("handoff").unwrap(); // returns only once main has received
    });
    assert_eq!(rx.recv().unwrap(), "handoff");
    h.join().unwrap();
    println!("ok");
}

// expect-stdout:
// ok
