// Overview section 7: Async Rust

use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn load(name: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await; // yields to the runtime, no thread blocked
    format!("{name} done")
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let a = load("a", 200).await;           // one after the other: about 400 ms
    let b = load("b", 200).await;
    println!("{a}, {b} in {:?}", start.elapsed());

    let start = Instant::now();
    let (a, b) = tokio::join!(load("a", 200), load("b", 200)); // concurrently: about 200 ms
    println!("{a}, {b} in {:?}", start.elapsed());
}
