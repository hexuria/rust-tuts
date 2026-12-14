// Lesson section 3: Wakers and a hand-rolled executor
// Quiz: a future that returns Pending without arranging a wake.
// block_on would park forever; this version parks with a timeout so the
// program can report what happened instead of hanging.

use std::future::Future;
use std::pin::{Pin, pin};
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

// Like block_on, but gives up after `max_parks` parks of 50 ms each.
fn block_on_bounded<F: Future>(fut: F, max_parks: u32) -> Option<F::Output> {
    let mut fut = pin!(fut);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    for _ in 0..max_parks {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return Some(v),
            Poll::Pending => thread::park_timeout(Duration::from_millis(50)),
        }
    }
    None
}

// Returns Pending and never touches cx: nobody will ever wake it.
struct Forgetful;

impl Future for Forgetful {
    type Output = ();
    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
        Poll::Pending
    }
}

fn main() {
    match block_on_bounded(Forgetful, 4) {
        Some(()) => println!("finished"),
        None => println!("still pending after 4 parks: no panic, no error, just no progress"),
    }
}

// expect-stdout:
// still pending after 4 parks: no panic, no error, just no progress
