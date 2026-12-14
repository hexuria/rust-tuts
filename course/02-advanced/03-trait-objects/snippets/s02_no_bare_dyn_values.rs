// Lesson section 2: Unsized types and fat pointers
// expect-error: E0277

use std::fmt::Debug;
fn main() {
    let b: Box<dyn Debug> = Box::new(5);
    let x: dyn Debug = *b;
}
