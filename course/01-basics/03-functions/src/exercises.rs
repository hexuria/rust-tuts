//! Exercises for the "Functions and expressions" lesson.
//!
//! Replace each `todo!()` with your implementation, then run
//! `cargo test -p basics-03-functions`.

/// Exercise 1 (easy): expression-only max.
///
/// Return the largest of `a`, `b` and `c` using no `return`, no `mut` and no
/// standard-library helpers (`max`, `cmp`).
pub fn max3(a: i32, b: i32, c: i32) -> i32 {
    let _ = (a, b, c);
    todo!("exercise 1: max3")
}

/// Exercise 2 (medium): early returns with a diverging `else`.
///
/// Parse `"3, 4"` into `Some((3, 4))` (whitespace around each number is
/// allowed) and return `None` for anything malformed (`"3;4"`, `"x,1"`).
/// Use `let`-`else` with an early `return`.
pub fn parse_pair(s: &str) -> Option<(i32, i32)> {
    let _ = s;
    todo!("exercise 2: parse_pair with let-else")
}

/// Exercise 2, bonus: the same function written with the `?` operator.
pub fn parse_pair_q(s: &str) -> Option<(i32, i32)> {
    let _ = s;
    todo!("exercise 2 bonus: parse_pair with ?")
}

/// Exercise 3 (medium): a stateful counter closure.
///
/// Each returned counter yields 1, 2, 3, ... independently of other counters.
pub fn make_counter() -> impl FnMut() -> u32 {
    // The `||` below only exists so the stub type-checks; replace the body.
    || todo!("exercise 3: make_counter")
}

/// Exercise 4 (harder): function composition.
///
/// Return a closure computing `g(f(x))`. It must accept plain functions,
/// non-capturing closures and capturing closures alike.
pub fn compose<F, G>(f: F, g: G) -> impl Fn(i32) -> i32
where
    F: Fn(i32) -> i32,
    G: Fn(i32) -> i32,
{
    let _ = (f, g);
    |_x| todo!("exercise 4: compose")
}
