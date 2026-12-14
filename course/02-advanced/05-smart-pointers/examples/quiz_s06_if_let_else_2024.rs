// Lesson section 6: RefCell: borrow checking at runtime
// Edition 2024: prints [0]. Built with --edition 2021 it panics with "RefCell already borrowed".

use std::cell::RefCell;

fn main() {
    let c: RefCell<Vec<i32>> = RefCell::new(vec![]);
    if let Some(x) = c.borrow().first() {
        println!("first {x}");
    } else {
        c.borrow_mut().push(0);
    }
    println!("{:?}", c.borrow());
}

// expect-stdout:
// [0]
