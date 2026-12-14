// Lesson section 1: What unsafe means, and what it does not (the five unsafe operations)

// The five unsafe superpowers, each in one place.
static mut COUNTER: u32 = 0;

unsafe fn add_raw(p: *const i32, q: *const i32) -> i32 {
    // SAFETY: the caller promises p and q are valid for reads.
    unsafe { *p + *q }
}

unsafe trait Zeroable {}
// SAFETY: an all-zero bit pattern is a valid u64.
unsafe impl Zeroable for u64 {}

#[repr(C)]
union IntOrFloat {
    i: u32,
    f: f32,
}

fn main() {
    let (a, b) = (2, 3);
    let pa = &raw const a; // creating a raw pointer is safe
    let pb = &b as *const i32;

    // 1. dereference a raw pointer, 2. call an unsafe fn
    // SAFETY: pa and pb point to live locals.
    let sum = unsafe { add_raw(pa, pb) };

    // 3. access a mutable static
    // SAFETY: single-threaded program, no references to COUNTER exist.
    unsafe { COUNTER += 1 };
    let c = unsafe { COUNTER };

    // 5. read a union field
    let u = IntOrFloat { f: 1.0 };
    // SAFETY: every bit pattern is a valid u32.
    let bits = unsafe { u.i };

    println!("{sum} {c} {bits:#x}");
}

// expect-stdout:
// 5 1 0x3f800000
