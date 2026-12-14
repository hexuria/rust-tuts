// Lesson section 2: f64::sqrt is defined in std, not in core
// expect-error: E0599
#![no_std]

pub fn hypot(a: f64, b: f64) -> f64 {
    (a * a + b * b).sqrt()
}
