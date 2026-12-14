// Lesson section 2: Trait bounds and where clauses
// expect-error: E0107

use std::fmt::Display;

fn show(x: impl Display) -> String {
    x.to_string()
}

fn main() {
    println!("{}", show::<i32>(5));
}
