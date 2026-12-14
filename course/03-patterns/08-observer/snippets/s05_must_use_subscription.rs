// Lesson section 5: Subscription handles: unsubscribe on drop
// A bare `bus.subscribe(...);` statement triggers the #[must_use] warning
// (with the custom note), and rustc's help line suggests `let _ = ...`.
// expect-warning: unused `Subscription` that must be used

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

type Handler<E> = Box<dyn FnMut(&E)>;

struct Registry<E> {
    next_id: u64,
    handlers: Vec<(u64, Handler<E>)>,
}

struct Bus<E> {
    inner: Rc<RefCell<Registry<E>>>,
}

#[must_use = "dropping a Subscription unsubscribes immediately"]
struct Subscription<E> {
    id: u64,
    registry: Weak<RefCell<Registry<E>>>,
}

impl<E> Bus<E> {
    fn new() -> Self {
        let reg = Registry { next_id: 0, handlers: Vec::new() };
        Bus { inner: Rc::new(RefCell::new(reg)) }
    }
    fn subscribe(&self, f: impl FnMut(&E) + 'static) -> Subscription<E> {
        let mut reg = self.inner.borrow_mut();
        let id = reg.next_id;
        reg.next_id += 1;
        reg.handlers.push((id, Box::new(f)));
        Subscription { id, registry: Rc::downgrade(&self.inner) }
    }
    fn publish(&self, e: &E) {
        for (_, h) in self.inner.borrow_mut().handlers.iter_mut() {
            h(e);
        }
    }
    fn len(&self) -> usize {
        self.inner.borrow().handlers.len()
    }
}

impl<E> Drop for Subscription<E> {
    fn drop(&mut self) {
        if let Some(reg) = self.registry.upgrade() {
            reg.borrow_mut().handlers.retain(|(id, _)| *id != self.id);
        }
    }
}

fn main() {
    let bus = Bus::new();
    bus.subscribe(|n: &i32| println!("got {n}")); // token dropped at once
    bus.publish(&1);
    println!("subscribers: {}", bus.len());
}
