// Lesson section 5: Concurrency with join, spawn and select
// Timing output varies from run to run, so it is checked with asserts.

use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn fetch(id: u32, ms: u64) -> u32 {
    sleep(Duration::from_millis(ms)).await;
    id
}

#[tokio::main]
async fn main() {
    // Sequential: each await finishes before the next future is even created.
    let t = Instant::now();
    let a = fetch(1, 100).await;
    let b = fetch(2, 100).await;
    let c = fetch(3, 100).await;
    let seq = t.elapsed().as_millis();
    println!("sequential: {:?} in ~{seq} ms", (a, b, c));

    // Concurrent: join! polls all three inside the current task.
    let t = Instant::now();
    let (a, b, c) = tokio::join!(fetch(1, 100), fetch(2, 100), fetch(3, 100));
    let conc = t.elapsed().as_millis();
    println!("tokio::join!: {:?} in ~{conc} ms", (a, b, c));

    assert!(seq >= 300 && conc >= 100 && conc < seq, "{seq} {conc}");
}
