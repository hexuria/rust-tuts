// Lesson section 2: Fragment specifiers and follow sets

macro_rules! is_any { ($v:expr, $($p:pat_param)|+) => { matches!($v, $($p)|+) }; }
macro_rules! is_pat { ($v:expr, $p:pat) => { matches!($v, $p) }; }
fn main() {
    assert!(is_any!(3, 1 | 2 | 3));
    assert!(is_pat!(3, 1 | 2 | 3));
    assert!(!is_pat!(4, 1..=3));
    println!("ok");
}

// expect-stdout:
// ok
