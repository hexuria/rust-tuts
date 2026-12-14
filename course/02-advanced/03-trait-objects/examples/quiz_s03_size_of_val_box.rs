// Lesson section 3: Inside the vtable

use std::fmt::Debug;
use std::mem::size_of_val;

fn main() {
    let b: Box<dyn Debug> = Box::new([0u8; 3]);
    println!("{} {}", size_of_val(&b), size_of_val(&*b));
}

// expect-stdout:
// 16 3
