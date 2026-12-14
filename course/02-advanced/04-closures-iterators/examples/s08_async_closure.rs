// Lesson section 8: Collecting, folding and performance

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

async fn twice<F: AsyncFn(i32) -> i32>(f: F) -> i32 {
    f(1).await + f(2).await
}

fn main() {
    let label = String::from("ten");
    let add = async |x: i32| x + label.len() as i32; // borrows `label`
    assert_eq!(block_on(twice(add)), 9);
    println!("{label} is still ours"); // so it was borrowed, not moved
}

// expect-stdout:
// ten is still ours
