// Lesson section 7: Commands across threads
// An actor: a thread that owns the state and receives enum messages.
// Deterministic: the writers are joined before the queries, and the digits are sorted.

use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

enum Msg {
    Append(String),
    Len(Sender<usize>),
    Snapshot(Sender<String>),
}

fn spawn_doc() -> (Sender<Msg>, JoinHandle<()>) {
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let mut text = String::new(); // owned by this thread alone: no lock
        for msg in rx {
            match msg {
                Msg::Append(s) => text.push_str(&s),
                Msg::Len(reply) => {
                    let _ = reply.send(text.len()); // the asker may have gone away
                }
                Msg::Snapshot(reply) => {
                    let _ = reply.send(text.clone());
                }
            }
        }
    });
    (tx, handle)
}

fn main() {
    let (doc, actor) = spawn_doc();
    let writers: Vec<_> = (0..3)
        .map(|id| {
            let doc = doc.clone();
            thread::spawn(move || {
                for _ in 0..2 {
                    doc.send(Msg::Append(id.to_string())).unwrap();
                }
            })
        })
        .collect();
    for w in writers {
        w.join().unwrap();
    }

    let (reply_tx, reply_rx) = mpsc::channel();
    doc.send(Msg::Len(reply_tx)).unwrap();
    println!("len = {}", reply_rx.recv().unwrap()); // len = 6 (digit order varies)

    let (reply_tx, reply_rx) = mpsc::channel();
    doc.send(Msg::Snapshot(reply_tx)).unwrap();
    let mut digits: Vec<char> = reply_rx.recv().unwrap().chars().collect();
    digits.sort();
    println!("{digits:?}"); // ['0', '0', '1', '1', '2', '2']

    drop(doc);
    actor.join().unwrap();
}

// expect-stdout:
// len = 6
// ['0', '0', '1', '1', '2', '2']
