// Overview section 6: Fearless concurrency (exercise solution)

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
fn main() {
    let count = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| for _ in 0..1000 { count.fetch_add(1, Ordering::Relaxed); });
        }
    });
    assert_eq!(count.load(Ordering::Relaxed), 4000);
    println!("ok");
}

// expect-stdout:
// ok
