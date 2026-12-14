// Overview section 5: Smart pointers and interior mutability

use std::cell::RefCell;
use std::rc::{Rc, Weak};

fn main() {
    let shared = Rc::new(RefCell::new(vec![1, 2]));
    let other = Rc::clone(&shared);          // a second owner, not a copy
    other.borrow_mut().push(3);              // mutate through a shared handle
    println!("{:?} strong={}", shared.borrow(), Rc::strong_count(&shared)); // [1, 2, 3] strong=2

    let weak: Weak<_> = Rc::downgrade(&shared);
    drop(shared);
    drop(other);
    println!("{}", weak.upgrade().is_none()); // true: the Vec was freed
}

// expect-stdout:
// [1, 2, 3] strong=2
// true
