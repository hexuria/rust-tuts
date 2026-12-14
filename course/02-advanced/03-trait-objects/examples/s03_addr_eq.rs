// Lesson section 3: Inside the vtable

use std::fmt::Debug;

fn main() {
    let x = 5u32;
    let a: &dyn Debug = &x;
    let b: &dyn Debug = &x;
    assert!(std::ptr::addr_eq(a, b)); // compares addresses only, ignores the vtable
}
