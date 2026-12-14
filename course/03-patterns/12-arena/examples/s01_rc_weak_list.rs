// Lesson section 1: Why graphs fight single ownership

use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    value: i32,
    next: Option<Rc<RefCell<Node>>>,
    prev: Option<Weak<RefCell<Node>>>,
}

struct List {
    head: Option<Rc<RefCell<Node>>>,
    tail: Option<Rc<RefCell<Node>>>,
}

impl List {
    fn push_back(&mut self, value: i32) {
        let node = Rc::new(RefCell::new(Node { value, next: None, prev: None }));
        match self.tail.take() {
            Some(old) => {
                node.borrow_mut().prev = Some(Rc::downgrade(&old));
                old.borrow_mut().next = Some(Rc::clone(&node));
            }
            None => self.head = Some(Rc::clone(&node)),
        }
        self.tail = Some(node);
    }

    fn values_backward(&self) -> Vec<i32> {
        let mut out = Vec::new();
        let mut cur = self.tail.clone();
        while let Some(node) = cur {
            out.push(node.borrow().value);
            cur = node.borrow().prev.as_ref().and_then(Weak::upgrade);
        }
        out
    }
}

fn main() {
    let mut list = List { head: None, tail: None };
    for v in [1, 2, 3] {
        list.push_back(v);
    }
    println!("{:?}", list.values_backward());
    let head = list.head.as_ref().unwrap();
    println!("head: strong {}, weak {}", Rc::strong_count(head), Rc::weak_count(head));
    println!("RefCell<Node>: {} bytes", std::mem::size_of::<RefCell<Node>>());
}

// expect-stdout:
// [3, 2, 1]
// head: strong 1, weak 1
// RefCell<Node>: 32 bytes
