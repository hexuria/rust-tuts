// Primer: timeout wraps the inner Result
// expect-stdout:
// ok: 7
// attempt failed: bad input
// timed out
use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn attempt(ms: u64, ok: bool) -> Result<u32, String> {
    sleep(Duration::from_millis(ms)).await;
    if ok { Ok(7) } else { Err("bad input".to_string()) }
}

#[tokio::main]
async fn main() {
    let limit = Duration::from_millis(100);
    for (ms, ok) in [(10, true), (10, false), (500, true)] {
        // Result<Result<u32, String>, Elapsed>: outer = deadline, inner = the work.
        match timeout(limit, attempt(ms, ok)).await {
            Ok(Ok(v)) => println!("ok: {v}"),
            Ok(Err(e)) => println!("attempt failed: {e}"),
            Err(_elapsed) => println!("timed out"),
        }
    }
}
