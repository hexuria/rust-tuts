// Primer: Before the exercises

use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// Reserve `n` consecutive ids below `limit`, or None if they do not fit.
fn reserve(n: usize, limit: usize) -> Option<usize> {
    let mut current = NEXT_ID.load(Relaxed);
    loop {
        let end = current.checked_add(n).filter(|&end| end <= limit)?;
        match NEXT_ID.compare_exchange_weak(current, end, Relaxed, Relaxed) {
            Ok(_) => return Some(current),     // nobody moved NEXT_ID: the range is ours
            Err(actual) => current = actual, // someone did (or a spurious failure): retry
        }
    }
}

fn main() {
    println!("{:?}", reserve(4, 10)); // Some(0)
    println!("{:?}", reserve(4, 10)); // Some(4)
    println!("{:?}", reserve(4, 10)); // None
    println!("{}", NEXT_ID.load(Relaxed)); // 8
}

// expect-stdout:
// Some(0)
// Some(4)
// None
// 8
