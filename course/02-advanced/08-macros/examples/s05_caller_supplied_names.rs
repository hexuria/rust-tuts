// Lesson section 5: Hygiene, scoping and export

macro_rules! make_var { ($name:ident) => { let $name = 1; }; }
macro_rules! make_fn { () => { fn helper() -> i32 { 42 } }; }
macro_rules! shadow_safe {
    ($e:expr) => {{ let x = 10; x + $e }};
}
fn main() {
    make_var!(x);
    make_fn!();
    assert_eq!(x, 1);
    assert_eq!(helper(), 42);
    // The macro's own `x` does not capture the caller's `x` inside $e.
    let x = 1;
    assert_eq!(shadow_safe!(x * 2), 12);
}
