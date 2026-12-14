// Lesson section 6: RefCell: borrow checking at runtime

use std::cell::RefCell;

fn main() {
    let c = RefCell::new(vec![1, 2, 3]);
    let last = c.borrow().last().copied(); // Ref dropped at the semicolon
    if let Some(last) = last {
        c.borrow_mut().push(last + 1);
    }
    println!("{:?}", c.borrow());
}

// expect-stdout:
// [1, 2, 3, 4]
