// Overview section 12: Memory layout and performance

use std::num::NonZeroU32;

#[allow(dead_code)]
#[repr(C)]
struct InOrder { a: u8, b: u32, c: u16 } // C layout: declaration order, padded

#[allow(dead_code)]
struct Rusty { a: u8, b: u32, c: u16 } // the compiler may reorder fields

fn main() {
    println!("{} {}", size_of::<InOrder>(), size_of::<Rusty>()); // 12 8
    println!("{} {}", size_of::<Option<u32>>(), size_of::<Option<NonZeroU32>>()); // 8 4: zero is the niche

    let mut v = Vec::with_capacity(1000); // one allocation up front
    v.extend(0..1000u32);
    v.clear(); // length 0, the buffer stays for reuse
    println!("{} {}", v.len(), v.capacity()); // 0 1000
}

// expect-stdout:
// 12 8
// 8 4
// 0 1000
