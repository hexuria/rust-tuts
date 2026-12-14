// Lesson section 2: async fn as a state machine

use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

// A leaf future: Pending on the first poll, Ready(v * 2) on the second.
struct Step { v: u32, yielded: bool }

fn step(v: u32) -> Step { Step { v, yielded: false } }

impl Future for Step {
    type Output = u32;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        if self.yielded {
            Poll::Ready(self.v * 2)
        } else {
            self.yielded = true;
            cx.waker().wake_by_ref(); // "poll me again"
            Poll::Pending
        }
    }
}

// What we write:
async fn two_steps() -> u32 {
    let x = step(1).await;
    let y = step(x).await;
    x + y
}

// Roughly what the compiler generates (one variant per suspension point).
enum TwoSteps {
    Start,
    AwaitingX { fut: Step },
    AwaitingY { x: u32, fut: Step },
    Done,
}

impl Future for TwoSteps {
    type Output = u32;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        let this = self.get_mut(); // fine here: TwoSteps is Unpin
        loop {
            match this {
                TwoSteps::Start => *this = TwoSteps::AwaitingX { fut: step(1) },
                TwoSteps::AwaitingX { fut } => match Pin::new(fut).poll(cx) {
                    Poll::Ready(x) => *this = TwoSteps::AwaitingY { x, fut: step(x) },
                    Poll::Pending => return Poll::Pending,
                },
                TwoSteps::AwaitingY { x, fut } => match Pin::new(fut).poll(cx) {
                    Poll::Ready(y) => {
                        let out = *x + y;
                        *this = TwoSteps::Done;
                        return Poll::Ready(out);
                    }
                    Poll::Pending => return Poll::Pending,
                },
                TwoSteps::Done => panic!("polled after completion"),
            }
        }
    }
}

// Busy-poll until Ready, counting polls.
fn spin<F: Future>(fut: F) -> (F::Output, u32) {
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
    let a = spin(two_steps());
    let b = spin(TwoSteps::Start);
    assert_eq!(a, (6, 3)); // x = 2, y = 4, three polls
    assert_eq!(a, b);
}
