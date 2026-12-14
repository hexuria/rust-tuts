// Primer: Getting &mut fields out of Pin<&mut Self>
// expect-error: E0502
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

struct Tally {
    left: u32,
    seen: Vec<u32>,
}

impl Future for Tally {
    type Output = Vec<u32>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Vec<u32>> {
        let seen = &mut self.seen; // DerefMut on the Pin: borrows all of self
        seen.push(self.left);      // a second borrow of self while `seen` lives
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

fn main() {}
