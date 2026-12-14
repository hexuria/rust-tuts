// Lesson section 7: Async in traits and closures
// Async closures with AsyncFn and AsyncFnMut bounds, driven by run_ready
// from section 1 (none of these futures ever waits).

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

// Takes any async closure that can be called repeatedly by shared reference.
async fn twice<F: AsyncFn(u32) -> u32>(f: F) -> u32 {
    f(1).await + f(2).await
}

// AsyncFnMut: the returned future may borrow the closure's mutable state.
async fn feed<F: AsyncFnMut(u32)>(mut f: F) {
    for i in 0..3 {
        f(i).await;
    }
}

fn main() {
    let offset = 10;
    let add = async |x: u32| x + offset;
    assert_eq!(run_ready(twice(add)), 23);

    let mut log = Vec::new();
    run_ready(feed(async |x| log.push(x)));
    assert_eq!(log, [0, 1, 2]);

    // Ordinary closures returning futures still work with AsyncFn bounds.
    assert_eq!(run_ready(twice(|x| async move { x * 3 })), 9);
}
