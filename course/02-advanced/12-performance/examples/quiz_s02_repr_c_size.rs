// Lesson section 2: Struct layout: repr(Rust), repr(C), packed and align

#[allow(dead_code)]
#[repr(C)]
struct Record {
    flag: u8,
    id: u64,
    kind: u8,
    count: u32,
}

#[allow(dead_code)]
struct RecordRust {
    flag: u8,
    id: u64,
    kind: u8,
    count: u32,
}

fn main() {
    println!("{}", size_of::<Record>());
    println!("{}", size_of::<RecordRust>());
}

// expect-stdout:
// 24
// 16
