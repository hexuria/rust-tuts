// Lesson section 4: Lifecycle and shutdown
// Quiz: messages queued behind Shutdown are never processed.

use std::sync::mpsc;
use std::thread;

enum Msg {
    Add(u32),
    Shutdown,
}

fn main() {
    let (tx, rx) = mpsc::channel();
    let actor = thread::spawn(move || {
        let mut total = 0;
        for msg in rx {
            match msg {
                Msg::Add(n) => total += n,
                Msg::Shutdown => break,
            }
        }
        total
    });
    tx.send(Msg::Add(1)).unwrap();
    tx.send(Msg::Shutdown).unwrap();
    let _ = tx.send(Msg::Add(100)); // may succeed or fail, depending on timing
    println!("{}", actor.join().unwrap());
}

// expect-stdout:
// 1
