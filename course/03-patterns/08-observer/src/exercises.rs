//! Exercises for the Observer lesson (README section 9).
//!
//! Replace each `todo!()` and run `cargo test -p patterns-08-observer`.
//! Reference solutions: `src/solutions.rs`
//! (`cargo test -p patterns-08-observer --features solutions`).
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

/// Exercise 1 [Level 1]: a counting callback list.
///
/// `Emitter` holds `Vec<Box<dyn Fn(u32)>>`. Implement `on` and `emit(&self, x)`
/// (note: `&self`). The tests register a handler that sums into a shared total
/// and one that counts events, emit 1, 2, 3, and expect 6 and 3.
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
            todo!()
        }

        /// Call every handler with `x`. Takes `&self`, so handlers are `Fn`.
        pub fn emit(&self, x: u32) {
            todo!()
        }
    }
}

/// Exercise 2 [Level 2]: weak observers with pruning.
///
/// `Subject` holds `Vec<Weak<RefCell<dyn Observer>>>`. Implement `attach`,
/// `emit` (returns how many observers were notified, and prunes dead ones) and
/// `len`, and `Observer for Sum` (adds values up).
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
            todo!()
        }
    }

    #[derive(Default)]
    pub struct Subject {
        observers: Vec<Weak<RefCell<dyn Observer>>>,
    }

    impl Subject {
        /// Keep a `Weak` to `o`; the subject never keeps an observer alive.
        pub fn attach<O: Observer + 'static>(&mut self, o: &Rc<RefCell<O>>) {
            todo!()
        }

        /// Notify every live observer, prune dead ones, return how many were notified.
        pub fn emit(&mut self, v: i32) -> usize {
            todo!()
        }

        /// Number of entries, including dead ones not yet pruned.
        pub fn len(&self) -> usize {
            todo!()
        }

        pub fn is_empty(&self) -> bool {
            self.len() == 0
        }
    }
}

/// Exercise 3 [Level 3]: subscription tokens.
///
/// `subscribe` returns a `#[must_use]` `Subscription` that unsubscribes on drop,
/// using an id and a `Weak` back-pointer to the handler map. Handlers live in a
/// `BTreeMap<u64, _>` so notification order is subscription order. A token that
/// outlives the bus must drop without panicking.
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
            todo!()
        }

        /// Call every handler, in subscription order.
        pub fn publish(&self, e: &str) {
            todo!()
        }

        pub fn len(&self) -> usize {
            todo!()
        }

        pub fn is_empty(&self) -> bool {
            self.len() == 0
        }
    }

    impl Default for Bus {
        fn default() -> Self {
            Bus::new()
        }
    }

    impl Drop for Subscription {
        fn drop(&mut self) {
            // TODO: remove this subscription's handler, if the bus still exists.
            // (Not a `todo!()`: a panic inside `drop` during unwinding aborts the tests.)
        }
    }
}

/// Exercise 4 [Level 4]: a re-entrancy-safe, breadth-first bus.
///
/// `emit(&self, e)` may be called from inside a handler without panicking; an
/// event emitted during dispatch is delivered after the current event has reached
/// every handler. Handlers receive the bus as a parameter. Handlers may subscribe
/// new handlers during dispatch; those start receiving from the next event.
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
            todo!()
        }

        /// Queue `e`. If no dispatch is running, deliver queued events breadth-first
        /// until the queue is empty. Safe to call from inside a handler.
        pub fn emit(&self, e: E) {
            todo!()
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
