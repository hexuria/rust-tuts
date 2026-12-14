//! Reference solutions for the concurrency lesson exercises.

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

/// Exercise 1: partial sums with `thread::spawn`.
pub fn parallel_sum(n: u64, workers: u64) -> u64 {
    assert!(workers > 0, "workers must be at least 1");
    let chunk = n.div_ceil(workers);
    let handles: Vec<_> = (0..workers)
        .map(|w| {
            let start = w * chunk + 1;
            let end = ((w + 1) * chunk).min(n);
            // Each closure captures two u64 by value: Send + 'static.
            thread::spawn(move || (start..=end).sum::<u64>())
        })
        .collect();
    handles.into_iter().map(|h| h.join().unwrap()).sum()
}

/// Exercise 2: parallel word count with scoped threads.
pub fn word_count(lines: &[&str], workers: usize) -> HashMap<String, usize> {
    assert!(workers > 0, "workers must be at least 1");
    let chunk = lines.len().div_ceil(workers).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = lines
            .chunks(chunk)
            .map(|part| {
                s.spawn(move || {
                    let mut local = HashMap::new();
                    for line in part {
                        for w in line.split_whitespace() {
                            *local.entry(w.to_lowercase()).or_insert(0) += 1;
                        }
                    }
                    local
                })
            })
            .collect();

        let mut total = HashMap::new();
        for h in handles {
            for (w, c) in h.join().unwrap() {
                *total.entry(w).or_insert(0) += c;
            }
        }
        total
    })
}

/// Exercise 3: a two-stage pipeline with clean shutdown.
pub fn run_pipeline(inputs: Vec<&'static str>) -> (Vec<u64>, usize) {
    let (raw_tx, raw_rx) = mpsc::channel::<&str>();
    let (num_tx, num_rx) = mpsc::channel::<u64>();

    let producer = thread::spawn(move || {
        for s in inputs {
            raw_tx.send(s).unwrap();
        }
        // raw_tx dropped here: the parser's loop will end
    });

    let parser = thread::spawn(move || {
        let mut rejected = 0;
        for s in raw_rx {
            match s.trim().parse::<u64>().ok().and_then(|n| n.checked_mul(n)) {
                Some(sq) => num_tx.send(sq).unwrap(),
                None => rejected += 1,
            }
        }
        rejected
        // num_tx dropped here: the collector's loop will end
    });

    let squares: Vec<u64> = num_rx.iter().collect();
    producer.join().unwrap();
    let rejected = parser.join().unwrap();
    (squares, rejected)
}

type Job = Box<dyn FnOnce() + Send + 'static>;

/// Exercise 4: a tiny thread pool with graceful `Drop`.
pub struct ThreadPool {
    workers: Vec<JoinHandle<()>>,
    sender: Option<Sender<Job>>,
}

impl ThreadPool {
    /// Start a pool with `size` workers. Panics if `size == 0`.
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0, "a pool needs at least one worker");
        let (sender, receiver) = mpsc::channel::<Job>();
        let receiver: Arc<Mutex<Receiver<Job>>> = Arc::new(Mutex::new(receiver));
        let workers = (0..size)
            .map(|id| {
                let receiver = Arc::clone(&receiver);
                thread::Builder::new()
                    .name(format!("pool-{id}"))
                    .spawn(move || {
                        loop {
                            // The guard is a temporary: it is dropped at the end of
                            // this statement, before the job runs.
                            let msg = receiver.lock().unwrap().recv();
                            match msg {
                                Ok(job) => job(),
                                Err(_) => break, // sender dropped: shut down
                            }
                        }
                    })
                    .unwrap()
            })
            .collect();
        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }

    /// Queue `f` to run on one of the workers.
    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.sender.as_ref().unwrap().send(Box::new(f)).unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take()); // close the channel first
        for w in self.workers.drain(..) {
            w.join().unwrap();
        }
    }
}
