// Lesson section 2 quiz: sort_unstable is in core, the stable sort is not (the only error is on sort)
// expect-error: E0599
#![no_std]

pub fn smallest_first(v: &mut [u32]) {
    v.sort_unstable();
}

pub fn smallest_first_stable(v: &mut [u32]) {
    v.sort();
}
