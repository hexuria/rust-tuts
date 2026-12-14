// Lesson section 5: Concurrency with join, spawn and select
// The message count depends on timing, so stdout is not checked.

use std::pin::pin;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<u32>(8);
    tokio::spawn(async move {
        for i in 0.. {
            if tx.send(i).await.is_err() { break; }
            sleep(Duration::from_millis(30)).await;
        }
    });

    // One deadline for the whole loop: create it once, pin it, poll it by &mut.
    let mut deadline = pin!(sleep(Duration::from_millis(100)));
    let mut got = Vec::new();
    loop {
        tokio::select! {
            _ = &mut deadline => break,
            Some(v) = rx.recv() => got.push(v), // recv is cancel safe
        }
    }
    println!("received {} messages before the deadline", got.len());
}
