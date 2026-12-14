// Lesson section 4: Temporaries, guards and the 2024 edition

use std::cell::RefCell;

fn main() {
    let d: RefCell<Vec<i32>> = RefCell::new(vec![]);
    if let Some(first) = d.borrow().first().copied() {
        println!("first {first}");
    } else {
        d.borrow_mut().push(0); // fine in 2024: the Ref is already gone
        println!("pushed");
    }
    println!("{:?}", d.borrow());
}

// expect-stdout:
// pushed
// [0]
