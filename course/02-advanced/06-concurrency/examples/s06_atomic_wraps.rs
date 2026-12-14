// Lesson section 6: Relaxed: atomicity and nothing more (integer atomics wrap)

use std::sync::atomic::{AtomicU8, Ordering};
fn main() {
    let a = AtomicU8::new(255);
    assert_eq!(a.fetch_add(1, Ordering::Relaxed), 255); // returns the old value
    assert_eq!(a.load(Ordering::Relaxed), 0); // wrapped, no panic even in debug
    println!("ok");
}

// expect-stdout:
// ok
