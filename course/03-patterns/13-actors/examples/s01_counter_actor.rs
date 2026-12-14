// Lesson section 1: What an actor is

use std::sync::mpsc;
use std::thread;

enum Msg {
    Add(u64),
    Get(mpsc::Sender<u64>),
}

fn main() {
    let (tx, rx) = mpsc::channel::<Msg>();

    // The actor: a thread that owns `total` and handles one message at a time.
    let actor = thread::spawn(move || {
        let mut total = 0u64; // no Mutex: no other thread can reach it
        for msg in rx {
            match msg {
                Msg::Add(n) => total += n,
                Msg::Get(reply) => {
                    let _ = reply.send(total);
                }
            }
        }
        total // the loop ends when every Sender is gone
    });

    let producers: Vec<_> = (1..=4)
        .map(|i| {
            let tx = tx.clone();
            thread::spawn(move || {
                for _ in 0..1000 {
                    tx.send(Msg::Add(i)).unwrap();
                }
            })
        })
        .collect();
    for p in producers {
        p.join().unwrap();
    }

    let (reply_tx, reply_rx) = mpsc::channel();
    tx.send(Msg::Get(reply_tx)).unwrap();
    println!("total = {}", reply_rx.recv().unwrap());

    drop(tx); // close the mailbox
    println!("final = {}", actor.join().unwrap());
}

// expect-stdout:
// total = 10000
// final = 10000
