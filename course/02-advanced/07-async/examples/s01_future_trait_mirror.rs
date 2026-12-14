// Lesson section 1: The Future trait and laziness
// A renamed copy of core::future::Future and core::task::Poll, plus one tiny
// implementation to show that the mirror trait is usable.

use std::pin::Pin;
use std::task::Context;

pub enum MyPoll<T> {
    Ready(T),
    Pending,
}

pub trait MyFuture {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> MyPoll<Self::Output>;
}

// Not in the lesson text: an always-ready future, polled once.
struct Answer;

impl MyFuture for Answer {
    type Output = u32;
    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> MyPoll<u32> {
        MyPoll::Ready(42)
    }
}

fn main() {
    let mut cx = Context::from_waker(std::task::Waker::noop());
    let mut fut = Answer;
    match Pin::new(&mut fut).poll(&mut cx) {
        MyPoll::Ready(v) => println!("ready: {v}"),
        MyPoll::Pending => println!("pending"),
    }
}

// expect-stdout:
// ready: 42
