// Lesson section 5: impl Trait or Box<dyn Trait>

use std::fmt::Display;

fn label(verbose: bool) -> Box<dyn Display> {
    if verbose {
        Box::new(String::from("a long label"))
    } else {
        Box::new(42)
    }
}

fn main() {
    println!("{} / {}", label(true), label(false));
}

// expect-stdout:
// a long label / 42
