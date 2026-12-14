// expect-error
// Lesson section 3: Repetition
// The `?` repetition operator does not take a separator.

macro_rules! opt { ($($x:ident),?) => {}; }
fn main() {}
