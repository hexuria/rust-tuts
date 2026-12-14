// Lesson section 4: Temporaries, guards and the 2024 edition

use std::cell::RefCell;

fn main() {
    let c = RefCell::new(Vec::<i32>::new());
    let len = c.borrow().len(); // guard dropped at this ';'
    match len {
        0 => c.borrow_mut().push(1),
        _ => {}
    }
    println!("{:?}", c.borrow()); // [1]
}

// expect-stdout:
// [1]
