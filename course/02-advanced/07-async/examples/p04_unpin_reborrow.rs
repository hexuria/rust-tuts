// Primer: Getting &mut fields out of Pin<&mut Self>
// expect-stdout:
// Ready([3, 2, 1]) after 4 polls
use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

struct Tally {
    left: u32,
    polls: u32,
    seen: Vec<u32>,
}

impl Future for Tally {
    type Output = Vec<u32>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Vec<u32>> {
        let this = &mut *self; // one DerefMut, then a plain &mut Tally
        this.polls += 1;
        if this.left == 0 {
            // Move the Vec out, leave an empty one behind.
            return Poll::Ready(std::mem::take(&mut this.seen));
        }
        this.seen.push(this.left); // disjoint fields: fine through `this`
        this.left -= 1;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

fn main() {
    let mut fut = pin!(Tally { left: 3, polls: 0, seen: Vec::new() });
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            println!("Ready({v:?}) after {} polls", fut.polls); // Ready([3, 2, 1]) after 4 polls
            break;
        }
    }
}
