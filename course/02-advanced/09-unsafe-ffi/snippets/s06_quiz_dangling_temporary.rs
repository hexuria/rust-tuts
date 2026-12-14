// Lesson section 6: Calling C from Rust (quiz: pointer into a temporary CString; running it would be UB)
// expect-warning: this creates a dangling pointer because temporary `CString` is dropped at end of statement

use std::ffi::{CString, c_char};

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
}

fn main() {
    let p = CString::new("temp").unwrap().as_ptr();
    let n = unsafe { strlen(p) };
    println!("{n}");
}
