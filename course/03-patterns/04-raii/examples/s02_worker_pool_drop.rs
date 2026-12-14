// Lesson section 2: Drop order, precisely

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

struct Pool {
    jobs: Option<Sender<usize>>,
    workers: Vec<JoinHandle<()>>,
}

impl Pool {
    fn new(n: usize, total: Arc<AtomicUsize>) -> Pool {
        let (tx, rx) = channel::<usize>();
        let rx: Arc<Mutex<Receiver<usize>>> = Arc::new(Mutex::new(rx));
        let workers = (0..n)
            .map(|_| {
                let rx = Arc::clone(&rx);
                let total = Arc::clone(&total);
                thread::spawn(move || loop {
                    // The guard is a temporary: unlocked at the end of this statement.
                    let job = rx.lock().unwrap().recv();
                    match job {
                        Ok(x) => {
                            total.fetch_add(x, Ordering::SeqCst);
                        }
                        Err(_) => break, // all senders gone
                    }
                })
            })
            .collect();
        Pool { jobs: Some(tx), workers }
    }

    fn submit(&self, x: usize) {
        self.jobs.as_ref().unwrap().send(x).unwrap();
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        drop(self.jobs.take()); // 1. close the channel
        for w in self.workers.drain(..) {
            w.join().unwrap(); // 2. wait for workers to drain it
        }
    }
}

fn main() {
    let total = Arc::new(AtomicUsize::new(0));
    {
        let pool = Pool::new(3, Arc::clone(&total));
        for x in 1..=100 {
            pool.submit(x);
        }
    } // Pool::drop runs here and blocks until all jobs are done
    println!("{}", total.load(Ordering::SeqCst)); // 5050
}

// expect-stdout:
// 5050
