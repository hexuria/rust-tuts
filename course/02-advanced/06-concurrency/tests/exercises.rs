use advanced_06_concurrency::exercises::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::time::{Duration, Instant};

// Exercise 1

#[test]
fn ex1_sums_large_range() {
    assert_eq!(parallel_sum(1_000_000, 4), 500_000_500_000);
}

#[test]
fn ex1_uneven_split() {
    assert_eq!(parallel_sum(10, 3), 55);
    assert_eq!(parallel_sum(7, 2), 28);
}

#[test]
fn ex1_more_workers_than_numbers() {
    assert_eq!(parallel_sum(5, 8), 15);
    assert_eq!(parallel_sum(1, 4), 1);
}

#[test]
fn ex1_single_worker_and_zero() {
    assert_eq!(parallel_sum(100, 1), 5050);
    assert_eq!(parallel_sum(0, 3), 0);
}

#[test]
#[should_panic]
fn ex1_zero_workers_panics() {
    parallel_sum(10, 0);
}

// Exercise 2

#[test]
fn ex2_counts_lowercased_words() {
    let text = ["the cat sat", "The dog sat", "a cat and a dog", "THE END"];
    let counts = word_count(&text, 3);
    assert_eq!(counts["the"], 3);
    assert_eq!(counts["cat"], 2);
    assert_eq!(counts["sat"], 2);
    assert_eq!(counts["a"], 2);
    assert_eq!(counts["end"], 1);
    assert_eq!(counts.values().sum::<usize>(), 13);
    assert_eq!(counts.len(), 7);
}

#[test]
fn ex2_same_result_for_any_worker_count() {
    let text = ["x y z", "  x  ", "Y\tz", "", "z"];
    let one = word_count(&text, 1);
    for workers in 2..=8 {
        assert_eq!(word_count(&text, workers), one, "workers = {workers}");
    }
    assert_eq!(one["z"], 3);
}

#[test]
fn ex2_empty_input() {
    assert!(word_count(&[], 4).is_empty());
    assert!(word_count(&["", "   "], 2).is_empty());
}

// Exercise 3

#[test]
fn ex3_squares_in_order_and_rejects() {
    let (squares, rejected) = run_pipeline(vec!["1", " 2", "x", "3", "", "10"]);
    assert_eq!(squares, [1, 4, 9, 100]);
    assert_eq!(rejected, 2);
}

#[test]
fn ex3_empty_input_terminates() {
    let (squares, rejected) = run_pipeline(vec![]);
    assert!(squares.is_empty());
    assert_eq!(rejected, 0);
}

#[test]
fn ex3_negative_and_overflow_are_rejected() {
    let (squares, rejected) = run_pipeline(vec!["-4", "4294967295", "4294967296", "0"]);
    assert_eq!(squares, [18446744065119617025, 0]);
    assert_eq!(rejected, 2);
}

// Exercise 4

#[test]
fn ex4_drop_waits_for_all_jobs() {
    let done = Arc::new(AtomicUsize::new(0));
    let (tx, rx) = mpsc::channel();
    {
        let pool = ThreadPool::new(4);
        for i in 0..20u64 {
            let done = Arc::clone(&done);
            let tx = tx.clone();
            pool.execute(move || {
                std::thread::sleep(Duration::from_millis(2));
                tx.send(i * i).unwrap();
                done.fetch_add(1, Ordering::SeqCst);
            });
        }
    } // dropping the pool must wait for every queued job
    drop(tx);
    assert_eq!(done.load(Ordering::SeqCst), 20);
    let total: u64 = rx.iter().sum();
    assert_eq!(total, (0..20).map(|i| i * i).sum());
}

#[test]
fn ex4_jobs_run_in_parallel() {
    // Four jobs that each wait until all four have started. With four workers
    // that run jobs concurrently this finishes at once; a pool that runs one
    // job at a time makes every job time out.
    let state = Arc::new((Mutex::new(0usize), Condvar::new()));
    let all_met = Arc::new(AtomicUsize::new(0));
    {
        let pool = ThreadPool::new(4);
        for _ in 0..4 {
            let state = Arc::clone(&state);
            let all_met = Arc::clone(&all_met);
            pool.execute(move || {
                let (lock, cvar) = &*state;
                let mut started = lock.lock().unwrap();
                *started += 1;
                cvar.notify_all();
                let (started, res) = cvar
                    .wait_timeout_while(started, Duration::from_secs(2), |n| *n < 4)
                    .unwrap();
                if !res.timed_out() && *started == 4 {
                    all_met.fetch_add(1, Ordering::SeqCst);
                }
            });
        }
    }
    assert_eq!(
        all_met.load(Ordering::SeqCst),
        4,
        "jobs did not run concurrently"
    );
}

#[test]
fn ex4_single_worker_runs_jobs_in_order() {
    let log = Arc::new(Mutex::new(Vec::new()));
    {
        let pool = ThreadPool::new(1);
        for i in 0..5 {
            let log = Arc::clone(&log);
            pool.execute(move || log.lock().unwrap().push(i));
        }
    }
    assert_eq!(*log.lock().unwrap(), [0, 1, 2, 3, 4]);
}

#[test]
fn ex4_drop_of_idle_pool_returns() {
    let start = Instant::now();
    drop(ThreadPool::new(3));
    assert!(start.elapsed() < Duration::from_secs(5));
}

#[test]
#[should_panic]
fn ex4_zero_size_panics() {
    let _ = ThreadPool::new(0);
}
