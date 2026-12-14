// Primer: Before the exercises
use std::sync::mpsc::{self, Sender};
use std::thread;

enum Msg {
    Add(i64),
    Get(Sender<i64>),
}

fn main() {
    let (tx, rx) = mpsc::channel::<Msg>();
    let actor = thread::spawn(move || {
        let mut total = 0;
        let mut handled = 0;
        for msg in rx {
            match msg {
                Msg::Add(n) => total += n,
                Msg::Get(reply) => {
                    let _ = reply.send(total); // the asker may have stopped waiting
                }
            }
            handled += 1;
        }
        handled // the loop ended because every Sender is gone
    });

    let tx2 = tx.clone();
    thread::spawn(move || tx2.send(Msg::Add(40)).unwrap()).join().unwrap();
    tx.send(Msg::Add(2)).unwrap();

    let (reply_tx, reply_rx) = mpsc::channel();
    tx.send(Msg::Get(reply_tx)).unwrap();
    println!("total = {}", reply_rx.recv().unwrap()); // total = 42

    drop(tx); // the last Sender: the actor's `for` loop ends
    println!("handled = {}", actor.join().unwrap()); // handled = 3
}

// expect-stdout:
// total = 42
// handled = 3
