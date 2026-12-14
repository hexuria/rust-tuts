// Lesson section 3: Ask and tell
// Quiz: messages from one sender arrive in the order they were sent.

use std::sync::mpsc::{self, Sender};
use std::thread;

enum Msg {
    Add(i64),
    Get(Sender<i64>),
}

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut n = 0;
        for msg in rx {
            match msg {
                Msg::Add(k) => n += k,
                Msg::Get(reply) => {
                    let _ = reply.send(n);
                }
            }
        }
    });
    for k in [10, 20, 30] {
        tx.send(Msg::Add(k)).unwrap(); // tell: returns before the actor has run
    }
    let (reply_tx, reply_rx) = mpsc::channel();
    tx.send(Msg::Get(reply_tx)).unwrap();
    println!("{}", reply_rx.recv().unwrap());
}

// expect-stdout:
// 60
