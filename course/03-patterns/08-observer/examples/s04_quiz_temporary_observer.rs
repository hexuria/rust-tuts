// Lesson section 4: Weak references: letting observers die
// Quiz: a temporary observer dies before the first emit.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

trait Observer { fn notify(&mut self, event: &str); }

struct Panel { name: &'static str }
impl Observer for Panel {
    fn notify(&mut self, event: &str) { println!("{} got {event}", self.name); }
}
impl Drop for Panel {
    fn drop(&mut self) { println!("{} closed", self.name); }
}

#[derive(Default)]
struct Subject { observers: Vec<Weak<RefCell<dyn Observer>>> }

impl Subject {
    fn attach<O: Observer + 'static>(&mut self, o: &Rc<RefCell<O>>) {
        let weak: Weak<RefCell<O>> = Rc::downgrade(o);
        self.observers.push(weak);
    }
    fn emit(&mut self, event: &str) {
        self.observers.retain(|w| match w.upgrade() {
            Some(o) => { o.borrow_mut().notify(event); true }
            None => false,
        });
    }
}

fn main() {
    let mut subject = Subject::default();
    subject.attach(&Rc::new(RefCell::new(Panel { name: "tmp" })));
    subject.emit("hello");
    println!("live: {}", subject.observers.len());
}

// expect-stdout:
// tmp closed
// live: 0
