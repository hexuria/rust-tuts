// expect-error
// Lesson section 5: Hygiene, scoping and export
// macro_rules! scope is textual: a macro cannot be used above its definition.

fn main() {
    let _ = early!();
}
macro_rules! early { () => { 1 }; }
