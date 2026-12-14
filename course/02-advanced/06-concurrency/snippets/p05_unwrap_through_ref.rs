// Primer: Before the exercises
// expect-error: E0507
use std::sync::mpsc::{self, Sender};

struct Pool {
    sender: Option<Sender<u32>>,
}

impl Pool {
    fn send(&self, n: u32) {
        // unwrap takes the Option by value, but self is only borrowed
        self.sender.unwrap().send(n).unwrap();
    }
}

fn main() {
    let (tx, _rx) = mpsc::channel();
    let p = Pool { sender: Some(tx) };
    p.send(1);
}
