// Lesson section 7: Commands across threads
// Quiz: joining the worker while the Sender is alive deadlocks.

use std::sync::mpsc;
use std::thread;

pub fn run_jobs() -> usize {
    let (tx, rx) = mpsc::channel::<Box<dyn FnOnce() + Send>>();
    let worker = thread::spawn(move || {
        let mut n = 0;
        for job in rx {
            job();
            n += 1;
        }
        n
    });
    for _ in 0..3 {
        tx.send(Box::new(|| {})).unwrap();
    }
    worker.join().unwrap()
}

// Not in the README: show the deadlock without hanging the example. run_jobs runs on a
// helper thread; if it has not returned after 500 ms it never will (the worker waits
// for a Sender that the blocked run_jobs keeps alive). The process then exits anyway.
fn main() {
    let (done_tx, done_rx) = mpsc::channel();
    thread::spawn(move || done_tx.send(run_jobs()).unwrap());
    match done_rx.recv_timeout(std::time::Duration::from_millis(500)) {
        Ok(n) => println!("returned {n}"),
        Err(_) => println!("still blocked after 500 ms: deadlock"),
    }
}

// expect-stdout:
// still blocked after 500 ms: deadlock
