// Overview lesson 8: Observer: callbacks, Weak and channels (quiz)
// expect: panic

use std::cell::RefCell;

fn main() {
    let listeners: RefCell<Vec<Box<dyn Fn()>>> = RefCell::new(Vec::new());
    listeners.borrow_mut().push(Box::new(|| println!("hi")));
    for f in listeners.borrow().iter() {
        f();
        listeners.borrow_mut().push(Box::new(|| println!("late")));
    }
}

// expect-stdout:
// hi
