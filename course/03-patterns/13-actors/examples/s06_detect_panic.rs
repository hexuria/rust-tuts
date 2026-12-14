// Lesson section 6: Failure and supervision
// A panicking actor: the asker, later senders and join all find out.

use std::sync::mpsc::{self, SyncSender};
use std::thread;

enum Msg {
    Div(i32, i32, SyncSender<i32>),
}

fn main() {
    let (tx, rx) = mpsc::channel();
    let actor = thread::spawn(move || {
        for msg in rx {
            match msg {
                Msg::Div(a, b, reply) => {
                    let _ = reply.send(a / b); // panics when b == 0
                }
            }
        }
    });

    let (reply_tx, reply_rx) = mpsc::sync_channel(1);
    tx.send(Msg::Div(7, 2, reply_tx)).unwrap();
    println!("7 / 2 -> {:?}", reply_rx.recv());

    // 1. The asker: the reply Sender is dropped while the thread unwinds.
    let (reply_tx, reply_rx) = mpsc::sync_channel(1);
    tx.send(Msg::Div(1, 0, reply_tx)).unwrap();
    println!("1 / 0 -> {:?}", reply_rx.recv());

    // 2. join: Err carries the panic payload.
    match actor.join() {
        Ok(()) => println!("actor finished normally"),
        Err(payload) => {
            let msg = payload
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "unknown".to_string());
            println!("actor panicked: {msg}");
        }
    }

    // 3. Later senders: the Receiver died with the thread.
    let (reply_tx, _reply_rx) = mpsc::sync_channel(1);
    println!("send after the crash -> ok? {}", tx.send(Msg::Div(4, 2, reply_tx)).is_ok());
}

// expect-stdout:
// 7 / 2 -> Ok(3)
// 1 / 0 -> Err(RecvError)
// actor panicked: attempt to divide by zero
// send after the crash -> ok? false
