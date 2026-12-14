// Lesson section 1: Box: an owning pointer with one special power

// Box allows moving out with *b; afterwards b is (fully) moved.
fn main() {
    let b = Box::new(String::from("heap"));
    let s: String = *b; // moves the String out; the allocation is freed when b goes out of scope
    println!("{s}");
}

// expect-stdout:
// heap
