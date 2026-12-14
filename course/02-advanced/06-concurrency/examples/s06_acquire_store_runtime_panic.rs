// Lesson section 6: Invalid orderings (the ordering comes from a variable)
// The `invalid_atomic_ordering` lint cannot see through `black_box`, so this
// compiles and panics at runtime with "there is no such thing as an acquire store".
// expect: panic

use std::hint::black_box;
use std::sync::atomic::{AtomicBool, Ordering};

fn main() {
    let ready = AtomicBool::new(false);
    let order = black_box(Ordering::Acquire);
    ready.store(true, order);
}
