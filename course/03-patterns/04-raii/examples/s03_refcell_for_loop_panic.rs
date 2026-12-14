// Lesson section 3: Guards: a lifetime that is also a permission
// expect: panic

use std::cell::RefCell;

fn main() {
    let items = RefCell::new(vec![1, 2, 3]);
    for x in items.borrow().iter() {
        if *x == 2 {
            items.borrow_mut().push(20); // the Ref from borrow() is still alive
        }
    }
}
