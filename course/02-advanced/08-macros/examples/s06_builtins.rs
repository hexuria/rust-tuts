// Lesson section 6: Built-in macros worth knowing
// include_str! reads examples/greeting.txt, next to this file.
#![allow(clippy::eq_op)] // `1 + 1 == 2` is deliberately trivial

const GREETING: &str = include_str!("greeting.txt");
macro_rules! show { ($e:expr) => { format!("{} = {:?}", stringify!($e), $e) }; }
fn main() {
    assert_eq!(stringify!(1   +   2), "1 + 2");
    assert_eq!(concat!("a", 1, 2.5, true, 'c'), "a12.5truec");
    assert_eq!(show!(2 * 21), "2 * 21 = 42");
    assert_eq!(GREETING, "hello from a file");
    assert!(matches!(Some(3), Some(n) if n > 2));
    debug_assert!(1 + 1 == 2, "never fails");
    let s = std::fmt::format(format_args!("{}-{}", 1, 2));
    assert_eq!(s, "1-2");
}
