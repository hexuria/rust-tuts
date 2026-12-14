// Lesson section 5: Sharing a receiver (measuring how many jobs run at once)
// Four workers, eight 20 ms jobs. The `while let` worker keeps the receiver lock
// while the job runs, so at most one job runs at a time. The separate-`let`
// worker releases it first. Its maximum depends on timing (it reached 4 in our runs).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

type Job = Box<dyn FnOnce() + Send + 'static>;

fn worker_while_let(rx: Arc<Mutex<Receiver<Job>>>) {
    while let Ok(job) = rx.lock().unwrap().recv() {
        job();
    }
}

fn worker_separate_let(rx: Arc<Mutex<Receiver<Job>>>) {
    loop {
        let msg = rx.lock().unwrap().recv(); // guard dropped at the `;`
        match msg {
            Ok(job) => job(),
            Err(_) => break,
        }
    }
}

fn max_concurrency(worker: fn(Arc<Mutex<Receiver<Job>>>)) -> usize {
    let running = Arc::new(AtomicUsize::new(0));
    let max = Arc::new(AtomicUsize::new(0));
    let (tx, rx) = mpsc::channel::<Job>();
    let rx = Arc::new(Mutex::new(rx));
    let workers: Vec<_> = (0..4)
        .map(|_| {
            let rx = Arc::clone(&rx);
            thread::spawn(move || worker(rx))
        })
        .collect();
    for _ in 0..8 {
        let (running, max) = (Arc::clone(&running), Arc::clone(&max));
        tx.send(Box::new(move || {
            let now = running.fetch_add(1, Ordering::SeqCst) + 1;
            max.fetch_max(now, Ordering::SeqCst);
            thread::sleep(Duration::from_millis(20));
            running.fetch_sub(1, Ordering::SeqCst);
        }))
        .unwrap();
    }
    drop(tx);
    for w in workers {
        w.join().unwrap();
    }
    max.load(Ordering::SeqCst)
}

fn main() {
    let a = max_concurrency(worker_while_let);
    let b = max_concurrency(worker_separate_let);
    println!("while let: at most {a} job(s) at once");
    println!("separate let: at most {b} job(s) at once");
    assert_eq!(a, 1);
}
