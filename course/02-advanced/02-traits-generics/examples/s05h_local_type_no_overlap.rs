// Lesson section 5: Blanket impls and coherence

use std::fmt::Display;

trait Describe {
    fn describe(&self) -> String;
}

impl<T: Display> Describe for T {
    fn describe(&self) -> String {
        format!("<{self}>")
    }
}

struct Ints(Vec<i32>);

impl Describe for Ints {
    fn describe(&self) -> String {
        format!("{} ints", self.0.len())
    }
}

fn main() {
    println!("{} {}", 5.describe(), Ints(vec![1, 2]).describe()); // <5> 2 ints
}

// expect-stdout:
// <5> 2 ints
