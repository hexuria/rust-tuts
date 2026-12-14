// Lesson section 2: Raw pointers (quiz: sizes on a 64-bit target)

use std::ptr::NonNull;

fn main() {
    println!(
        "{} {} {}",
        size_of::<*mut u8>(),
        size_of::<Option<*mut u8>>(),
        size_of::<Option<NonNull<u8>>>()
    );
}

// expect-stdout:
// 8 16 8
