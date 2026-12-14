// Lesson section 2: Struct layout: repr(Rust), repr(C), packed and align

#[repr(C, packed)]
struct Header {
    tag: u8,
    len: u32,
}

fn main() {
    let h = Header { tag: 1, len: 512 };
    println!("{} {}", size_of::<Header>(), align_of::<Header>()); // 5 1

    // Copying a field out by value is fine: the compiler emits an unaligned load.
    let len = h.len;
    println!("{} {len}", h.tag);
    // A block expression also copies, so the macro borrows the copy.
    println!("{}", { h.len });

    // For a pointer, use &raw const and an unaligned read.
    let p: *const u32 = &raw const h.len;
    // SAFETY: p points to a live, initialized u32; read_unaligned has no
    // alignment requirement.
    let v = unsafe { p.read_unaligned() };
    println!("{v}");
}

// expect-stdout:
// 5 1
// 1 512
// 512
// 512
