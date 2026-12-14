// Lesson section 5: impl Trait or Box<dyn Trait>
// expect-error: E0107

use std::fmt::Display;
fn show_impl(x: &impl Display) -> String { format!("[{x}]") }
fn main() { show_impl::<u8>(&7); }
