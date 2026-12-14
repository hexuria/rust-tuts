// Lesson section 4: 'static: the bound versus the reference
// expect-error

use std::fmt::Display;

fn boxed(s: &str) -> Box<dyn Display> {
    Box::new(s) // error: needs '1 to outlive 'static
}

fn main() {
    println!("{}", boxed("x"));
}
