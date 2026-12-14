// Lesson section 2: Struct layout: repr(Rust), repr(C), packed and align
// expect-error: E0690

#[repr(transparent)]
struct Tagged(u32, u16);

fn main() {
    let t = Tagged(1, 2);
    println!("{} {}", t.0, t.1);
}
