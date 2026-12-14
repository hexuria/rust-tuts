// Lesson section 8: Real-world shapes, and choosing
// A hand-rolled push-based signal.

use std::cell::RefCell;
use std::rc::Rc;

struct Signal<T> {
    value: RefCell<T>,
    subscribers: RefCell<Vec<Rc<dyn Fn(&T)>>>,
}

impl<T: Clone> Signal<T> {
    fn new(v: T) -> Rc<Self> {
        Rc::new(Signal { value: RefCell::new(v), subscribers: RefCell::new(Vec::new()) })
    }
    fn get(&self) -> T {
        self.value.borrow().clone()
    }
    fn subscribe(&self, f: impl Fn(&T) + 'static) {
        self.subscribers.borrow_mut().push(Rc::new(f));
    }
    fn set(&self, v: T) {
        *self.value.borrow_mut() = v.clone();
        let subs = self.subscribers.borrow().clone(); // snapshot, see section 3
        for s in subs {
            s(&v);
        }
    }
}

fn main() {
    let count = Signal::new(1);
    let doubled = Signal::new(count.get() * 2);

    // A derived signal: count pushes into doubled.
    let d = Rc::clone(&doubled);
    count.subscribe(move |c| d.set(c * 2));
    // An "effect".
    doubled.subscribe(|v| println!("doubled is now {v}"));

    count.set(5);
    count.set(6);
    println!("final: {} {}", count.get(), doubled.get());
}

// expect-stdout:
// doubled is now 10
// doubled is now 12
// final: 6 12
