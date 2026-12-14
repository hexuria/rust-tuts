// Lesson section 6: RefCell: borrow checking at runtime
// expect: panic
// Panics with "RefCell already borrowed".

use std::cell::RefCell;
fn main() {
    let c = RefCell::new(vec![1]);
    let _a = c.borrow_mut();
    let _b = c.borrow_mut(); // panics
}
