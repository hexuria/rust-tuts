// expect-error: E0658
// Lesson section 5: `!` is not a general type on stable Rust.
// rustc: error[E0658]: the `!` type is experimental

fn main() {
    let x: ! = panic!();
}
