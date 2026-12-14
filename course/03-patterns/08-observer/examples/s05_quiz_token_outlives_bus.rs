// Lesson section 5: Subscription handles: unsubscribe on drop
// Quiz: a token that outlives the bus.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

type Registry = Vec<(u64, Box<dyn FnMut(&i32)>)>;

struct Bus {
    inner: Rc<RefCell<Registry>>,
    next_id: u64,
}

struct Subscription {
    id: u64,
    registry: Weak<RefCell<Registry>>,
}

impl Bus {
    fn subscribe(&mut self, f: impl FnMut(&i32) + 'static) -> Subscription {
        self.next_id += 1;
        self.inner.borrow_mut().push((self.next_id, Box::new(f)));
        Subscription { id: self.next_id, registry: Rc::downgrade(&self.inner) }
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        match self.registry.upgrade() {
            Some(reg) => reg.borrow_mut().retain(|(id, _)| *id != self.id),
            None => println!("bus already gone"),
        }
    }
}

fn main() {
    let sub = {
        let mut bus = Bus { inner: Rc::new(RefCell::new(Vec::new())), next_id: 0 };
        bus.subscribe(|n| println!("{n}"))
    };
    println!("bus dropped");
    drop(sub);
}

// expect-stdout:
// bus dropped
// bus already gone
