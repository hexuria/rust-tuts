// Lesson section 7: Panics must not cross extern "C" (catch_unwind at the entry point)

use std::panic::{self, AssertUnwindSafe};

fn risky(x: i32) -> i32 {
    if x < 0 { panic!("negative input") }
    x * 2
}

/// Returns 0 on success and writes the result to *out; returns -1 if Rust panicked.
///
/// # Safety
/// `out` must be valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn checked_double(x: i32, out: *mut i32) -> i32 {
    match panic::catch_unwind(AssertUnwindSafe(|| risky(x))) {
        Ok(v) => {
            // SAFETY: the C caller promises out is valid for writes.
            unsafe { out.write(v) };
            0
        }
        Err(_) => -1,
    }
}

fn main() {
    let mut out = 0;
    // SAFETY: &mut out is valid for writes.
    assert_eq!(unsafe { checked_double(21, &mut out) }, 0);
    assert_eq!(out, 42);
    // SAFETY: as above.
    assert_eq!(unsafe { checked_double(-1, &mut out) }, -1);
    println!("ok {out}");
}

// expect-stdout:
// ok 42
