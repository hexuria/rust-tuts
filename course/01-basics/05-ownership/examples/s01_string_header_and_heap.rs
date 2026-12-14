// Lesson section 1: The three rules, and where values live
// The sizes are for a 64-bit target (this course is checked on x86_64).

use std::mem::size_of;

fn main() {
    let n: i32 = 42;
    let s = String::from("hello");
    println!("{} {}", size_of::<i32>(), size_of::<String>()); // 4 24 (64-bit)
    println!("{} {}", s.len(), s.capacity());               // 5 5
    println!("{n}");
}   // s dropped here: heap buffer freed. n needs no cleanup.

// expect-stdout:
// 4 24
// 5 5
// 42
