// Overview section 8: Macros (exercise solution)
#![allow(clippy::eq_op)] // max!(3) == 3 is the point of the test

macro_rules! max {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        let a = $x;
        let b = max!($($rest),+);
        if a > b { a } else { b }
    }};
}
fn main() {
    assert_eq!(max!(3), 3);
    assert_eq!(max!(3, 9, 2), 9);
    assert_eq!(max!(1.5, -2.0), 1.5);
    println!("ok");
}

// expect-stdout:
// ok
