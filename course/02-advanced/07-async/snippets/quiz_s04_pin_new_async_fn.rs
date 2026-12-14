// expect-error: E0277
// Lesson section 4: Pin and Unpin

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Waker};

async fn work() -> u32 { 1 }

fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let mut fut = work();
    let _ = Pin::new(&mut fut).poll(&mut cx);
}
