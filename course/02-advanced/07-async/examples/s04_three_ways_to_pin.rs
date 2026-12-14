// Lesson section 4: Pin and Unpin

use std::future::{self, Future};
use std::marker::PhantomPinned;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

async fn work() -> u32 { 1 }

fn is_unpin<T: Unpin>(_: &T) {}

struct Pinned {
    _data: String,
    _pin: PhantomPinned, // opts this type out of Unpin
}

fn main() {
    let mut cx = Context::from_waker(Waker::noop());

    // 1. pin! pins on the stack; the result is Pin<&mut impl Future>.
    let mut fut = pin!(work());
    assert_eq!(fut.as_mut().poll(&mut cx), Poll::Ready(1));

    // 2. Box::pin pins on the heap; the Pin<Box<_>> itself is Unpin and movable.
    let boxed: Pin<Box<dyn Future<Output = u32>>> = Box::pin(work());
    is_unpin(&boxed);
    let mut v = vec![boxed]; // moving the box does not move the future inside
    assert_eq!(v[0].as_mut().poll(&mut cx), Poll::Ready(1));

    // 3. Unpin futures need no pinning ceremony at all.
    let mut ready = future::ready(5);
    is_unpin(&ready);
    assert_eq!(Pin::new(&mut ready).poll(&mut cx), Poll::Ready(5));

    // 4. Pin<&mut T> for a !Unpin T hides &mut T: no mem::swap, no get_mut.
    let p = pin!(Pinned { _data: String::from("x"), _pin: PhantomPinned });
    let _shared: &Pinned = &p; // Deref to &T is still allowed
}
