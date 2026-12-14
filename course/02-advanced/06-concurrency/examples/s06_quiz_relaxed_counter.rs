// Lesson section 6: Relaxed: atomicity and nothing more (quiz)

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

static HITS: AtomicUsize = AtomicUsize::new(0);

fn main() {
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..10_000 {
                    HITS.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    let n = HITS.load(Ordering::Relaxed);
    println!("{n}");
    assert_eq!(n, 80_000);
}

// expect-stdout:
// 80000
