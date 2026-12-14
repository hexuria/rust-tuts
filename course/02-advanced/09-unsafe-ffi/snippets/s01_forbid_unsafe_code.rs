// Lesson section 1: Two directions of the keyword (`#![forbid(unsafe_code)]` rejects any unsafe block)
// expect-error

#![forbid(unsafe_code)]

fn main() {
    let x = 1;
    let p = &raw const x;
    let y = unsafe { *p };
    println!("{y}");
}
