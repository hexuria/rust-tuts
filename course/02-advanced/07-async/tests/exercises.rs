//! Tests for the async lesson exercises.
//!
//! `cargo test -p advanced-07-async` runs them against your `src/exercises.rs`;
//! `cargo test -p advanced-07-async --features solutions` against the reference.

use advanced_07_async::exercises::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn assert_send<T: Send>(_: &T) {}

// Exercise 1

#[tokio::test]
async fn ex1_load_all_returns_the_three_results_in_order() {
    let (a, b, c) = load_all().await;
    assert_eq!(a, "user loaded");
    assert_eq!(b, "posts loaded");
    assert_eq!(c, "prefs loaded");
}

#[tokio::test]
async fn ex1_load_all_runs_the_loads_concurrently() {
    let t = Instant::now();
    let _ = load_all().await;
    let ms = t.elapsed().as_millis();
    assert!(
        ms >= 200,
        "took {ms} ms: the 200 ms load cannot finish sooner"
    );
    assert!(
        ms < 300,
        "took {ms} ms: the loads still run one after another"
    );
}

// Exercise 2

#[test]
fn ex2_countdown_from_three() {
    let (ticks, polls) = block_on(Countdown::new(3));
    assert_eq!(ticks, [3, 2, 1]);
    assert_eq!(polls, 4);
}

#[test]
fn ex2_countdown_from_zero_is_ready_on_the_first_poll() {
    let (ticks, polls) = block_on(Countdown::new(0));
    assert!(ticks.is_empty());
    assert_eq!(polls, 1);
}

#[test]
fn ex2_countdown_composes_inside_an_async_block() {
    let total = block_on(async {
        let (a, _) = Countdown::new(2).await;
        let (b, _) = Countdown::new(1).await;
        a.len() + b.len()
    });
    assert_eq!(total, 3);
}

#[tokio::test]
async fn ex2_countdown_also_runs_on_tokio() {
    let (ticks, polls) = Countdown::new(5).await;
    assert_eq!(ticks, [5, 4, 3, 2, 1]);
    assert_eq!(polls, 6);
}

// Exercise 3

#[tokio::test]
async fn ex3_record_counts_hits_from_spawned_tasks() {
    let hits = Arc::new(Mutex::new(HashMap::new()));
    let mut handles = Vec::new();
    for w in ["a", "b", "a", "a"] {
        // tokio::spawn only accepts the future if it is Send.
        handles.push(tokio::spawn(record(Arc::clone(&hits), w.to_string())));
    }
    for h in handles {
        h.await.unwrap();
    }
    let map = hits.lock().unwrap();
    assert_eq!(map["a"], 3);
    assert_eq!(map["b"], 1);
    assert_eq!(map.len(), 2);
}

#[tokio::test]
async fn ex3_record_future_is_send() {
    let hits = Arc::new(Mutex::new(HashMap::new()));
    let fut = record(Arc::clone(&hits), "x".to_string());
    assert_send(&fut);
    fut.await;
    assert_eq!(hits.lock().unwrap()["x"], 1);
}

// Exercise 4

#[tokio::test]
async fn ex4_succeeds_on_the_third_attempt() {
    let mut calls = 0;
    let r: Result<&str, RetryError<String>> = retry(5, Duration::from_millis(100), async |n| {
        calls += 1;
        if n < 3 {
            Err(format!("attempt {n} failed"))
        } else {
            Ok("ok")
        }
    })
    .await;
    assert_eq!(r, Ok("ok"));
    assert_eq!(calls, 3);
}

#[tokio::test]
async fn ex4_first_success_stops_retrying() {
    let mut seen = Vec::new();
    let r: Result<u32, RetryError<()>> = retry(4, Duration::from_millis(100), async |n| {
        seen.push(n);
        Ok(n * 10)
    })
    .await;
    assert_eq!(r, Ok(10));
    assert_eq!(seen, [1]);
}

#[tokio::test]
async fn ex4_always_too_slow_times_out() {
    let mut calls = 0;
    let r: Result<(), RetryError<()>> = retry(3, Duration::from_millis(20), async |_| {
        calls += 1;
        tokio::time::sleep(Duration::from_millis(200)).await;
        Ok(())
    })
    .await;
    assert_eq!(r, Err(RetryError::TimedOut));
    assert_eq!(calls, 3);
}

#[tokio::test]
async fn ex4_always_fails_returns_the_last_error() {
    let r: Result<(), RetryError<u32>> =
        retry(2, Duration::from_millis(50), async |n| Err(n)).await;
    assert_eq!(r, Err(RetryError::Failed(2)));
}

#[tokio::test]
async fn ex4_last_outcome_wins_failure_then_timeout() {
    let r: Result<(), RetryError<&str>> = retry(2, Duration::from_millis(20), async |n| {
        if n == 1 {
            Err("boom")
        } else {
            tokio::time::sleep(Duration::from_millis(200)).await;
            Ok(())
        }
    })
    .await;
    assert_eq!(r, Err(RetryError::TimedOut));
}

#[tokio::test]
async fn ex4_timed_out_attempt_is_cancelled() {
    let finished = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&finished);
    let r: Result<(), RetryError<()>> = retry(1, Duration::from_millis(20), async |_| {
        tokio::time::sleep(Duration::from_millis(60)).await;
        flag.store(true, Ordering::SeqCst); // never reached: the future is dropped
        Ok(())
    })
    .await;
    assert_eq!(r, Err(RetryError::TimedOut));
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(!finished.load(Ordering::SeqCst));
}
