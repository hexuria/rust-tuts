// Lesson section 2 quiz: abs is in core, floor is not (the only error is on floor)
// expect-error: E0599
#![no_std]

pub fn magnitude(x: f64) -> f64 {
    x.abs()
}

pub fn whole_part(x: f64) -> f64 {
    x.floor()
}
