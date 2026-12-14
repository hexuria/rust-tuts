// Overview section 12: Memory layout and performance (quiz)
// expect-error: E0793

#[repr(C, packed)]
struct Header {
    tag: u8,
    len: u32,
}

fn main() {
    let h = Header { tag: 1, len: 512 };
    println!("{} {}", h.tag, h.len);
}
