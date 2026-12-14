// Lesson section 8: Blocking and runtime hygiene

use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn slow() -> u32 {
    sleep(Duration::from_millis(200)).await;
    1
}

#[tokio::main]
async fn main() {
    let fast = timeout(Duration::from_millis(500), slow()).await;
    assert_eq!(fast, Ok(1));

    let late = timeout(Duration::from_millis(50), slow()).await;
    match &late {
        Ok(v) => println!("got {v}"),
        Err(e) => println!("error: {e}"), // the inner future was dropped
    }
}

// expect-stdout:
// error: deadline has elapsed
