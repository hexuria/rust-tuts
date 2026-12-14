// Lesson section 8: Const generics, GATs, marker traits and PhantomData
// expect-error: E0277
// Without `?Sized`, `T = str` is rejected.

use std::fmt::Debug;

fn debug_len<T: Debug>(t: &T) -> usize {
    format!("{t:?}").len()
}

fn main() {
    println!("{}", debug_len("hey"));
}
