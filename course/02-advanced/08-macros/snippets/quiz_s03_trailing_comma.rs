// expect-error
// Lesson section 3: Repetition

macro_rules! strict { ($($x:expr),*) => { [$($x),*] }; }
fn main() { let _ = strict![1, 2, 3,]; }
