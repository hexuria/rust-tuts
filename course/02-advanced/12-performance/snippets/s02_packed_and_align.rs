// Lesson section 2: Struct layout: repr(Rust), repr(C), packed and align
// expect-error: E0587

#[repr(packed, align(8))]
struct Mixed {
    a: u8,
    b: u32,
}

fn main() {
    let m = Mixed { a: 1, b: 2 };
    let (a, b) = (m.a, m.b);
    println!("{a} {b}");
}
