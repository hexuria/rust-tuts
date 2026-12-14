// Lesson section 1: Size, alignment and size_of_val

use std::fmt::Debug;

fn main() {
    let nums: &[u32] = &[1, 2, 3];
    let text: &str = "héllo";
    let shown: &dyn Debug = &42u64;

    println!("{}", size_of_val(nums));  // 3 elements of 4 bytes
    println!("{}", size_of_val(text));  // é takes 2 bytes in UTF-8
    println!("{}", size_of_val(shown)); // read from the vtable: a u64
    println!("{}", size_of_val(&nums)); // the &[u32] itself: pointer + length
}

// expect-stdout:
// 12
// 6
// 8
// 16
