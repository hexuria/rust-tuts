// Lesson section 8: Blocking and runtime hygiene
// A tokio timer polled by a non-tokio executor (the block_on of section 3)
// panics: "there is no reactor running, must be called from the context of
// a Tokio 1.x runtime". futures::executor::block_on behaves the same way.
// expect: panic

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::Duration;

struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => thread::park(),
        }
    }
}

fn main() {
    block_on(async {
        tokio::time::sleep(Duration::from_millis(10)).await; // panics here
    });
}
