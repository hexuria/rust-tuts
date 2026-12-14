// expect-error
// Lesson section 3: Repetition
// A repeated variable used outside its repetition.

macro_rules! first { ($($x:ident),*) => { $x }; }
fn main() {
    let a = 1;
    let _ = first!(a);
}
