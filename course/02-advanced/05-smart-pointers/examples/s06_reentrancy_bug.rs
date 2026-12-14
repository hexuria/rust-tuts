// Lesson section 6: RefCell: borrow checking at runtime
// expect: panic
// expect-stdout:
// got hello

use std::cell::RefCell;
struct Bus {
    listeners: RefCell<Vec<Box<dyn Fn(&Bus, &str)>>>,
}

impl Bus {
    fn subscribe(&self, f: impl Fn(&Bus, &str) + 'static) {
        self.listeners.borrow_mut().push(Box::new(f));
    }
    fn emit(&self, msg: &str) {
        // The Ref guard lives for the whole loop...
        for l in self.listeners.borrow().iter() {
            l(self, msg); // ...so a listener that subscribes panics.
        }
    }
}

fn main() {
    let bus = Bus { listeners: RefCell::new(Vec::new()) };
    bus.subscribe(|bus, msg| {
        println!("got {msg}");
        bus.subscribe(|_, m| println!("late listener got {m}"));
    });
    bus.emit("hello");
}
