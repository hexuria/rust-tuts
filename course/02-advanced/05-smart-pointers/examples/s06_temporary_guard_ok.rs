// Lesson section 6: RefCell: borrow checking at runtime

use std::cell::RefCell;

fn main() {
    let c = RefCell::new(vec![1, 2, 3]);

    // Temporary Ref dropped at the end of the let statement: fine.
    let n = c.borrow().len();
    c.borrow_mut().push(n as i32);
    println!("{:?}", c.borrow());
}

// expect-stdout:
// [1, 2, 3, 3]
