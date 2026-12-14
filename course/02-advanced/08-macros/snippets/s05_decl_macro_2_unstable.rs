// expect-error: E0658
// Lesson section 5: Hygiene, scoping and export
// Declarative macros 2.0 are unstable.

pub macro m() { 1 }
fn main() {}
