// Lesson section 7: Actor or Arc<Mutex<T>>, and the pitfalls
// Quiz: each message is atomic, but a get followed by a set is two messages.

use std::sync::mpsc::{self, Sender, SyncSender};
use std::thread;

enum Msg {
    Get(SyncSender<u64>),
    Set(u64),
}

#[derive(Clone)]
struct Cell {
    tx: Sender<Msg>,
}

impl Cell {
    fn get(&self) -> u64 {
        let (r, rx) = mpsc::sync_channel(1);
        self.tx.send(Msg::Get(r)).unwrap();
        rx.recv().unwrap()
    }
    fn set(&self, v: u64) {
        self.tx.send(Msg::Set(v)).unwrap();
    }
}

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut value = 0;
        for msg in rx {
            match msg {
                Msg::Get(reply) => {
                    let _ = reply.send(value);
                }
                Msg::Set(v) => value = v,
            }
        }
    });
    let cell = Cell { tx };
    let threads: Vec<_> = (0..2)
        .map(|_| {
            let cell = cell.clone();
            thread::spawn(move || {
                for _ in 0..1000 {
                    let v = cell.get();
                    cell.set(v + 1);
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    let total = cell.get();
    // Not in the README: the exact value varies from run to run, so only the bound is printed.
    println!("at most 2000: {}", total <= 2000);
}

// expect-stdout:
// at most 2000: true
