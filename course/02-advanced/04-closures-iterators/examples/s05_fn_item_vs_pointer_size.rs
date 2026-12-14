// Lesson section 5: Returning and storing closures

use std::mem::size_of_val;

fn add_one(x: i32) -> i32 {
    x + 1
}

fn main() {
    let item = add_one;                // function item: zero-sized
    let ptr: fn(i32) -> i32 = add_one; // function pointer: one machine word
    println!("{} {}", size_of_val(&item), size_of_val(&ptr)); // 0 8
}

// expect-stdout:
// 0 8
