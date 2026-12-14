// Primer: thread::park keeps one token
// expect-stdout:
// park returned at once: true

use std::thread;
use std::time::{Duration, Instant};

fn main() {
    // An unpark that arrives before the park leaves a token behind...
    thread::current().unpark();
    let t = Instant::now();
    thread::park(); // ...so this park consumes it and returns at once.
    let quick = t.elapsed() < Duration::from_secs(1);
    println!("park returned at once: {quick}"); // park returned at once: true
}
