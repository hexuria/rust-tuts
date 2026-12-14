// Lesson section 6: Calling C from Rust (strlen, strdup and free from the C library)

use std::ffi::{CStr, CString, c_char, c_void};

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
    fn strdup(s: *const c_char) -> *mut c_char; // returns malloc'd memory
    fn free(p: *mut c_void);
}

fn main() {
    // A C string literal is a &'static CStr with a trailing NUL added.
    let lit: &'static CStr = c"hi there";
    println!("{} {}", lit.to_bytes().len(), lit.to_bytes_with_nul().len());

    // Owned C string built at runtime.
    let owned = CString::new("from Rust").unwrap();
    // SAFETY: owned is NUL-terminated and outlives the call.
    let n = unsafe { strlen(owned.as_ptr()) };
    println!("{n}");

    // Interior NUL bytes are rejected.
    let bad = CString::new("a\0b");
    println!("{}", bad.is_err());

    // C allocates, so C must free.
    // SAFETY: lit is a valid C string; strdup returns a fresh malloc'd copy or null.
    let copy = unsafe { strdup(lit.as_ptr()) };
    assert!(!copy.is_null());
    // SAFETY: copy is a valid NUL-terminated string until we free it.
    let text = unsafe { CStr::from_ptr(copy) }.to_string_lossy().into_owned();
    // SAFETY: copy came from malloc (via strdup) and is freed once, after its last use.
    unsafe { free(copy.cast()) };
    println!("{text}");
}

// expect-stdout:
// 8 9
// 9
// true
// hi there
