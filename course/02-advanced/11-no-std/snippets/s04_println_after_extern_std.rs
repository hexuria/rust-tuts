// Lesson section 4: extern crate std does not change the prelude
// expect-error
#![no_std]
extern crate std;

pub fn log(msg: &str) {
    println!("{msg}");
}
