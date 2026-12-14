// Lesson section 6: RefCell: borrow checking at runtime

use std::cell::RefCell;
use std::rc::Rc;

type Listener = Rc<dyn Fn(&Bus, &str)>;

struct Bus {
    listeners: RefCell<Vec<Listener>>,
}

impl Bus {
    fn subscribe(&self, f: impl Fn(&Bus, &str) + 'static) {
        self.listeners.borrow_mut().push(Rc::new(f));
    }
    fn emit(&self, msg: &str) {
        // Snapshot the list (cheap Rc clones), release the borrow, then call.
        let snapshot: Vec<Listener> = self.listeners.borrow().clone();
        for l in snapshot {
            l(self, msg);
        }
    }
}

fn main() {
    let bus = Bus { listeners: RefCell::new(Vec::new()) };
    bus.subscribe(|bus, msg| {
        println!("got {msg}");
        bus.subscribe(|_, m| println!("late listener got {m}"));
    });
    bus.emit("one");
    bus.emit("two");
    println!("listeners: {}", bus.listeners.borrow().len());
}

// expect-stdout:
// got one
// got two
// late listener got two
// listeners: 3
