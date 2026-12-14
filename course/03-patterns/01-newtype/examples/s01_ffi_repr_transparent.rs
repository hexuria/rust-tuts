// Lesson section 1: What a newtype is, and what it costs

#![allow(dead_code)]
use std::ffi::{c_char, CStr};

#[repr(transparent)]
struct CPtr(*const c_char);

unsafe extern "C" {
    fn strlen(s: CPtr) -> usize;
}

fn main() {
    let s: &CStr = c"newtype";
    let n = unsafe { strlen(CPtr(s.as_ptr())) };
    println!("{n}"); // 7
}

// expect-stdout:
// 7
