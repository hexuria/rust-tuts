// Lesson section 5: Cell: mutation without references
// UnsafeCell hides the niche of its contents (64-bit target).

use std::cell::Cell;
use std::mem::size_of;

fn main() {
    println!("{} {}", size_of::<Option<bool>>(), size_of::<Option<Cell<bool>>>());
}

// expect-stdout:
// 1 2
