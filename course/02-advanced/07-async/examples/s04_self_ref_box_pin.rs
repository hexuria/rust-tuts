// Lesson section 4: Pin and Unpin
// An async fn that borrows its own local across an .await, and the quiz:
// a Box::pin future polled once, moved into a Vec, then polled again.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

// Pending on the first poll, Ready on the second (like Step in section 2).
struct YieldOnce(bool);

impl Future for YieldOnce {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

async fn self_ref() -> i32 {
    let data = [1, 2, 3];
    let r = &data[1];        // r points into this future's own state
    YieldOnce(false).await;  // both data and r are stored across the await
    *r
}

fn main() {
    let mut cx = Context::from_waker(Waker::noop());

    let mut boxed = Box::pin(self_ref());
    let first = boxed.as_mut().poll(&mut cx);
    println!("first poll: {first:?}"); // now holds the self-reference

    let mut v = vec![boxed]; // moves the Box (a pointer), not the future
    let second = v[0].as_mut().poll(&mut cx);
    println!("second poll: {second:?}");
}

// expect-stdout:
// first poll: Pending
// second poll: Ready(2)
