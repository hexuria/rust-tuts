// Lesson section 4 quiz: niche optimisation (sizes shown for a 64-bit target)

use std::mem::size_of;
use std::num::NonZeroU32;

fn main() {
    println!("{}", size_of::<Option<Box<i32>>>());      // 8, same as Box<i32>
    println!("{}", size_of::<Option<&u8>>());           // 8, same as &u8
    println!("{}", size_of::<Option<NonZeroU32>>());    // 4, same as NonZeroU32
    println!("{}", size_of::<Option<u32>>());           // 8: u32 has no niche, so the tag needs room
}

// expect-stdout:
// 8
// 8
// 4
// 8
