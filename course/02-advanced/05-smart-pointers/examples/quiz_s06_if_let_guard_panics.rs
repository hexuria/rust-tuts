// Lesson section 6: RefCell: borrow checking at runtime
// Panics with "RefCell already borrowed".
// expect: panic

use std::cell::RefCell;

fn main() {
    let c = RefCell::new(vec![1, 2, 3]);
    // The Ref from c.borrow() lives until the end of the whole `if let`
    // body, so the borrow_mut inside the body panics.
    if let Some(last) = c.borrow().last() {
        c.borrow_mut().push(*last + 1);
    }
}
