// Lesson section 10: Recap cheat sheet

use std::num::NonZeroU8;

fn main() {
    println!("{}", size_of::<Option<(u32, NonZeroU8)>>());
}

// expect-stdout:
// 8
