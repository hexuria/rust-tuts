// Lesson section 8: Newtypes in std and the ecosystem

use std::collections::BinaryHeap;
use std::cmp::Reverse;
use std::mem::size_of;
use std::num::{NonZero, Saturating, Wrapping};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct UserId(NonZero<u64>);

fn main() {
    let w = Wrapping(250u8) + Wrapping(10);
    let s = Saturating(250u8) + Saturating(10);
    println!("{w} {s}"); // 4 255

    println!("{:?} {:?}", NonZero::new(0u32), NonZero::new(5u32)); // None Some(5)
    println!("{} {}", size_of::<Option<u32>>(), size_of::<Option<NonZero<u32>>>()); // 8 4
    println!("{}", size_of::<Option<UserId>>()); // 8: the niche passes through

    let bytes = vec![0x68, 0x69, 0xff];
    println!("{:?}", String::from_utf8(bytes).is_err()); // true

    // Reverse turns the max-heap into a min-heap without a custom Ord impl.
    let mut heap = BinaryHeap::from([Reverse(5), Reverse(1), Reverse(3)]);
    let Reverse(smallest) = heap.pop().unwrap();
    println!("{smallest}"); // 1
}

// expect-stdout:
// 4 255
// None Some(5)
// 8 4
// 8
// true
// 1
