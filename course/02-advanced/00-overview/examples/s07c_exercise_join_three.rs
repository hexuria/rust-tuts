// Overview section 7: Async Rust (exercise solution)

use std::time::{Duration, Instant};
use tokio::time::sleep;
async fn fetch(id: u32) -> u32 { sleep(Duration::from_millis(150)).await; id * 10 }
#[tokio::main]
async fn main() {
    let start = Instant::now();
    let (a, b, c) = tokio::join!(fetch(1), fetch(2), fetch(3));
    assert_eq!(a + b + c, 60);
    assert!(start.elapsed() < Duration::from_millis(300));
    println!("ok");
}

// expect-stdout:
// ok
