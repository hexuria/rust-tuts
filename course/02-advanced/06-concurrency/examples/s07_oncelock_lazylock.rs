// Lesson section 7: OnceLock and LazyLock: one-time initialization

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, OnceLock};
use std::thread;

static INIT_CALLS: AtomicUsize = AtomicUsize::new(0);
static CONFIG: OnceLock<HashMap<&'static str, u32>> = OnceLock::new();

fn config() -> &'static HashMap<&'static str, u32> {
    CONFIG.get_or_init(|| {
        INIT_CALLS.fetch_add(1, Ordering::Relaxed);
        HashMap::from([("workers", 4), ("retries", 3)])
    })
}

static PRIMES: LazyLock<Vec<u32>> = LazyLock::new(|| {
    (2..50).filter(|n| (2..*n).all(|d| n % d != 0)).collect()
});

fn main() {
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| assert_eq!(config()["workers"], 4));
        }
    });
    assert_eq!(INIT_CALLS.load(Ordering::Relaxed), 1);
    assert_eq!(CONFIG.set(HashMap::new()), Err(HashMap::new())); // already set
    assert_eq!(PRIMES.len(), 15);
    println!("init ran {} time(s)", INIT_CALLS.load(Ordering::Relaxed));
}

// expect-stdout:
// init ran 1 time(s)
