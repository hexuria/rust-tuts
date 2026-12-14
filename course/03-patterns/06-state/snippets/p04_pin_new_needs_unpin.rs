// Primer: Before the exercises
// expect-error: E0277
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Waker};

fn main() {
    let mut fut = async { 42 };
    let mut cx = Context::from_waker(Waker::noop());
    let _ = Pin::new(&mut fut).poll(&mut cx);
}
