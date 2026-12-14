// Lesson section 5: Sharing a receiver (`while let` vs a separate `let`)

use std::sync::mpsc;
use std::sync::Mutex;

fn main() {
    let (tx, rx) = mpsc::channel::<i32>();
    let rx = Mutex::new(rx);
    tx.send(1).unwrap();
    drop(tx);

    // The MutexGuard temporary lives for the whole loop body, even in edition 2024,
    // so other workers could not receive while this job runs.
    while let Ok(job) = rx.lock().unwrap().recv() {
        assert!(rx.try_lock().is_err());
        println!("job {job} ran while still holding the receiver lock");
    }

    let (tx, rx) = mpsc::channel::<i32>();
    let rx = Mutex::new(rx);
    tx.send(2).unwrap();
    drop(tx);
    loop {
        let msg = rx.lock().unwrap().recv(); // guard dropped at the `;`
        let Ok(job) = msg else { break };
        assert!(rx.try_lock().is_ok());
        println!("job {job} ran with the lock released");
    }
}

// expect-stdout:
// job 1 ran while still holding the receiver lock
// job 2 ran with the lock released
