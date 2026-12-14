// Lesson section 4: unsafe extern blocks, with safe and unsafe items

use std::ffi::{c_char, c_double, c_int};

unsafe extern "C" {
    // `safe fn`: we promise sqrt is sound for every possible f64 (NaN in, NaN out).
    pub safe fn sqrt(x: c_double) -> c_double;
    // abs(INT_MIN) is undefined behaviour in C, so it must NOT be declared safe.
    pub unsafe fn abs(x: c_int) -> c_int;
    fn strlen(s: *const c_char) -> usize; // no qualifier: unsafe
}

fn main() {
    let r = sqrt(2.0); // no unsafe block needed
    let s = c"hello";
    // SAFETY: -7 is not INT_MIN; s is a valid NUL-terminated string.
    let (a, len) = unsafe { (abs(-7), strlen(s.as_ptr())) };
    println!("{r:.4} {a} {len}");
}

// expect-stdout:
// 1.4142 7 5
