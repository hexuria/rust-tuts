//! Exercises for lesson 1: variables, mutability, shadowing and constants.
//!
//! Replace each `todo!()` with your solution, then run
//! `cargo test -p basics-01-variables`.
//! The reference solutions are in `src/solutions.rs`.

#![allow(unused_variables)]

// ---------------------------------------------------------------------------
// Exercise 1 [Easy]: fix the conversion
// ---------------------------------------------------------------------------
//
// This starting code fails with E0384 (`fahrenheit` is assigned twice):
//
//     let fahrenheit = celsius * 9.0 / 5.0;
//     fahrenheit += 32.0;
//     fahrenheit
//
// Fix it twice: once with `mut`, once with shadowing only.

/// Converts Celsius to Fahrenheit, fixing the starting code with `let mut`.
///
/// `celsius_to_fahrenheit_mut(21.5)` is `70.7` (up to float rounding).
pub fn celsius_to_fahrenheit_mut(celsius: f64) -> f64 {
    todo!("fix the starting code with `let mut`")
}

/// Converts Celsius to Fahrenheit, fixing the starting code with shadowing only
/// (no `mut` anywhere).
pub fn celsius_to_fahrenheit_shadow(celsius: f64) -> f64 {
    todo!("fix the starting code with a second `let fahrenheit = ...`")
}

// ---------------------------------------------------------------------------
// Exercise 2 [Medium]: parse a port with shadowing and `let ... else`
// ---------------------------------------------------------------------------

/// Trims `raw`, parses it as a `u16` and returns it, or `8080` if parsing fails.
///
/// Reuse the name `raw` for the trimmed value (shadowing) and use
/// `let ... else` rather than `match`.
///
/// `" 3000 "` gives 3000; `"http"` and `"70000"` give 8080.
pub fn port_from(raw: &str) -> u16 {
    todo!("shadow `raw` with its trimmed value, then use let-else")
}

// ---------------------------------------------------------------------------
// Exercise 3 [Medium]: destructure results
// ---------------------------------------------------------------------------

/// Returns `(smallest, largest)` of a non-empty slice.
///
/// `min_max(&[4, -2, 9, 0])` is `(-2, 9)`. You may assume `xs` is not empty.
pub fn min_max(xs: &[i32]) -> (i32, i32) {
    todo!("two `let mut` accumulators and a `for &x in xs` loop")
}

/// Formats the range of `xs` as `"lo..=hi"`, e.g. `"-2..=9"` for `[4, -2, 9, 0]`.
///
/// Destructure the result of [`min_max`] into `lo` and `hi` in one `let`.
pub fn range_label(xs: &[i32]) -> String {
    todo!("let (lo, hi) = min_max(xs);")
}

/// A sensor reading.
pub struct Reading {
    pub sensor: &'static str,
    pub value: f64,
    pub unit: &'static str,
}

/// Returns the `sensor` and `value` of a reading.
///
/// Pull both fields out in one `let` with field shorthand, ignoring `unit` with `..`.
pub fn sensor_and_value(r: Reading) -> (&'static str, f64) {
    todo!("destructure `r` with field shorthand and `..`")
}

// ---------------------------------------------------------------------------
// Exercise 4 [Harder]: retry loop with a constant and a global counter
// ---------------------------------------------------------------------------
//
// Declare a global request counter here, without `static mut` and without
// `unsafe` (hint: `std::sync::atomic::AtomicU32`).

/// How many times [`send_with_retries`] calls [`send`] at most.
pub const MAX_RETRIES: u32 = 3;

/// Increments the global request counter and succeeds only on every 3rd call
/// overall (calls 3, 6, 9, ...).
pub fn send() -> bool {
    todo!("fetch_add on the global counter; fetch_add returns the previous value")
}

/// Total number of [`send`] calls made so far in this process.
pub fn total_requests() -> u32 {
    todo!("load the global counter")
}

/// Calls [`send`] until it succeeds, at most [`MAX_RETRIES`] times, using
/// `loop` with `break`-with-value. Returns `(ok, attempts)`.
///
/// On a fresh counter this returns `(true, 3)`, and `total_requests()` is then 3.
pub fn send_with_retries() -> (bool, u32) {
    todo!("a `let mut attempts` counter and `let ok = loop ...` with `break true` / `break false`")
}
