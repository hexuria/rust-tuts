// Lesson section 6: compare_exchange loops (load then store loses updates; output varies)

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let n = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..10_000 {
                    // load, then store: two atomic steps, not one
                    let v = n.load(Ordering::SeqCst);
                    n.store(v + 1, Ordering::SeqCst);
                }
            });
        }
    });
    let v = n.load(Ordering::SeqCst);
    println!("{v} (at most 80000)");
    assert!(v <= 80_000);
}
