// Lesson section 1: Box: an owning pointer with one special power

use std::fmt::Debug;
use std::mem::size_of;

fn main() {
    println!("{}", size_of::<Box<i32>>());              // thin pointer
    println!("{}", size_of::<Option<Box<i32>>>());      // None uses the null niche
    println!("{}", size_of::<Box<[i32]>>());            // pointer + length
    println!("{}", size_of::<Box<str>>());              // pointer + length
    println!("{}", size_of::<Box<dyn Debug>>());        // pointer + vtable
    println!("{}", size_of::<Option<Box<dyn Debug>>>());
    println!("{}", size_of::<Vec<i32>>());              // pointer + capacity + length
}

// expect-stdout:
// 8
// 8
// 16
// 16
// 16
// 16
// 24
