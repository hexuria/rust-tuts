// Primer: Before the exercises
// expect-error: E0310
use std::cell::RefCell;
use std::rc::{Rc, Weak};

trait Observer {
    fn notify(&mut self, v: i32);
}

#[derive(Default)]
struct Subject {
    observers: Vec<Weak<RefCell<dyn Observer>>>,
}

impl Subject {
    fn attach<O: Observer>(&mut self, o: &Rc<RefCell<O>>) {
        let w: Weak<RefCell<O>> = Rc::downgrade(o);
        self.observers.push(w);
    }
}

fn main() {
    let s = Subject::default();
    println!("{}", s.observers.len());
}
