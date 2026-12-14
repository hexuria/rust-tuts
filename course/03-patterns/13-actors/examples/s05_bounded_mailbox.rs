// Lesson section 5: Backpressure with bounded mailboxes

use std::sync::mpsc::{self, SyncSender, TrySendError};
use std::thread::{self, JoinHandle};

pub struct Busy(pub u32); // the job comes back to the caller

pub struct Worker {
    tx: SyncSender<u32>,
    gate: SyncSender<()>,
    thread: JoinHandle<Vec<u32>>,
}

impl Worker {
    /// A worker with a mailbox of `capacity` jobs. It waits for `start`
    /// so that this example can fill the mailbox deterministically.
    pub fn spawn(capacity: usize) -> Worker {
        let (tx, rx) = mpsc::sync_channel(capacity);
        let (gate, gate_rx) = mpsc::sync_channel(1);
        let thread = thread::spawn(move || {
            let _ = gate_rx.recv();
            rx.iter().map(|job: u32| job * 10).collect()
        });
        Worker { tx, gate, thread }
    }

    /// Never blocks: either the job is queued or it comes back as Busy.
    pub fn try_submit(&self, job: u32) -> Result<(), Busy> {
        match self.tx.try_send(job) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(job)) => Err(Busy(job)),
            Err(TrySendError::Disconnected(job)) => panic!("worker died with job {job} unsent"),
        }
    }

    /// Blocks while the mailbox is full: the caller slows to the worker's pace.
    pub fn submit(&self, job: u32) {
        self.tx.send(job).expect("worker died");
    }

    pub fn start(&self) {
        let _ = self.gate.try_send(());
    }

    pub fn finish(self) -> Vec<u32> {
        drop(self.tx);
        drop(self.gate);
        self.thread.join().unwrap()
    }
}

fn main() {
    let worker = Worker::spawn(2);
    for job in 1..=3 {
        match worker.try_submit(job) {
            Ok(()) => println!("job {job}: queued"),
            Err(Busy(job)) => println!("job {job}: mailbox full, try later"),
        }
    }
    worker.start();
    worker.submit(3); // may wait until the worker makes room
    println!("{:?}", worker.finish());
}

// expect-stdout:
// job 1: queued
// job 2: queued
// job 3: mailbox full, try later
// [10, 20, 30]
