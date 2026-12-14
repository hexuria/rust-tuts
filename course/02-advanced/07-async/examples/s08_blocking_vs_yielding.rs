// Lesson section 8: Blocking and runtime hygiene
// Timings vary from run to run, so they are checked with asserts.

use std::time::{Duration, Instant};

async fn bad() {
    std::thread::sleep(Duration::from_millis(100)); // blocks the whole worker thread
}

async fn good() {
    tokio::time::sleep(Duration::from_millis(100)).await; // yields to the runtime
}

async fn offloaded() {
    tokio::task::spawn_blocking(|| std::thread::sleep(Duration::from_millis(100)))
        .await
        .unwrap();
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let t = Instant::now();
    tokio::join!(bad(), bad());
    let blocking = t.elapsed().as_millis();

    let t = Instant::now();
    tokio::join!(good(), good());
    let yielding = t.elapsed().as_millis();

    let t = Instant::now();
    tokio::join!(offloaded(), offloaded());
    let pooled = t.elapsed().as_millis();
    println!("{blocking} {yielding} {pooled}");
    assert!(blocking >= 200 && yielding < blocking && pooled < blocking, "{blocking} {yielding} {pooled}");
}
