//! Reference solutions for the Observer exercises (README section 9).
//! `cargo test -p patterns-08-observer --features solutions` runs the tests against them.

/// Exercise 1: a counting callback list with `emit(&self)`.
pub mod ex1_emitter {
    #[derive(Default)]
    pub struct Emitter {
        handlers: Vec<Box<dyn Fn(u32)>>,
    }

    impl Emitter {
        pub fn new() -> Self {
            Emitter::default()
        }

        /// Register a handler. Handlers run in registration order.
        pub fn on(&mut self, f: impl Fn(u32) + 'static) {
            self.handlers.push(Box::new(f));
        }

        /// Call every handler with `x`. Takes `&self`, so handlers are `Fn`.
        pub fn emit(&self, x: u32) {
            for h in &self.handlers {
                h(x);
            }
        }
    }
}

/// Exercise 2: weak observers with pruning.
pub mod ex2_weak {
    use std::cell::RefCell;
    use std::rc::{Rc, Weak};

    pub trait Observer {
        fn notify(&mut self, v: i32);
    }

    /// Adds up every value it is notified with.
    #[derive(Default)]
    pub struct Sum(pub i32);

    impl Observer for Sum {
        fn notify(&mut self, v: i32) {
            self.0 += v;
        }
    }

    #[derive(Default)]
    pub struct Subject {
        observers: Vec<Weak<RefCell<dyn Observer>>>,
    }

    impl Subject {
        /// Keep a `Weak` to `o`; the subject never keeps an observer alive.
        pub fn attach<O: Observer + 'static>(&mut self, o: &Rc<RefCell<O>>) {
            let w: Weak<RefCell<O>> = Rc::downgrade(o);
            self.observers.push(w);
        }

        /// Notify every live observer, prune dead ones, return how many were notified.
        pub fn emit(&mut self, v: i32) -> usize {
            let mut notified = 0;
            self.observers.retain(|w| match w.upgrade() {
                Some(o) => {
                    o.borrow_mut().notify(v);
                    notified += 1;
                    true
                }
                None => false,
            });
            notified
        }

        /// Number of entries, including dead ones not yet pruned.
        pub fn len(&self) -> usize {
            self.observers.len()
        }

        pub fn is_empty(&self) -> bool {
            self.observers.is_empty()
        }
    }
}

/// Exercise 3: subscription tokens.
pub mod ex3_tokens {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::rc::{Rc, Weak};

    type Handlers = BTreeMap<u64, Box<dyn FnMut(&str)>>;

    pub struct Bus {
        handlers: Rc<RefCell<Handlers>>,
        next_id: u64,
    }

    /// Unsubscribes its handler when dropped.
    #[must_use = "dropping a Subscription unsubscribes immediately"]
    pub struct Subscription {
        id: u64,
        handlers: Weak<RefCell<Handlers>>,
    }

    impl Bus {
        pub fn new() -> Self {
            Bus {
                handlers: Rc::new(RefCell::new(BTreeMap::new())),
                next_id: 0,
            }
        }

        pub fn subscribe(&mut self, f: impl FnMut(&str) + 'static) -> Subscription {
            let id = self.next_id;
            self.next_id += 1;
            self.handlers.borrow_mut().insert(id, Box::new(f));
            Subscription {
                id,
                handlers: Rc::downgrade(&self.handlers),
            }
        }

        /// Call every handler, in subscription order.
        pub fn publish(&self, e: &str) {
            for h in self.handlers.borrow_mut().values_mut() {
                h(e);
            }
        }

        pub fn len(&self) -> usize {
            self.handlers.borrow().len()
        }

        pub fn is_empty(&self) -> bool {
            self.handlers.borrow().is_empty()
        }
    }

    impl Default for Bus {
        fn default() -> Self {
            Bus::new()
        }
    }

    impl Drop for Subscription {
        fn drop(&mut self) {
            if let Some(h) = self.handlers.upgrade() {
                h.borrow_mut().remove(&self.id);
            }
        }
    }
}

/// Exercise 4: a re-entrancy-safe, breadth-first bus.
pub mod ex4_reentrant {
    use std::cell::{Cell, RefCell};
    use std::collections::VecDeque;
    use std::rc::Rc;

    pub type Handler<E> = Rc<dyn Fn(&Bus<E>, &E)>;

    pub struct Bus<E> {
        handlers: RefCell<Vec<Handler<E>>>,
        queue: RefCell<VecDeque<E>>,
        dispatching: Cell<bool>,
    }

    impl<E> Bus<E> {
        pub fn new() -> Self {
            Bus {
                handlers: RefCell::new(Vec::new()),
                queue: RefCell::new(VecDeque::new()),
                dispatching: Cell::new(false),
            }
        }

        /// Add a handler. Safe to call during dispatch; the new handler starts
        /// receiving from the next event.
        pub fn subscribe(&self, f: impl Fn(&Bus<E>, &E) + 'static) {
            self.handlers.borrow_mut().push(Rc::new(f));
        }

        /// Queue `e`. If no dispatch is running, deliver queued events breadth-first
        /// until the queue is empty. Safe to call from inside a handler.
        pub fn emit(&self, e: E) {
            self.queue.borrow_mut().push_back(e);
            if self.dispatching.replace(true) {
                return; // an outer emit is already draining the queue
            }
            loop {
                let next = self.queue.borrow_mut().pop_front(); // borrow ends at the semicolon
                let Some(ev) = next else { break };
                let snapshot = self.handlers.borrow().clone();
                for h in snapshot {
                    h(self, &ev);
                }
            }
            self.dispatching.set(false);
        }

        /// True while an `emit` is draining the queue.
        pub fn is_dispatching(&self) -> bool {
            self.dispatching.get()
        }
    }

    impl<E> Default for Bus<E> {
        fn default() -> Self {
            Bus::new()
        }
    }
}
