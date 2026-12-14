// Lesson section 6 quiz: two live borrow_mut() guards compile, then panic
// Panics with: RefCell already borrowed
// expect: panic

use std::cell::RefCell;

fn main() {
    let log = RefCell::new(Vec::<&str>::new());
    let mut g1 = log.borrow_mut();
    let mut g2 = log.borrow_mut();   // panics here
    g1.push("a");
    g2.push("b");
}
