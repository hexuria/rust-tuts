// Lesson section 6: Failure and supervision
// A supervisor loop that keeps the mailbox and restarts the actor with fresh state.

use std::panic::{self, AssertUnwindSafe};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
use std::thread::{self, JoinHandle};

enum Msg {
    Double(i32, SyncSender<i32>),
    Handled(SyncSender<u32>),
}

const MAX_RESTARTS: u32 = 2;

/// One life of the actor. Returns when the mailbox closes; panics on bad input.
fn run(rx: &Receiver<Msg>) {
    let mut handled = 0u32; // state is rebuilt on every restart
    for msg in rx.iter() {
        match msg {
            Msg::Double(n, reply) => {
                assert!(n >= 0, "negative input {n}");
                handled += 1;
                let _ = reply.send(n * 2);
            }
            Msg::Handled(reply) => {
                let _ = reply.send(handled);
            }
        }
    }
}

fn spawn_supervised() -> (Sender<Msg>, JoinHandle<u32>) {
    let (tx, rx) = mpsc::channel();
    let supervisor = thread::spawn(move || {
        let mut restarts = 0;
        loop {
            match panic::catch_unwind(AssertUnwindSafe(|| run(&rx))) {
                Ok(()) => return restarts, // mailbox closed: done
                Err(_) if restarts < MAX_RESTARTS => restarts += 1, // restart
                Err(_) => return restarts, // give up; rx is dropped
            }
        }
    });
    (tx, supervisor)
}

fn ask<T>(tx: &Sender<Msg>, make: impl FnOnce(SyncSender<T>) -> Msg) -> Option<T> {
    let (reply_tx, reply_rx) = mpsc::sync_channel(1);
    tx.send(make(reply_tx)).ok()?;
    reply_rx.recv().ok()
}

fn main() {
    panic::set_hook(Box::new(|_| {})); // keep the demo's stderr quiet
    let (tx, supervisor) = spawn_supervised();

    println!("{:?}", ask(&tx, |r| Msg::Double(3, r)));
    println!("{:?}", ask(&tx, |r| Msg::Double(4, r)));
    println!("handled: {:?}", ask(&tx, Msg::Handled));
    println!("{:?}", ask(&tx, |r| Msg::Double(-1, r))); // crash 1
    println!("handled: {:?}", ask(&tx, Msg::Handled)); // fresh state
    println!("{:?}", ask(&tx, |r| Msg::Double(5, r)));

    drop(tx);
    println!("restarts: {}", supervisor.join().unwrap());
}

// expect-stdout:
// Some(6)
// Some(8)
// handled: Some(2)
// None
// handled: Some(0)
// Some(10)
// restarts: 1
