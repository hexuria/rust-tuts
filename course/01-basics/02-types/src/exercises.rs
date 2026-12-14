//! Exercises for lesson 2: basic types.
//!
//! Replace each `todo!()` with your solution, then run
//! `cargo test -p basics-02-types`.
//! The reference solutions are in `src/solutions.rs`.

#![allow(unused_variables)]

use std::num::TryFromIntError;

// ---------------------------------------------------------------------------
// Exercise 1 [Easy]: fix the mixed arithmetic
// ---------------------------------------------------------------------------
//
// This starting code does not compile (E0308, and E0277: cannot add `u32` to `u8`):
//
//     let c = a + b;
//     let d: u8 = c;
//
// Make it work *without* `as`: compute the sum exactly, and convert it back to
// `u8` so that a value that does not fit is reported instead of truncated.

/// Returns `(c, d)` where `c` is the exact sum `a + b` and `d` is `c` converted
/// back to `u8` (an error if it does not fit).
///
/// `mixed_sum(200, 1000)` is `(1200, Err(..))`; `mixed_sum(200, 55)` is `(255, Ok(255))`.
pub fn mixed_sum(a: u8, b: u32) -> (u32, Result<u8, TryFromIntError>) {
    todo!("widen `a` with From, narrow the sum with TryFrom")
}

// ---------------------------------------------------------------------------
// Exercise 2 [Medium]: overflow-proof percentage
// ---------------------------------------------------------------------------

/// Returns `part * 100 / whole`, or `None` if the multiplication overflows,
/// `whole` is 0, or the result does not fit in a `u8`.
///
/// Must behave the same in debug and release builds.
/// `percent(1, 4) == Some(25)`, `percent(5, 0) == None`, `percent(3, 1) == None`,
/// `percent(u32::MAX, 1) == None`.
pub fn percent(part: u32, whole: u32) -> Option<u8> {
    todo!("checked_mul, checked_div and u8::try_from")
}

// ---------------------------------------------------------------------------
// Exercise 3 [Medium]: digit sum, two ways
// ---------------------------------------------------------------------------

/// Adds up the ASCII digits in `s` and ignores everything else, iterating over `chars()`.
///
/// `digit_sum("a1b2c3 ٣") == 6`: the last character is an Arabic-Indic digit and
/// must not count.
pub fn digit_sum(s: &str) -> u32 {
    todo!("chars() and char::to_digit(10)")
}

/// Same as [`digit_sum`], but iterating over `bytes()`.
pub fn digit_sum_bytes(s: &str) -> u32 {
    todo!("bytes(), u8::is_ascii_digit and b - b'0'")
}

// ---------------------------------------------------------------------------
// Exercise 4 [Harder]: median of floats
// ---------------------------------------------------------------------------

/// Returns the median of `xs`, ignoring NaNs. Returns `None` if nothing is left,
/// and averages the two middle values for an even count.
///
/// `median(&[3.0, f64::NAN, 1.0, 2.0]) == Some(2.0)`,
/// `median(&[4.0, 1.0, 3.0, 2.0]) == Some(2.5)`, `median(&[f64::NAN]) == None`.
pub fn median(xs: &[f64]) -> Option<f64> {
    todo!("copy the non-NaN values into a Vec<f64>, then sort_by(f64::total_cmp)")
}
