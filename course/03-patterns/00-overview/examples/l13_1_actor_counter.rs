// Overview lesson 13: Actors and message passing

use std::sync::mpsc::{self, Sender};
use std::thread;

enum Msg { Add(u64), Get(Sender<u64>) }

#[derive(Clone)]
struct Counter { tx: Sender<Msg> }

impl Counter {
    fn spawn() -> Counter {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut total = 0; // owned by this thread alone: no Mutex
            for msg in rx {
                match msg {
                    Msg::Add(n) => total += n,
                    Msg::Get(reply) => { let _ = reply.send(total); }
                }
            }
        });
        Counter { tx }
    }
    fn add(&self, n: u64) { self.tx.send(Msg::Add(n)).unwrap(); } // tell
    fn get(&self) -> u64 { // ask
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx.send(Msg::Get(reply_tx)).unwrap();
        reply_rx.recv().unwrap()
    }
}

fn main() {
    let counter = Counter::spawn();
    let workers: Vec<_> = (1..=3)
        .map(|i| { let c = counter.clone(); thread::spawn(move || c.add(i)) })
        .collect();
    for w in workers { w.join().unwrap(); }
    println!("{}", counter.get()); // 6
}

// expect-stdout:
// 6
