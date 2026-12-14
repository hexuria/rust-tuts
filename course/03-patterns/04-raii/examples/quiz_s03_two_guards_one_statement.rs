// Lesson section 3: Guards: a lifetime that is also a permission
// expect: panic

use std::cell::RefCell;

fn main() {
    let c = RefCell::new(vec![1, 2]);
    println!("{}", c.borrow().len() + c.borrow_mut().len());
}
