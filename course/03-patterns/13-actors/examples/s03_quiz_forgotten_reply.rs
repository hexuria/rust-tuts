// Lesson section 3: Ask and tell
// Quiz: an arm that drops the reply Sender without answering makes recv return Err.

use std::sync::mpsc::{self, SyncSender};
use std::thread;

enum Msg {
    Lookup(String, SyncSender<u32>),
}

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for msg in rx {
            match msg {
                Msg::Lookup(key, reply) => {
                    if key == "answer" {
                        let _ = reply.send(42);
                    }
                    // other keys: no reply; `reply` is dropped here
                }
            }
        }
    });
    let (reply_tx, reply_rx) = mpsc::sync_channel(1);
    tx.send(Msg::Lookup("question".into(), reply_tx)).unwrap();
    println!("{:?}", reply_rx.recv());
}

// expect-stdout:
// Err(RecvError)
