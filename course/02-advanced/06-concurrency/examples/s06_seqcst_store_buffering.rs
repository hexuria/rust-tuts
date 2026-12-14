// Lesson section 6: When SeqCst actually matters

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::thread;

// Each thread raises its own flag, then checks the other's.
// With SeqCst, at least one thread must see the other's flag,
// so both can never enter. With Acquire/Release that is not guaranteed.
static A: AtomicBool = AtomicBool::new(false);
static B: AtomicBool = AtomicBool::new(false);
static ENTERED: AtomicUsize = AtomicUsize::new(0);

fn main() {
    for _ in 0..1000 {
        A.store(false, SeqCst);
        B.store(false, SeqCst);
        ENTERED.store(0, SeqCst);
        thread::scope(|s| {
            s.spawn(|| {
                A.store(true, SeqCst);
                if !B.load(SeqCst) {
                    ENTERED.fetch_add(1, SeqCst);
                }
            });
            s.spawn(|| {
                B.store(true, SeqCst);
                if !A.load(SeqCst) {
                    ENTERED.fetch_add(1, SeqCst);
                }
            });
        });
        assert!(ENTERED.load(SeqCst) <= 1);
    }
    println!("never both");
}

// expect-stdout:
// never both
