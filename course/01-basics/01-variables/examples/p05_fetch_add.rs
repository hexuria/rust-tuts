// Primer: Before the exercises
use std::sync::atomic::{AtomicU32, Ordering};

static HITS: AtomicU32 = AtomicU32::new(0);

fn main() {
    let before = HITS.fetch_add(1, Ordering::Relaxed);   // returns the OLD value
    let after = HITS.load(Ordering::Relaxed);
    println!("{before} {after}");                        // 0 1
    println!("{}", 6u32.is_multiple_of(3));              // true
}

// expect-stdout:
// 0 1
// true
