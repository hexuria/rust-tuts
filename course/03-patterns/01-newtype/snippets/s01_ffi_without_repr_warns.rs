// Lesson section 1: What a newtype is, and what it costs
// expect-warning: not FFI-safe

#![allow(dead_code)]
use std::ffi::{c_char, CStr};

/// A borrowed pointer to a NUL-terminated C string.
struct CPtr(*const c_char);

unsafe extern "C" {
    fn strlen(s: CPtr) -> usize;
}

fn main() {
    let s: &CStr = c"newtype";
    let n = unsafe { strlen(CPtr(s.as_ptr())) };
    println!("{n}");
}
