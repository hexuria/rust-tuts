// expect-error: E0658
// Lesson section 3: Repetition
// ${count($x)} is a metavariable expression, still unstable.

macro_rules! count { ($($x:ident)*) => { ${count($x)} }; }
fn main() {
    let _ = count!(a b c);
}
