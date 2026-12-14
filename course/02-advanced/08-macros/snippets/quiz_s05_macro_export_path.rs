// expect-error: E0433
// Lesson section 5: Hygiene, scoping and export

mod deep {
    #[macro_export]
    macro_rules! exported { () => { "exported" }; }
}
fn main() { let _ = deep::exported!(); }
