// Lesson section 8: Const generics, GATs, marker traits and PhantomData

use std::fmt::Debug;

fn debug_len<T: Debug + ?Sized>(t: &T) -> usize {
    format!("{t:?}").len()
}

fn main() {
    println!("{} {}", debug_len("hey"), debug_len(&[1, 2][..])); // 5 6
}

// expect-stdout:
// 5 6
