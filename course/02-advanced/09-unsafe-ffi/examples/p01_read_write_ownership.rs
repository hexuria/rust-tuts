// Primer: ptr::read copies, ptr::write forgets
// expect-stdout:
// after read: 2 handles, strong_count = 1
// after write: old strong_count = 2 (leaked)
use std::mem;
use std::ptr;
use std::rc::Rc;

fn main() {
    // ptr::read makes a bitwise copy: two Rc values, but no clone happened.
    let a = Rc::new("a");
    // SAFETY: &a is valid for reads. `dup` must never be dropped (see below).
    let dup = unsafe { ptr::read(&a) };
    println!("after read: 2 handles, strong_count = {}", Rc::strong_count(&a)); // after read: 2 handles, strong_count = 1
    mem::forget(dup); // dropping both copies would decrement the count twice

    // ptr::write overwrites without dropping the old value.
    let old = Rc::new("old");
    let mut slot = Rc::clone(&old); // count = 2
    // SAFETY: &mut slot is valid for writes.
    unsafe { ptr::write(&mut slot, Rc::new("new")) };
    println!("after write: old strong_count = {} (leaked)", Rc::strong_count(&old)); // after write: old strong_count = 2 (leaked)
}
