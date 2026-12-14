// Lesson section 2: Struct layout: repr(Rust), repr(C), packed and align
// expect-error: E0793

#[repr(C, packed)]
struct Header {
    tag: u8,
    len: u32,
}

fn main() {
    let h = Header { tag: 1, len: 512 };
    let r: &u32 = &h.len;
    println!("{} {}", h.tag, r);
}
