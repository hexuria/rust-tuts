//! Exercises for the concurrency lesson (Section 9 of `README.md`).
//!
//! Replace each `todo!()` with your solution, then run
//! `cargo test -p advanced-06-concurrency`.
//! Reference solutions: `src/solutions.rs`
//! (`cargo test -p advanced-06-concurrency --features solutions`).

use std::collections::HashMap;

/// Exercise 1 (Level 1): partial sums with `thread::spawn`.
///
/// Sum `1..=n` by splitting the range into `workers` pieces, summing each
/// piece on its own `thread::spawn` thread, and adding the joined results.
/// Must also work when `workers > n` (some pieces are empty) and when `n == 0`.
///
/// # Panics
/// Panics if `workers == 0`.
pub fn parallel_sum(n: u64, workers: u64) -> u64 {
    let _ = (n, workers);
    todo!("Exercise 1: split 1..=n into `workers` ranges and sum them on spawned threads")
}

/// Exercise 2 (Level 2): parallel word count with scoped threads.
///
/// Count words (split on whitespace, lowercased) across all `lines`.
/// Use `thread::scope` so the threads can borrow `lines`, give each thread
/// its own `HashMap`, and merge the maps on the calling thread. No `Mutex`.
/// An empty `lines` gives an empty map.
///
/// # Panics
/// Panics if `workers == 0`.
pub fn word_count(lines: &[&str], workers: usize) -> HashMap<String, usize> {
    let _ = (lines, workers);
    todo!("Exercise 2: chunk `lines`, count per thread, merge after join")
}

/// Exercise 3 (Level 3): a two-stage pipeline with clean shutdown.
///
/// Three stages connected by two channels: a producer thread sends each input
/// string, a parser thread turns every string that parses as `u64` (after
/// trimming) into its square and counts the rest as rejected, and the calling
/// thread collects the squares. A number whose square overflows `u64` also
/// counts as rejected. Returns `(squares, rejected)` with the squares in input
/// order. The pipeline must stop on its own, without a special stop message.
pub fn run_pipeline(inputs: Vec<&'static str>) -> (Vec<u64>, usize) {
    let _ = inputs;
    todo!("Exercise 3: producer -> parser -> collector, shutdown by dropping senders")
}

/// Exercise 4 (Level 4): a tiny thread pool with graceful `Drop`.
///
/// `ThreadPool::new(size)` starts `size` worker threads (panics if `size == 0`).
/// `execute(f)` sends the job, boxed as `Box<dyn FnOnce() + Send + 'static>`,
/// over one channel whose receiver the workers share as
/// `Arc<Mutex<Receiver<Job>>>`. Jobs must be able to run in parallel.
/// Dropping the pool must let every queued job finish and join every worker.
///
/// Change the fields as you need (and add an `impl Drop for ThreadPool`).
pub struct ThreadPool {
    _todo: (),
}

impl ThreadPool {
    /// Start a pool with `size` workers. Panics if `size == 0`.
    pub fn new(size: usize) -> ThreadPool {
        let _ = size;
        todo!("Exercise 4: create the channel and spawn the workers")
    }

    /// Queue `f` to run on one of the workers.
    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let _ = f;
        todo!("Exercise 4: box the job and send it")
    }
}
