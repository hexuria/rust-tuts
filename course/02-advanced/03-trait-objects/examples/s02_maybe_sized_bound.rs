// Lesson section 2: Unsized types and fat pointers

use std::fmt::Debug;

// Without ?Sized, T: Sized is implied and dyn Debug or str would be rejected.
fn describe<T: Debug + ?Sized>(x: &T) -> String {
    format!("{x:?} ({} bytes)", std::mem::size_of_val(x))
}

fn main() {
    let d: &dyn Debug = &[1u8, 2, 3];
    println!("{}", describe(d));
    println!("{}", describe("hi"));
    println!("{}", describe(&10u16));
    assert_eq!(describe(d), "[1, 2, 3] (3 bytes)");
    assert_eq!(describe("hi"), "\"hi\" (2 bytes)");
    assert_eq!(describe(&10u16), "10 (2 bytes)");
}

// expect-stdout:
// [1, 2, 3] (3 bytes)
// "hi" (2 bytes)
// 10 (2 bytes)
