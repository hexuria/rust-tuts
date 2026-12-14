// Overview lesson 8: Observer: callbacks, Weak and channels

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

#[derive(Default)]
struct Bus { listeners: RefCell<Vec<(u64, Box<dyn Fn(&str)>)>>, next_id: Cell<u64> }
struct Subscription { bus: Weak<Bus>, id: u64 }

impl Drop for Subscription {
    fn drop(&mut self) {
        if let Some(bus) = self.bus.upgrade() {
            bus.listeners.borrow_mut().retain(|(id, _)| *id != self.id);
        }
    }
}

fn subscribe(bus: &Rc<Bus>, f: impl Fn(&str) + 'static) -> Subscription {
    let id = bus.next_id.replace(bus.next_id.get() + 1);
    bus.listeners.borrow_mut().push((id, Box::new(f)));
    Subscription { bus: Rc::downgrade(bus), id }
}

fn emit(bus: &Bus, msg: &str) { for (_, f) in bus.listeners.borrow().iter() { f(msg) } }

fn main() {
    let bus = Rc::new(Bus::default());
    let a = subscribe(&bus, |m| println!("a got {m}"));
    {
        let _b = subscribe(&bus, |m| println!("b got {m}"));
        emit(&bus, "one"); // a got one, b got one
    }
    emit(&bus, "two"); // a got two
    drop(a);
    emit(&bus, "three"); // nothing: no listeners left
    println!("{}", bus.listeners.borrow().len()); // 0
}

// expect-stdout:
// a got one
// b got one
// a got two
// 0
