// Lesson section 2: async fn as a state machine

use std::future::Future;
use std::pin::Pin;

async fn fib(n: u32) -> u64 {
    if n < 2 {
        n as u64
    } else {
        Box::pin(fib(n - 1)).await + Box::pin(fib(n - 2)).await
    }
}

// The older style: return a boxed trait object explicitly.
fn fib_boxed(n: u32) -> Pin<Box<dyn Future<Output = u64>>> {
    Box::pin(async move {
        if n < 2 { n as u64 } else { fib_boxed(n - 1).await + fib_boxed(n - 2).await }
    })
}

// Not in the lesson text: drive both versions. Neither ever returns Pending,
// so one poll with a no-op waker is enough (the run_ready runner of section 1).
fn run_ready<F: Future>(fut: F) -> F::Output {
    let mut fut = std::pin::pin!(fut);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    match fut.as_mut().poll(&mut cx) {
        std::task::Poll::Ready(v) => v,
        std::task::Poll::Pending => panic!("this tiny runner cannot wait"),
    }
}

fn main() {
    println!("fib(20) = {}", run_ready(fib(20)));
    println!("fib_boxed(20) = {}", run_ready(fib_boxed(20)));
}

// expect-stdout:
// fib(20) = 6765
// fib_boxed(20) = 6765
