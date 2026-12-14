// Lesson section 5: Backpressure with bounded mailboxes
// An unbounded mailbox never pushes back: every message waits in memory.

use std::sync::mpsc;
use std::thread;

fn main() {
    let (gate_tx, gate_rx) = mpsc::channel::<()>();
    let (tx, rx) = mpsc::channel::<[u8; 64]>();
    let actor = thread::spawn(move || {
        let _ = gate_rx.recv(); // a slow actor: it does not start until released
        rx.iter().count()
    });

    let mut queued = 0;
    for _ in 0..100_000 {
        tx.send([0; 64]).unwrap(); // never blocks, never fails
        queued += 1;
    }
    println!("queued {queued} messages (about {} KB) without blocking", queued * 64 / 1000);

    drop(gate_tx);
    drop(tx);
    println!("actor drained {}", actor.join().unwrap());
}

// expect-stdout:
// queued 100000 messages (about 6400 KB) without blocking
// actor drained 100000
