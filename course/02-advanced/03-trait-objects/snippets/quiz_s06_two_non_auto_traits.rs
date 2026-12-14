// Lesson section 6: Object lifetimes and auto traits
// expect-error: E0225

use std::fmt::{Debug, Display};
fn show(x: &(dyn Display + Debug)) -> String { format!("{x} {x:?}") }
fn main() { println!("{}", show(&1)); }
