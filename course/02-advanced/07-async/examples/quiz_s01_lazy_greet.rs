// Lesson section 1: The Future trait and laziness
// Quiz: calling an async fn runs none of its body.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn run_ready<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    match fut.as_mut().poll(&mut cx) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("this tiny runner cannot wait"),
    }
}

async fn greet() -> u32 {
    println!("in greet");
    7
}

fn main() {
    let f = greet();
    println!("before");
    let v = run_ready(f);
    println!("got {v}");
}

// expect-stdout:
// before
// in greet
// got 7
