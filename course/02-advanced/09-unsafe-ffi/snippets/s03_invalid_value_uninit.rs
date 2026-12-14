// Lesson section 3: Uninitialised memory (the `invalid_value` lint on an uninitialised u8)
// expect-warning: the type `u8` does not permit being left uninitialized

use std::mem::MaybeUninit;

fn main() {
    let b: u8 = unsafe { MaybeUninit::uninit().assume_init() };
    println!("{b}");
}
