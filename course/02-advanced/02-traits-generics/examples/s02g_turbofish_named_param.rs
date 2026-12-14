// Lesson section 2: Trait bounds and where clauses

use std::fmt::Display;

fn tag<T: Display>(label: T, x: impl Display) -> String {
    format!("{label}={x}")
}

fn main() {
    println!("{}", tag::<&str>("n", 5)); // n=5
}

// expect-stdout:
// n=5
