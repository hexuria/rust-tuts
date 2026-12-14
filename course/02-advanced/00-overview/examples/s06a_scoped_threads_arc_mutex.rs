// Overview section 6: Fearless concurrency

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let data: Vec<u64> = (1..=1000).collect();

    // Scoped threads may borrow `data`: they are joined before the scope ends.
    let total: u64 = thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(250)
            .map(|chunk| s.spawn(move || chunk.iter().sum::<u64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    });
    println!("{total}"); // 500500

    // Shared mutable state across 'static threads: Arc + Mutex.
    let hits = Arc::new(Mutex::new(0));
    let workers: Vec<_> = (0..4)
        .map(|_| {
            let hits = Arc::clone(&hits);
            thread::spawn(move || *hits.lock().unwrap() += 1)
        })
        .collect();
    for w in workers { w.join().unwrap(); }
    println!("{}", *hits.lock().unwrap()); // 4
}

// expect-stdout:
// 500500
// 4
