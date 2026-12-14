// Primer: Before the exercises
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn assert_send_sync<T: Send + Sync>() {} // compiles only if T qualifies

fn main() {
    assert_send_sync::<Vec<u64>>();
    let prices = vec![100_u64, 250, 400];
    let calls = AtomicUsize::new(0);
    let counter = &calls; // a reference, so `move` copies it into each thread
    let doubled: Vec<u64> = thread::scope(|s| {
        let handles: Vec<_> = prices
            .iter()
            .map(|p| {
                s.spawn(move || {
                    counter.fetch_add(1, Ordering::SeqCst);
                    p * 2
                })
            })
            .collect(); // start every thread first...
        handles.into_iter().map(|h| h.join().unwrap()).collect() // ...then wait for each
    });
    println!("{doubled:?}"); // [200, 500, 800]
    println!("{}", calls.load(Ordering::SeqCst)); // 3
}

// expect-stdout:
// [200, 500, 800]
// 3
