// Lesson section 2: Struct layout: repr(Rust), repr(C), packed and align

use std::mem::offset_of;

#[allow(dead_code)]
struct Rusty {
    a: u8,
    b: u32,
    c: u16,
}

#[allow(dead_code)]
#[repr(C)]
struct InOrder {
    a: u8,
    b: u32,
    c: u16,
}

#[allow(dead_code)]
#[repr(C)]
struct Sorted {
    b: u32,
    c: u16,
    a: u8,
}

fn main() {
    println!("Rusty:   {} bytes", size_of::<Rusty>());
    println!(
        "InOrder: {} bytes, a at {}, b at {}, c at {}",
        size_of::<InOrder>(),
        offset_of!(InOrder, a),
        offset_of!(InOrder, b),
        offset_of!(InOrder, c)
    );
    println!(
        "Sorted:  {} bytes, b at {}, c at {}, a at {}",
        size_of::<Sorted>(),
        offset_of!(Sorted, b),
        offset_of!(Sorted, c),
        offset_of!(Sorted, a)
    );
}

// expect-stdout:
// Rusty:   8 bytes
// InOrder: 12 bytes, a at 0, b at 4, c at 8
// Sorted:  8 bytes, b at 0, c at 4, a at 6
