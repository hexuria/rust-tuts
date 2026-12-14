// Lesson section 7: park and unpark

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

static DONE: AtomicBool = AtomicBool::new(false);

fn main() {
    let waiter = thread::spawn(|| {
        // park can return spuriously, so loop on a real condition
        while !DONE.load(Ordering::Acquire) {
            thread::park();
        }
        "woke"
    });
    DONE.store(true, Ordering::Release);
    waiter.thread().unpark(); // an unpark before park is not lost
    assert_eq!(waiter.join().unwrap(), "woke");
    println!("ok");
}

// expect-stdout:
// ok
