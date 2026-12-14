// Lesson section 2: Trait bounds and where clauses (quiz)
// expect-error: E0308
// With one named parameter, both arguments must have the same type.

use std::fmt::Display;

fn pair<T: Display>(a: T, b: T) -> String {
    format!("{a}/{b}")
}

fn main() {
    println!("{}", pair(1, "x"));
}
