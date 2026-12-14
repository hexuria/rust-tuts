//! Reference solutions for the Actors and message passing lesson (README section 9).
//!
//! Same public API as `src/exercises.rs`; run the tests against these with
//! `cargo test -p patterns-13-actors --features solutions`.

/// Exercise 1 [Level 1]: a counter actor behind a cloneable handle.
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
            let (tx, rx) = mpsc::channel();
            thread::spawn(move || {
                let mut count = 0u64;
                for msg in rx {
                    match msg {
                        Msg::Incr => count += 1,
                        Msg::Add(n) => count += n,
                        Msg::Get(reply) => {
                            let _ = reply.send(count);
                        }
                    }
                }
            });
            Counter { tx }
        }

        pub fn incr(&self) {
            self.tx.send(Msg::Incr).expect("counter actor stopped");
        }

        pub fn add(&self, n: u64) {
            self.tx.send(Msg::Add(n)).expect("counter actor stopped");
        }

        pub fn get(&self) -> u64 {
            let (reply_tx, reply_rx) = mpsc::channel();
            self.tx
                .send(Msg::Get(reply_tx))
                .expect("counter actor stopped");
            reply_rx.recv().expect("counter actor stopped")
        }
    }
}

/// Exercise 2 [Level 2]: a key-value store actor with an explicit shutdown.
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
        let (tx, rx) = mpsc::channel();
        let worker = thread::spawn(move || {
            let mut map = HashMap::new();
            for msg in rx {
                match msg {
                    Msg::Set(k, v) => {
                        map.insert(k, v);
                    }
                    Msg::Get(k, reply) => {
                        let _ = reply.send(map.get(&k).cloned());
                    }
                    Msg::Remove(k, reply) => {
                        let _ = reply.send(map.remove(&k));
                    }
                    Msg::Shutdown => break,
                }
            }
            map
        });
        (KvHandle { tx }, worker)
    }

    impl KvHandle {
        fn ask(
            &self,
            make: impl FnOnce(SyncSender<Option<String>>) -> Msg,
        ) -> Result<Option<String>, Gone> {
            let (reply_tx, reply_rx) = mpsc::sync_channel(1);
            self.tx.send(make(reply_tx)).map_err(|_| Gone)?;
            reply_rx.recv().map_err(|_| Gone)
        }

        pub fn set(&self, key: &str, value: &str) -> Result<(), Gone> {
            self.tx
                .send(Msg::Set(key.to_string(), value.to_string()))
                .map_err(|_| Gone)
        }

        pub fn get(&self, key: &str) -> Result<Option<String>, Gone> {
            self.ask(|reply| Msg::Get(key.to_string(), reply))
        }

        pub fn remove(&self, key: &str) -> Result<Option<String>, Gone> {
            self.ask(|reply| Msg::Remove(key.to_string(), reply))
        }

        pub fn shutdown(&self) -> Result<(), Gone> {
            self.tx.send(Msg::Shutdown).map_err(|_| Gone)
        }
    }
}

/// Exercise 3 [Level 3]: a bounded work queue that rejects jobs when full.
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
            self.rx.recv().ok()
        }
    }

    pub struct WorkQueue {
        tx: SyncSender<(u64, SyncSender<u64>)>,
        gate: Sender<()>,
        worker: JoinHandle<usize>,
    }

    impl WorkQueue {
        pub fn paused(capacity: usize) -> WorkQueue {
            let (tx, rx) = mpsc::sync_channel::<(u64, SyncSender<u64>)>(capacity);
            let (gate, gate_rx) = mpsc::channel::<()>();
            let worker = thread::spawn(move || {
                let _ = gate_rx.recv(); // wait for start (or for the queue to be finished)
                let mut done = 0;
                for (job, reply) in rx {
                    let _ = reply.send(job * job);
                    done += 1;
                }
                done
            });
            WorkQueue { tx, gate, worker }
        }

        pub fn submit(&self, job: u64) -> Result<Ticket, Full> {
            let (reply_tx, reply_rx) = mpsc::sync_channel(1);
            match self.tx.try_send((job, reply_tx)) {
                Ok(()) => Ok(Ticket { rx: reply_rx }),
                Err(TrySendError::Full((job, _))) => Err(Full(job)),
                Err(TrySendError::Disconnected((job, _))) => {
                    panic!("worker died before job {job}")
                }
            }
        }

        pub fn start(&self) {
            let _ = self.gate.send(());
        }

        pub fn finish(self) -> usize {
            drop(self.gate);
            drop(self.tx);
            self.worker.join().expect("worker panicked")
        }
    }
}

/// Exercise 4 [Level 4]: a supervisor that restarts a crashing worker.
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
        let mut queue: VecDeque<i64> = jobs.into();
        let mut report = Report {
            results: Vec::new(),
            restarts: 0,
            gave_up: false,
            skipped: Vec::new(),
        };
        loop {
            let (job_tx, job_rx) = mpsc::channel();
            let (result_tx, result_rx) = mpsc::channel();
            for &job in &queue {
                job_tx.send(job).unwrap();
            }
            drop(job_tx); // the worker stops when the jobs run out
            let outcome = thread::spawn(move || worker(job_rx, result_tx)).join();

            // Every result sent before the crash is already in the channel.
            for result in result_rx.try_iter() {
                report.results.push(result);
                queue.pop_front();
            }
            match outcome {
                Ok(()) => return report,
                Err(_) => {
                    let poison = queue.pop_front().expect("a crash means a job was taken");
                    report.skipped.push(poison);
                    if report.restarts == max_restarts {
                        report.gave_up = true;
                        return report;
                    }
                    report.restarts += 1;
                }
            }
        }
    }
}
