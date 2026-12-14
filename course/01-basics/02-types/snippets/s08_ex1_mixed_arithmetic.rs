// Lesson section 8: Practice, easy to harder
// expect-error: E0308

fn main() {
    let a: u8 = 200;
    let b: u32 = 1000;
    let c = a + b;      // E0308 (and E0277: cannot add `u32` to `u8`)
    let d: u8 = c;
}
