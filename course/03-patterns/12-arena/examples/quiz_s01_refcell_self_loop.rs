// Lesson section 1: Why graphs fight single ownership
// expect: panic

use std::cell::RefCell;
use std::rc::Rc;

struct Node {
    value: i32,
    next: Option<Rc<RefCell<Node>>>,
}

fn bump_next(node: &Rc<RefCell<Node>>) {
    let mut me = node.borrow_mut();
    if let Some(next) = &me.next {
        next.borrow_mut().value += 1;
    }
    me.value += 10;
}

fn main() {
    let a = Rc::new(RefCell::new(Node { value: 1, next: None }));
    a.borrow_mut().next = Some(Rc::clone(&a)); // a ring of one node
    bump_next(&a);
    println!("{}", a.borrow().value);
}
