// Lesson section 4: Temporaries, guards and the 2024 edition
// expect: panic

use std::cell::RefCell;

fn main() {
    let c = RefCell::new(Vec::<i32>::new());
    match c.borrow().len() {
        0 => c.borrow_mut().push(1), // panics: the Ref lives for the whole match
        _ => {}
    }
    println!("{:?}", c.borrow());
}
