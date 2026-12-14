// Lesson section 5: Subscription handles: unsubscribe on drop
// subscribe returns a token that unsubscribes on drop.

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
    let hits = Rc::new(Cell::new(0));
    let h = hits.clone();
    let sub = bus.subscribe(move |n: &i32| h.set(h.get() + n));

    bus.publish(&5);
    println!("subscribers: {}", bus.len());
    drop(sub);
    bus.publish(&100);
    println!("hits = {}, subscribers: {}", hits.get(), bus.len());
}

// expect-stdout:
// subscribers: 1
// hits = 5, subscribers: 0
