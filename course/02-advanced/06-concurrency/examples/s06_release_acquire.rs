// Lesson section 6: Release and Acquire: publishing data

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;

static DATA: AtomicU64 = AtomicU64::new(0);
static READY: AtomicBool = AtomicBool::new(false);

fn main() {
    let producer = thread::spawn(|| {
        DATA.store(42, Ordering::Relaxed);
        READY.store(true, Ordering::Release); // publish
    });
    let consumer = thread::spawn(|| {
        while !READY.load(Ordering::Acquire) { // subscribe
            std::hint::spin_loop();
        }
        DATA.load(Ordering::Relaxed) // guaranteed to see 42
    });
    producer.join().unwrap();
    let seen = consumer.join().unwrap();
    println!("{seen}");
    assert_eq!(seen, 42);
}

// expect-stdout:
// 42
