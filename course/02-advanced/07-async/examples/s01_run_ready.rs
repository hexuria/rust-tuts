// Lesson section 1: The Future trait and laziness
// A runner that polls once with a no-op waker. Later examples copy it.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

// Polls once with a no-op waker; enough for futures that never wait.
fn run_ready<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    match fut.as_mut().poll(&mut cx) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("this tiny runner cannot wait"),
    }
}

async fn add(a: u32, b: u32) -> u32 {
    a + b
}

fn main() {
    println!("{}", run_ready(add(2, 3)));
    println!("{}", run_ready(async { "an async block works too" }));
}

// expect-stdout:
// 5
// an async block works too
