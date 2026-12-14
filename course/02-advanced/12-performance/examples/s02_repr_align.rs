// Lesson section 2: Struct layout: repr(Rust), repr(C), packed and align

use std::sync::atomic::AtomicU64;

// One counter per cache line, so threads that bump neighbouring counters
// do not keep stealing the same line from each other (false sharing).
#[allow(dead_code)]
#[repr(align(64))]
struct PaddedCounter(AtomicU64);

fn main() {
    println!("{} {}", size_of::<PaddedCounter>(), align_of::<PaddedCounter>());
    println!("{}", size_of::<[PaddedCounter; 4]>());
}

// expect-stdout:
// 64 64
// 256
