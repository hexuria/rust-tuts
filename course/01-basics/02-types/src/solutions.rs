//! Reference solutions for lesson 2. Same public API as `src/exercises.rs`.

use std::num::TryFromIntError;

// Exercise 1

/// Returns `(c, d)` where `c` is the exact sum `a + b` and `d` is `c` converted back to `u8`.
pub fn mixed_sum(a: u8, b: u32) -> (u32, Result<u8, TryFromIntError>) {
    let c = u32::from(a) + b; // lossless widening
    let d = u8::try_from(c); // Err when c > 255; `c as u8` would silently truncate
    (c, d)
}

// Exercise 2

/// Returns `part * 100 / whole`, or `None` on overflow, division by zero, or a result above 255.
pub fn percent(part: u32, whole: u32) -> Option<u8> {
    let scaled = part.checked_mul(100)?; // None on overflow
    let p = scaled.checked_div(whole)?; // None when whole == 0
    u8::try_from(p).ok() // None when p > 255
}

// Exercise 3

/// Adds up the ASCII digits in `s`, iterating over `chars()`.
pub fn digit_sum(s: &str) -> u32 {
    s.chars().filter_map(|c| c.to_digit(10)).sum()
}

/// Adds up the ASCII digits in `s`, iterating over `bytes()`.
pub fn digit_sum_bytes(s: &str) -> u32 {
    // Byte iteration is safe here: in UTF-8, bytes 0x30..=0x39 only ever mean ASCII
    // digits, because every byte of a multi-byte character is >= 0x80.
    s.bytes()
        .filter(u8::is_ascii_digit)
        .map(|b| u32::from(b - b'0'))
        .sum()
}

// Exercise 4

/// Returns the median of `xs`, ignoring NaNs, or `None` if nothing is left.
pub fn median(xs: &[f64]) -> Option<f64> {
    let mut v: Vec<f64> = xs.iter().copied().filter(|x| !x.is_nan()).collect();
    if v.is_empty() {
        return None;
    }
    v.sort_by(f64::total_cmp);
    let mid = v.len() / 2;
    if v.len() % 2 == 1 {
        Some(v[mid])
    } else {
        Some((v[mid - 1] + v[mid]) / 2.0) // mid >= 1 here, so no underflow
    }
}
