// Lesson section 3: format! comes from alloc and must be imported
// expect-error
#![no_std]
extern crate alloc;

use alloc::string::String;

pub fn label(n: u32) -> String {
    format!("item #{n}")
}
