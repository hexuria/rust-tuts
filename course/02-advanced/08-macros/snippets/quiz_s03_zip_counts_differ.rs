// expect-error
// Lesson section 3: Repetition

macro_rules! zip { ($($a:ident),* ; $($b:ident),*) => { [$(($a, $b)),*] }; }
fn main() { let (x, y, z, p, q) = (1, 2, 3, 4, 5); let _ = zip!(x, y ; p, q, z); }
