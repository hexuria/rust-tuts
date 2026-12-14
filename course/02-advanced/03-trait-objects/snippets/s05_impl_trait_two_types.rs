// Lesson section 5: impl Trait or Box<dyn Trait>
// expect-error: E0308

use std::fmt::Display;

fn label(verbose: bool) -> impl Display {
    if verbose {
        String::from("a long label")
    } else {
        42
    }
}
fn main() { println!("{}", label(true)); }
