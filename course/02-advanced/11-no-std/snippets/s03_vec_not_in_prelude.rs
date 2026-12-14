// Lesson section 3: extern crate alloc links the crate, but the core prelude has no Vec
// expect-error: E0425
#![no_std]
extern crate alloc;

pub fn total(v: &Vec<u32>) -> u32 {
    v.iter().sum()
}
