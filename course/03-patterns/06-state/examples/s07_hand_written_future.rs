// Lesson section 7: Async functions and iterators: state machines rustc writes for you
// The state machine of an async fn written out as an enum.

use std::future::Future;
use std::mem;
use std::pin::{pin, Pin};
use std::task::{Context, Poll, Waker};

// A leaf future: Pending once (after asking to be woken), then Ready.
struct YieldOnce {
    yielded: bool,
}

impl Future for YieldOnce {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.yielded {
            Poll::Ready(())
        } else {
            self.yielded = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

enum AddLater {
    Unresumed { a: u32, b: u32 },
    Suspend0 { a: u32, b: u32, inner: YieldOnce },
    Returned,
}

impl Future for AddLater {
    type Output = u32;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        loop {
            match mem::replace(&mut *self, AddLater::Returned) {
                AddLater::Unresumed { a, b } => {
                    *self = AddLater::Suspend0 { a, b, inner: YieldOnce { yielded: false } };
                }
                AddLater::Suspend0 { a, b, mut inner } => match Pin::new(&mut inner).poll(cx) {
                    Poll::Ready(()) => return Poll::Ready(a + b),
                    Poll::Pending => {
                        *self = AddLater::Suspend0 { a, b, inner };
                        return Poll::Pending;
                    }
                },
                AddLater::Returned => panic!("AddLater polled after completion"),
            }
        }
    }
}

async fn add_later(a: u32, b: u32) -> u32 {
    YieldOnce { yielded: false }.await;
    a + b
}

// Minimal executor: poll in a loop with a waker that does nothing.
fn block_on<F: Future>(fut: F) -> (F::Output, u32) {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    let mut polls = 0;
    loop {
        polls += 1;
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return (v, polls);
        }
    }
}

fn main() {
    println!("{:?}", block_on(AddLater::Unresumed { a: 2, b: 3 }));
    println!("{:?}", block_on(add_later(2, 3)));
}

// expect-stdout:
// (5, 2)
// (5, 2)
