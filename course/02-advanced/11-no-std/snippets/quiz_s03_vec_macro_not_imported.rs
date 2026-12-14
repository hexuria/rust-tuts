// Lesson section 3 quiz: importing the Vec type does not import the vec! macro
// expect-error
#![no_std]
extern crate alloc;

use alloc::vec::Vec;

pub fn primes() -> Vec<u32> {
    vec![2, 3, 5, 7]
}
