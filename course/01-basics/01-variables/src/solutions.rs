//! Reference solutions for lesson 1. Same public API as `src/exercises.rs`.

use std::sync::atomic::{AtomicU32, Ordering};

// Exercise 1

/// Converts Celsius to Fahrenheit, fixing the starting code with `let mut`.
pub fn celsius_to_fahrenheit_mut(celsius: f64) -> f64 {
    let mut fahrenheit = celsius * 9.0 / 5.0;
    fahrenheit += 32.0;
    fahrenheit
}

/// Converts Celsius to Fahrenheit, fixing the starting code with shadowing only.
#[allow(clippy::let_and_return)] // the second `let` is the point of the exercise
pub fn celsius_to_fahrenheit_shadow(celsius: f64) -> f64 {
    let fahrenheit = celsius * 9.0 / 5.0;
    let fahrenheit = fahrenheit + 32.0;
    fahrenheit
}

// Exercise 2

/// Trims `raw`, parses it as a `u16` and returns it, or `8080` if parsing fails.
pub fn port_from(raw: &str) -> u16 {
    let raw = raw.trim();
    let Ok(port) = raw.parse::<u16>() else {
        return 8080;
    };
    port
}

// Exercise 3

/// Returns `(smallest, largest)` of a non-empty slice.
pub fn min_max(xs: &[i32]) -> (i32, i32) {
    let mut lo = xs[0];
    let mut hi = xs[0];
    for &x in xs {
        // &x pattern: destructure the &i32
        if x < lo {
            lo = x;
        }
        if x > hi {
            hi = x;
        }
    }
    (lo, hi)
}

/// Formats the range of `xs` as `"lo..=hi"`.
pub fn range_label(xs: &[i32]) -> String {
    let (lo, hi) = min_max(xs);
    format!("{lo}..={hi}")
}

/// A sensor reading.
pub struct Reading {
    pub sensor: &'static str,
    pub value: f64,
    pub unit: &'static str,
}

/// Returns the `sensor` and `value` of a reading.
pub fn sensor_and_value(r: Reading) -> (&'static str, f64) {
    let Reading { sensor, value, .. } = r;
    (sensor, value)
}

// Exercise 4

/// How many times [`send_with_retries`] calls [`send`] at most.
pub const MAX_RETRIES: u32 = 3;

static REQUESTS: AtomicU32 = AtomicU32::new(0);

/// Increments the global request counter and succeeds only on every 3rd call overall.
pub fn send() -> bool {
    let n = REQUESTS.fetch_add(1, Ordering::Relaxed) + 1;
    n.is_multiple_of(3)
}

/// Total number of [`send`] calls made so far in this process.
pub fn total_requests() -> u32 {
    REQUESTS.load(Ordering::Relaxed)
}

/// Calls [`send`] until it succeeds, at most [`MAX_RETRIES`] times. Returns `(ok, attempts)`.
pub fn send_with_retries() -> (bool, u32) {
    let mut attempts = 0;
    let ok = loop {
        attempts += 1;
        if send() {
            break true;
        }
        if attempts == MAX_RETRIES {
            break false;
        }
    };
    (ok, attempts)
}
