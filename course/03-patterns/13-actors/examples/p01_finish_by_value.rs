// Primer: Before the exercises
// expect-stdout:
// 5
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

// No Drop impl, so a method that takes `self` may move fields out one by one.
struct Worker {
    tx: Sender<u32>,
    handle: JoinHandle<u32>,
}

impl Worker {
    fn spawn() -> Worker {
        let (tx, rx) = mpsc::channel::<u32>();
        // The thread's return value comes back through `join`.
        let handle = thread::spawn(move || rx.iter().sum());
        Worker { tx, handle }
    }

    fn finish(self) -> u32 {
        drop(self.tx); // the last Sender: the actor's loop ends
        self.handle.join().unwrap() // then wait for its final state
    }
}

fn main() {
    let w = Worker::spawn();
    w.tx.send(2).unwrap();
    w.tx.send(3).unwrap();
    println!("{}", w.finish()); // 5
}
