// Lesson section 6: RefCell: borrow checking at runtime
// Panics with "RefCell already borrowed", also in edition 2024.
// expect: panic

use std::cell::RefCell;

fn main() {
    let c = RefCell::new(vec![1, 2, 3]);
    match c.borrow().len() {
        3 => c.borrow_mut().push(4), // panics: Ref temporary lives for the whole match
        _ => {}
    }
}
