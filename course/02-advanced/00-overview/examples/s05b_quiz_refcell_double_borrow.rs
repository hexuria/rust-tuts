// Overview section 5: Smart pointers and interior mutability (quiz)
// expect: panic

use std::cell::RefCell;
fn main() {
    let c = RefCell::new(5);
    let a = c.borrow_mut();
    let b = c.borrow_mut();
    println!("{a} {b}");
}
