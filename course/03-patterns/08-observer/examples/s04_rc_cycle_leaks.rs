// Lesson section 4: Weak references: letting observers die
// Subject and observer hold strong Rcs to each other: nothing is dropped.

#![allow(dead_code)]
use std::cell::RefCell;
use std::rc::Rc;

struct Subject {
    observers: Vec<Rc<RefCell<Watcher>>>,
}

struct Watcher {
    subject: Rc<RefCell<Subject>>,
}

impl Drop for Subject {
    fn drop(&mut self) {
        println!("drop subject");
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        println!("drop watcher");
    }
}

fn main() {
    let subject = Rc::new(RefCell::new(Subject { observers: vec![] }));
    let watcher = Rc::new(RefCell::new(Watcher { subject: subject.clone() }));
    subject.borrow_mut().observers.push(watcher.clone());

    println!("subject strong = {}", Rc::strong_count(&subject));
    println!("watcher strong = {}", Rc::strong_count(&watcher));
    drop(watcher);
    drop(subject);
    println!("end of main");
}

// expect-stdout:
// subject strong = 2
// watcher strong = 2
// end of main
