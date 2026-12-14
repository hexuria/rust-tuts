// Lesson section 2: Trait bounds and where clauses (quiz)

use std::fmt::Display;

fn pair(a: impl Display, b: impl Display) -> String {
    format!("{a}/{b}")
}

fn main() {
    println!("{}", pair(1, "x"));
}

// expect-stdout:
// 1/x
