// expect-error: E0428
// Lesson section 5: Hygiene, scoping and export
// #[macro_export] flattens to the crate root, so these two macros clash.

mod a {
    #[macro_export]
    macro_rules! same { () => { "a" }; }
}
mod b {
    #[macro_export]
    macro_rules! same { () => { "b" }; }
}
fn main() {}
