// Lesson section 6: Send, 'static and tokio::spawn
// tokio::spawn's signature (tokio 1.54), reproduced as a wrapper that just
// forwards to the real function, so the bounds are checked by the compiler.

use std::future::Future;
use tokio::task::JoinHandle;

pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    tokio::spawn(future)
}

#[tokio::main]
async fn main() {
    let n = spawn(async { 40 + 2 }).await.unwrap();
    println!("{n}");
}

// expect-stdout:
// 42
