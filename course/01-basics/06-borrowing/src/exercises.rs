//! Exercises for lesson 6, borrowing and references.
//!
//! Replace each `todo!()` and run `cargo test -p basics-06-borrowing`.
//! The reference solutions are in `src/solutions.rs`.

/// Exercise 1: fix the borrow.
///
/// Return the first score as it was *before* the push, and the vector after
/// `extra` has been pushed. `first_then_push(vec![10, 20], 30)` is
/// `(10, vec![10, 20, 30])`. Panics if `scores` is empty.
///
/// The obvious version does not compile (E0502). Make it compile without
/// moving the `push` and without cloning the vector:
///
/// ```text
/// let top = &scores[0];
/// scores.push(extra);
/// (*top, scores)
/// ```
pub fn first_then_push(mut scores: Vec<i32>, extra: i32) -> (i32, Vec<i32>) {
    let _ = (&mut scores, extra);
    todo!("exercise 1")
}

/// Exercise 2: a borrowing search.
///
/// Return a reference to the largest element of `xs`, or `None` if `xs` is
/// empty. When several elements tie for largest, return the first of them.
/// The returned reference must point into `xs` (no copy).
pub fn largest(xs: &[i32]) -> Option<&i32> {
    let _ = xs;
    todo!("exercise 2")
}

/// Exercise 3: grow while scanning.
///
/// Append a copy of every even element that was in `v` at the start, in order.
/// `[1, 2, 3, 4]` becomes `[1, 2, 3, 4, 2, 4]`. Elements appended by this
/// function are not scanned again.
pub fn dup_evens(v: &mut Vec<i32>) {
    let _ = v;
    todo!("exercise 3")
}

/// Exercise 4: two results, one source.
///
/// Split `s` at its first space: return the part before it and the part after
/// it. `"hello brave new world"` gives `("hello", "brave new world")`. A string
/// with no space gives `(s, "")`. Both results borrow from `s`.
pub fn split_first_word(s: &str) -> (&str, &str) {
    let _ = s;
    todo!("exercise 4")
}
