// expect-error: E0277
// Lesson section 4: Pin and Unpin
// Pin<&mut T> for a !Unpin T does not hand out &mut T.

use std::marker::PhantomPinned;
use std::pin::pin;

struct Pinned {
    _data: String,
    _pin: PhantomPinned, // opts this type out of Unpin
}

fn main() {
    let p = pin!(Pinned { _data: String::from("x"), _pin: PhantomPinned });
    let _m: &mut Pinned = p.get_mut();
}
