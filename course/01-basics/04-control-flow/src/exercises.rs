//! Exercises for the "Control flow, properly" lesson.
//!
//! Replace each `todo!()` with your implementation, then run
//! `cargo test -p basics-04-control-flow`.

/// Exercise 1 (warm-up): return -1, 0 or 1 for the sign of `n`, as an
/// `if`/`else if` expression without `return`.
pub fn sign(n: i32) -> i32 {
    let _ = n;
    todo!("exercise 1: sign with if/else")
}

/// Exercise 1, second version: the same with a `match` that uses a guard.
pub fn sign_match(n: i32) -> i32 {
    let _ = n;
    todo!("exercise 1: sign with match and a guard")
}

/// Exercise 2 (core): parse lines like `"ana: 90"` into `(name, score)`.
///
/// Skip lines without a colon or with a non-numeric score; trim spaces around
/// the name and the score. Use `let`-`else` with `continue`.
/// `parse_scores(&["ana: 90", "garbage", "bo:x", "cy :75"])` is
/// `[("ana", 90), ("cy", 75)]`.
pub fn parse_scores(lines: &[&str]) -> Vec<(String, u32)> {
    let _ = lines;
    todo!("exercise 2: parse_scores")
}

/// Exercise 3 (core): the first pair of indices `i < j` (in loop order)
/// whose values add up to `target`.
///
/// Use nested `for` loops and a labelled block with `break 'label value`
/// (no `return`, no flag variable). `two_sum(&[2, 7, 11, 15], 9)` is `Some((0, 1))`.
pub fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    let _ = (nums, target);
    todo!("exercise 3: two_sum with a labelled block")
}

/// Exercise 4 (stretch): do `()`, `[]` and `{}` nest correctly?
///
/// Other characters are ignored. `"(a[b]{c})"` is balanced; `"(]"`, `"(("`
/// and `")("` are not. Use `match` with `|` patterns, `let`-`else` and early `return`.
pub fn balanced(s: &str) -> bool {
    let _ = s;
    todo!("exercise 4: balanced")
}
