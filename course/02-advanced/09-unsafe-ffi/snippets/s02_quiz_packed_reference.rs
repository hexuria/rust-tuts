// Lesson section 2: Raw pointers (quiz: reference to a packed field)
// expect-error: E0793

#[repr(C, packed)]
struct Header {
    tag: u8,
    len: u32,
}

fn main() {
    let h = Header { tag: 1, len: 0xABCD };
    let r = &h.len;
    println!("{} {r}", h.tag);
}
