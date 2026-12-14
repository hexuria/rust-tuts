// Lesson section 4: Weak references: letting observers die
// The subject keeps Weak observers and prunes dead ones.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

trait Observer {
    fn notify(&mut self, event: &str);
}

struct Panel {
    name: &'static str,
}

impl Observer for Panel {
    fn notify(&mut self, event: &str) {
        println!("{} got {event}", self.name);
    }
}

impl Drop for Panel {
    fn drop(&mut self) {
        println!("{} closed", self.name);
    }
}

#[derive(Default)]
struct Subject {
    observers: Vec<Weak<RefCell<dyn Observer>>>,
}

impl Subject {
    fn attach<O: Observer + 'static>(&mut self, o: &Rc<RefCell<O>>) {
        let weak: Weak<RefCell<O>> = Rc::downgrade(o);
        self.observers.push(weak); // coerces to Weak<RefCell<dyn Observer>>
    }
    fn emit(&mut self, event: &str) {
        self.observers.retain(|w| match w.upgrade() {
            Some(o) => {
                o.borrow_mut().notify(event);
                true
            }
            None => false, // the observer was dropped: prune it
        });
    }
}

fn main() {
    let mut subject = Subject::default();
    let a = Rc::new(RefCell::new(Panel { name: "a" }));
    let b = Rc::new(RefCell::new(Panel { name: "b" }));
    subject.attach(&a);
    subject.attach(&b);

    subject.emit("first");
    drop(b);
    subject.emit("second");
    println!("live observers: {}", subject.observers.len());
}

// expect-stdout:
// a got first
// b got first
// b closed
// a got second
// live observers: 1
// a closed
