// Lesson section 2: Messages and the handle
// Quiz: #[derive(Clone)] on the handle does not need the message type to be Clone.

use std::sync::mpsc::{self, Sender};
use std::thread;

struct Job(Box<dyn FnOnce() -> u32 + Send>); // not Clone

#[derive(Clone)]
struct Runner {
    tx: Sender<(Job, Sender<u32>)>,
}

fn main() {
    let (tx, rx) = mpsc::channel::<(Job, Sender<u32>)>();
    thread::spawn(move || {
        for (job, reply) in rx {
            let _ = reply.send((job.0)());
        }
    });
    let a = Runner { tx };
    let b = a.clone();
    let (reply_tx, reply_rx) = mpsc::channel();
    b.tx.send((Job(Box::new(|| 6 * 7)), reply_tx)).unwrap();
    println!("{}", reply_rx.recv().unwrap());
}

// expect-stdout:
// 42
