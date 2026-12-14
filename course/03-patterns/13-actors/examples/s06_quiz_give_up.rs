// Lesson section 6: Failure and supervision
// Quiz: what happens to asks after the supervisor has given up?

use std::panic::{self, AssertUnwindSafe};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
use std::thread;

type Msg = (i32, SyncSender<i32>);

fn run(rx: &Receiver<Msg>) {
    for (n, reply) in rx.iter() {
        assert!(n >= 0, "negative input {n}");
        let _ = reply.send(n * 2);
    }
}

fn ask(tx: &Sender<Msg>, n: i32) -> Option<i32> {
    let (reply_tx, reply_rx) = mpsc::sync_channel(1);
    tx.send((n, reply_tx)).ok()?;
    reply_rx.recv().ok()
}

fn main() {
    panic::set_hook(Box::new(|_| {}));
    let (tx, rx) = mpsc::channel::<Msg>();
    let supervisor = thread::spawn(move || {
        let mut restarts = 0;
        while panic::catch_unwind(AssertUnwindSafe(|| run(&rx))).is_err() {
            if restarts == 2 {
                break; // give up after 2 restarts
            }
            restarts += 1;
        }
        restarts
    });

    let answers: Vec<_> = [1, -1, 2, -1, 3, -1, 4].into_iter().map(|n| ask(&tx, n)).collect();
    println!("{answers:?}");
    drop(tx);
    println!("restarts: {}", supervisor.join().unwrap());
}

// expect-stdout:
// [Some(2), None, Some(4), None, Some(6), None, None]
// restarts: 2
