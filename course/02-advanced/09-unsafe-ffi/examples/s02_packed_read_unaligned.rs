// Lesson section 2: Raw pointers (`&raw const` on a packed field)

#[repr(C, packed)]
struct Header {
    tag: u8,
    len: u32,
}

fn main() {
    let h = Header { tag: 1, len: 0xABCD };
    let p = &raw const h.len; // fine: no reference is created
    // SAFETY: p is valid for reads; read_unaligned does not need alignment.
    let len = unsafe { p.read_unaligned() };
    println!("{} {len:#x}", h.tag);
}

// expect-stdout:
// 1 0xabcd
