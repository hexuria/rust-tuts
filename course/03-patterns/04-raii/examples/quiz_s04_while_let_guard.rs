// Lesson section 4: Temporaries, guards and the 2024 edition
// expect: panic

use std::cell::RefCell;

fn main() {
    let c = RefCell::new(vec![1, 2]);
    while let Some(x) = c.borrow_mut().pop() {
        println!("{x} left {}", c.borrow().len());
    }
}
