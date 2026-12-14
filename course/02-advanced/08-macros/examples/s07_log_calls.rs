// Lesson section 7: Function-like and attribute proc macros
// #[log_calls] from derive/src/lib.rs on a plain fn and on an async fn.

use advanced_08_macros_derive as pm;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

#[pm::log_calls]
fn add(a: i32, b: i32) -> i32 {
    a + b
}

// On an async fn the logging is part of the async body: it runs when the
// future is polled, not when it is created.
#[pm::log_calls]
async fn later() -> u32 {
    7
}

fn main() {
    println!("{}", add(2, 3));

    let fut = later();
    println!("future created");
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
        println!("{v}");
    }
}

// expect-stdout:
// enter add
// exit add
// 5
// future created
// enter later
// exit later
// 7
