// Lesson section 1: What a closure really is

use std::mem::size_of_val;

fn main() {
    let a = 1u8;
    let b = 2u64;
    let s = String::from("hi");

    let none = || 42;                 // captures nothing
    let by_ref = || a + 1;            // captures &u8
    let by_val = move || a + 1;       // captures u8
    let two = move || b + a as u64;   // captures u64 and u8
    let owns = move || s.len();       // captures String

    println!("{}", size_of_val(&none));   // 0
    println!("{}", size_of_val(&by_ref)); // 8
    println!("{}", size_of_val(&by_val)); // 1
    println!("{}", size_of_val(&two));    // 16 (u64 + u8, padded to alignment 8)
    println!("{}", size_of_val(&owns));   // 24 (pointer, capacity, length)
}

// expect-stdout:
// 0
// 8
// 1
// 16
// 24
