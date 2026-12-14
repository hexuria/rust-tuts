// Lesson section 2: Unsized types and fat pointers

use std::fmt::Debug;
use std::mem::size_of;

fn main() {
    println!("{}", size_of::<&dyn Debug>());
}

// expect-stdout:
// 16
