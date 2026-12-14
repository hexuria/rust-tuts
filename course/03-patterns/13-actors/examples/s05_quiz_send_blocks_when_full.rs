// Lesson section 5: Backpressure with bounded mailboxes
// Quiz: on a full sync_channel, send blocks until the actor makes room.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (gate_tx, gate_rx) = mpsc::channel::<()>();
    let (tx, rx) = mpsc::sync_channel::<u32>(2);
    let actor = thread::spawn(move || {
        let _ = gate_rx.recv(); // paused until main releases it
        rx.iter().sum::<u32>()
    });

    let (progress_tx, progress_rx) = mpsc::channel();
    let producer = thread::spawn(move || {
        for n in 1..=3 {
            tx.send(n).unwrap();
            progress_tx.send(n).unwrap();
        }
    });

    // Not in the README: watch the producer without hanging.
    let mut sent = Vec::new();
    while let Ok(n) = progress_rx.recv_timeout(Duration::from_millis(300)) {
        sent.push(n);
    }
    println!("sent before the actor started: {sent:?}");

    drop(gate_tx); // release the actor; the third send can now complete
    producer.join().unwrap();
    println!("sum = {}", actor.join().unwrap());
}

// expect-stdout:
// sent before the actor started: [1, 2]
// sum = 6
