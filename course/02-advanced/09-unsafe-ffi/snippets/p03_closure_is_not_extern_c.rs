// Primer: Closures cannot be C function pointers
// expect-error: E0308
use std::ffi::c_void;

fn main() {
    // Even a closure that captures nothing coerces only to a Rust-ABI `fn`.
    let f: extern "C" fn(i32, *mut c_void) -> i32 = |x, _| x;
    let _ = f;
}
