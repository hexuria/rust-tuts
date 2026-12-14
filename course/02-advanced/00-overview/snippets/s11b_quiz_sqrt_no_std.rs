// Overview section 11: no_std, core and alloc (quiz)
// expect-error: E0599
#![no_std]

pub fn distance(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}
