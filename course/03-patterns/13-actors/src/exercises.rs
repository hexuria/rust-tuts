//! Exercises for the Actors and message passing lesson (README section 9).
//!
//! Replace each `todo!()` and run `cargo test -p patterns-13-actors`.
//! Reference solutions: `src/solutions.rs`
//! (`cargo test -p patterns-13-actors --features solutions`).
#![allow(unused_variables, unused_mut, unused_imports, dead_code)]

/// Exercise 1 [Level 1]: a counter actor behind a cloneable handle.
///
/// `Counter::spawn` starts a thread that owns a `u64` count. `incr` and `add`
/// are tells (queue a message, return at once); `get` is an ask (send a reply
/// channel inside the message, wait for the answer). Clones share one actor.
/// The suggested `Msg` enum and the `tx` field are a starting point; change them freely.
pub mod ex1_counter {
    use std::sync::mpsc::{self, Sender};
    use std::thread;

    enum Msg {
        Incr,
        Add(u64),
        Get(Sender<u64>),
    }

    #[derive(Clone)]
    pub struct Counter {
        tx: Sender<Msg>,
    }

    impl Counter {
        pub fn spawn() -> Counter {
            todo!()
        }

        pub fn incr(&self) {
            todo!()
        }

        pub fn add(&self, n: u64) {
            todo!()
        }

        pub fn get(&self) -> u64 {
            todo!()
        }
    }
}

/// Exercise 2 [Level 2]: a key-value store actor with an explicit shutdown.
///
/// `spawn` returns a cloneable handle and the actor's `JoinHandle`. `set` is a
/// tell; `get` and `remove` are asks (`remove` returns the old value).
/// `shutdown` ends the actor even while other handles exist, and joining the
/// thread returns the final map. Once the actor has stopped, every method
/// returns `Err(Gone)`.
pub mod ex2_kv {
    use std::collections::HashMap;
    use std::sync::mpsc::{self, Sender, SyncSender};
    use std::thread::{self, JoinHandle};

    /// The actor has stopped; the request was not handled.
    #[derive(Debug, PartialEq)]
    pub struct Gone;

    enum Msg {
        Set(String, String),
        Get(String, SyncSender<Option<String>>),
        Remove(String, SyncSender<Option<String>>),
        Shutdown,
    }

    #[derive(Clone)]
    pub struct KvHandle {
        tx: Sender<Msg>,
    }

    pub fn spawn() -> (KvHandle, JoinHandle<HashMap<String, String>>) {
        todo!()
    }

    impl KvHandle {
        pub fn set(&self, key: &str, value: &str) -> Result<(), Gone> {
            todo!()
        }

        pub fn get(&self, key: &str) -> Result<Option<String>, Gone> {
            todo!()
        }

        pub fn remove(&self, key: &str) -> Result<Option<String>, Gone> {
            todo!()
        }

        pub fn shutdown(&self) -> Result<(), Gone> {
            todo!()
        }
    }
}

/// Exercise 3 [Level 3]: a bounded work queue that rejects jobs when full.
///
/// `WorkQueue::paused(capacity)` starts a worker thread that waits until
/// `start` is called (or the queue is finished) before it reads its mailbox,
/// a `sync_channel(capacity)`. `submit` never blocks: it returns a `Ticket`
/// (a one-shot reply for that job) or `Err(Full(job))` when the mailbox is
/// full. The worker answers each job with its square. `finish` closes the
/// mailbox, lets the worker drain it, and returns how many jobs it processed.
pub mod ex3_queue {
    use std::sync::mpsc::{self, Receiver, Sender, SyncSender, TrySendError};
    use std::thread::{self, JoinHandle};

    /// The mailbox was full; the job comes back.
    #[derive(Debug, PartialEq)]
    pub struct Full(pub u64);

    /// The one-shot reply for one submitted job.
    pub struct Ticket {
        rx: Receiver<u64>,
    }

    impl Ticket {
        /// Waits for the job's result (its square). `None` if the worker died.
        pub fn wait(self) -> Option<u64> {
            todo!()
        }
    }

    pub struct WorkQueue {
        tx: SyncSender<(u64, SyncSender<u64>)>,
        gate: Sender<()>,
        worker: JoinHandle<usize>,
    }

    impl WorkQueue {
        pub fn paused(capacity: usize) -> WorkQueue {
            todo!()
        }

        pub fn submit(&self, job: u64) -> Result<Ticket, Full> {
            todo!()
        }

        pub fn start(&self) {
            todo!()
        }

        pub fn finish(self) -> usize {
            todo!()
        }
    }
}

/// Exercise 4 [Level 4]: a supervisor that restarts a crashing worker.
///
/// `supervise` runs `worker` (given, do not change it) on its own thread over
/// the jobs. When the worker panics on a job, the supervisor records that job
/// in `skipped`, and if it still has restarts left it starts a fresh worker
/// on the jobs after the bad one. After `max_restarts` restarts, the next
/// crash ends the run with `gave_up = true` (the remaining jobs are not run).
/// `results` holds the successful results in job order.
pub mod ex4_supervisor {
    use std::collections::VecDeque;
    use std::sync::mpsc::{self, Receiver, Sender};
    use std::thread;

    #[derive(Debug, PartialEq)]
    pub struct Report {
        /// Results of the jobs that succeeded, in job order.
        pub results: Vec<i64>,
        /// How many times a crashed worker was replaced.
        pub restarts: usize,
        /// True if the last crash happened with no restarts left.
        pub gave_up: bool,
        /// The jobs that crashed a worker, in order.
        pub skipped: Vec<i64>,
    }

    /// The worker (given): doubles each job and sends the result back.
    /// It panics on a negative job.
    pub fn worker(jobs: Receiver<i64>, results: Sender<i64>) {
        for job in jobs {
            assert!(job >= 0, "negative job {job}");
            results.send(job * 2).unwrap();
        }
    }

    pub fn supervise(jobs: Vec<i64>, max_restarts: usize) -> Report {
        todo!()
    }
}
