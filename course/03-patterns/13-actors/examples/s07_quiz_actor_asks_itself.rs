// Lesson section 7: Actor or Arc<Mutex<T>>, and the pitfalls
// Quiz: an actor that asks itself from inside a handler.

use std::sync::mpsc::{self, Sender, SyncSender};
use std::thread;
use std::time::Duration;

enum Msg {
    Get(SyncSender<u32>),
    Double(SyncSender<u32>),
}

#[derive(Clone)]
struct Handle {
    tx: Sender<Msg>,
}

impl Handle {
    fn get(&self) -> u32 {
        let (r, rx) = mpsc::sync_channel(1);
        self.tx.send(Msg::Get(r)).unwrap();
        rx.recv().unwrap()
    }
}

fn spawn() -> Handle {
    let (tx, rx) = mpsc::channel();
    let me = Handle { tx: tx.clone() };
    thread::spawn(move || {
        let value = 21;
        for msg in rx {
            match msg {
                Msg::Get(reply) => {
                    let _ = reply.send(value);
                }
                Msg::Double(reply) => {
                    let _ = reply.send(me.get() * 2); // ask ourselves
                }
            }
        }
    });
    Handle { tx }
}

fn main() {
    let h = spawn();
    let (r, rx) = mpsc::sync_channel(1);
    h.tx.send(Msg::Double(r)).unwrap();
    // Not in the README: wait at most 500 ms instead of forever.
    match rx.recv_timeout(Duration::from_millis(500)) {
        Ok(v) => println!("{v}"),
        Err(_) => println!("no reply after 500 ms: the actor is stuck"),
    }
}

// expect-stdout:
// no reply after 500 ms: the actor is stuck
