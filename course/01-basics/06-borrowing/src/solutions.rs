//! Reference solutions for lesson 6, borrowing and references.
//!
//! Same API as `src/exercises.rs`. Run the tests against these with
//! `cargo test -p basics-06-borrowing --features solutions`.

/// Exercise 1: fix the borrow.
///
/// `i32` is `Copy`, so copy the first score out instead of borrowing it. The
/// original was E0502: the shared borrow `top` was used after the mutable
/// borrow taken by `push`.
pub fn first_then_push(mut scores: Vec<i32>, extra: i32) -> (i32, Vec<i32>) {
    let top = scores[0]; // copy the i32 out instead of borrowing
    scores.push(extra);
    (top, scores)
}

/// Exercise 2: a borrowing search.
///
/// Elision rule 2: there is exactly one input lifetime, so the output `&i32`
/// borrows from `xs`. (`xs.iter().max()` would return the *last* of several
/// equal maxima, which is why this uses a strict `>`.)
pub fn largest(xs: &[i32]) -> Option<&i32> {
    let mut best = xs.first()?;
    for x in xs {
        if x > best {
            best = x;
        }
    }
    Some(best)
}

/// Exercise 3: grow while scanning.
///
/// A `for x in v.iter()` loop that pushes is E0502: the iterator holds a shared
/// borrow of `*v` for the whole loop. Fix the length first and use indices,
/// copying each value out before pushing.
pub fn dup_evens(v: &mut Vec<i32>) {
    let n = v.len(); // only scan the original elements
    for i in 0..n {
        if v[i] % 2 == 0 {
            let x = v[i]; // copy out: the short borrow ends here
            v.push(x); // implicit reborrow of *v
        }
    }
}

/// Exercise 4: two results, one source.
///
/// Elision rule 2 assigns the lifetime of `s` to both outputs. A space is one
/// byte, so `i + 1` is always a char boundary.
pub fn split_first_word(s: &str) -> (&str, &str) {
    match s.find(' ') {
        Some(i) => (&s[..i], &s[i + 1..]),
        None => (s, ""), // "" is &'static str, which coerces to the shorter lifetime
    }
}
