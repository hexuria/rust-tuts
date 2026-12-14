// Lesson section 6: RefCell: borrow checking at runtime
// Panics with "RefCell already mutably borrowed".
// expect: panic

use std::cell::RefCell;

fn main() {
    let c = RefCell::new(vec![1]);
    let _a = c.borrow_mut();
    let _b = c.borrow(); // panics
}
