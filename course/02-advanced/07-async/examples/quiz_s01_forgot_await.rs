// Lesson section 1: The Future trait and laziness
// Quiz: a future that is never awaited never runs. This compiles with the
// `unused implementer of Future` warning (see snippets/s01_forgot_await_warns.rs).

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

async fn greet() {
    println!("in greet");
}

#[allow(unused_must_use)] // the warning is the point; the snippet checks it
async fn caller() {
    greet(); // forgot .await
    println!("caller done");
}

fn main() {
    run_ready(caller());
}

// expect-stdout:
// caller done
