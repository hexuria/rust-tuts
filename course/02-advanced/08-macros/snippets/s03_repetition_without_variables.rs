// expect-error
// Lesson section 3: Repetition
// A transcriber repetition that contains no repeated variable.

macro_rules! units { ($($x:ident),*) => { [$( () ),*] }; }
fn main() {
    let _ = units!(a, b);
}
