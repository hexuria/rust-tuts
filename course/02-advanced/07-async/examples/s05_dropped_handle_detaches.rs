// Lesson section 5: Concurrency with join, spawn and select

use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let handle = tokio::spawn(async {
        sleep(Duration::from_millis(50)).await;
        println!("detached task finished");
    });
    drop(handle);
    sleep(Duration::from_millis(150)).await;
    println!("main done");
}

// expect-stdout:
// detached task finished
// main done
