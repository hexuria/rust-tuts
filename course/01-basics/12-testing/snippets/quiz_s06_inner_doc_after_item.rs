// Lesson section 6 quiz: //! documents the enclosing item, so it must come before any item
// expect-error: E0753

fn main() {
    greet();
}

//! Says hello.
fn greet() {
    println!("hello");
}
