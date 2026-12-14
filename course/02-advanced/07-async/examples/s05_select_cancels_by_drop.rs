// Lesson section 5: Concurrency with join, spawn and select

use std::time::Duration;
use tokio::time::sleep;

struct Guard(&'static str);
impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropped: {}", self.0);
    }
}

async fn slow() -> &'static str {
    let _g = Guard("slow");
    println!("slow: started");
    sleep(Duration::from_millis(200)).await;
    println!("slow: finished");
    "slow"
}

async fn fast() -> &'static str {
    let _g = Guard("fast");
    sleep(Duration::from_millis(50)).await;
    "fast"
}

#[tokio::main]
async fn main() {
    let winner = tokio::select! {
        v = slow() => v,
        v = fast() => v,
    };
    println!("winner: {winner}");
}

// expect-stdout:
// slow: started
// dropped: fast
// dropped: slow
// winner: fast
