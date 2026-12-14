// Primer: Before the exercises
// expect-error: E0509
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

struct Worker {
    tx: Sender<u32>,
    handle: JoinHandle<u32>,
}

impl Drop for Worker {
    fn drop(&mut self) {
        println!("dropping worker");
    }
}

impl Worker {
    fn finish(self) -> u32 {
        drop(self.tx); // moving a field out of `self`...
        self.handle.join().unwrap() // ...is not allowed when the type has a Drop impl
    }
}

fn main() {
    let (tx, rx) = mpsc::channel::<u32>();
    let handle = thread::spawn(move || rx.iter().sum());
    tx.send(2).unwrap();
    println!("{}", Worker { tx, handle }.finish());
}
