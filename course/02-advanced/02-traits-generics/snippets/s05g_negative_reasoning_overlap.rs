// Lesson section 5: Blanket impls and coherence
// expect-error: E0119

use std::fmt::Display;

trait Describe {
    fn describe(&self) -> String;
}

impl<T: Display> Describe for T {
    fn describe(&self) -> String {
        format!("<{self}>")
    }
}

impl Describe for Vec<i32> {
    fn describe(&self) -> String {
        format!("{} ints", self.len())
    }
}

fn main() {}
