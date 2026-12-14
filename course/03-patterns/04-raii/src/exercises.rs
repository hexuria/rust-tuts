//! RAII exercises (lesson section 9).
//!
//! Replace every `todo!()` (and fill in the empty `drop` bodies) and run
//! `cargo test -p patterns-04-raii`. Reference solutions: `src/solutions.rs`.
//!
//! The `drop` bodies are left empty rather than `todo!()`: a destructor that
//! panics while a test is already panicking aborts the whole test binary.

// Stubs leave fields and arguments unused until you fill them in.
#![allow(dead_code, unused_variables)]

/// Exercise 1: an active-requests counter.
///
/// `Active::enter(&cell)` increments the counter and returns the guard;
/// dropping the guard decrements it. The count must be right inside nested
/// scopes and after an early return from a function.
pub mod active {
    use std::cell::Cell;

    /// While an `Active` guard is alive, the counter it points to is one higher.
    pub struct Active<'a> {
        count: &'a Cell<usize>,
    }

    impl<'a> Active<'a> {
        /// Increments the counter and returns the guard that will decrement it.
        pub fn enter(count: &'a Cell<usize>) -> Active<'a> {
            todo!()
        }
    }

    impl Drop for Active<'_> {
        fn drop(&mut self) {
            // TODO
        }
    }

    /// Holds a guard for the whole call. With `bail` it returns early with the
    /// count seen inside; otherwise it returns that count times 10.
    pub fn handle(count: &Cell<usize>, bail: bool) -> usize {
        todo!()
    }
}

/// Exercise 2: LIFO defer with a recorded log.
///
/// `defer(f)` returns a guard that runs `f` on drop; `cancel(self)` disarms it.
/// `job` logs "step 1".."step 3", registering a cleanup ("undo N") after each
/// step, and fails with `Err(step)` right after step `fail_at`. On success the
/// step 3 cleanup is cancelled; the other cleanups always run, in reverse
/// order of registration.
pub mod defer {
    use std::cell::RefCell;

    /// Runs its closure when dropped, unless cancelled.
    // TODO: `drop` gets `&mut self`, but calling an FnOnce needs ownership.
    // You will probably want to change this field.
    #[must_use = "the closure runs when this guard is dropped; bind it with let _name = ..."]
    pub struct Defer<F: FnOnce()> {
        f: F,
    }

    impl<F: FnOnce()> Defer<F> {
        /// Disarms the guard: the closure never runs.
        pub fn cancel(self) {
            todo!()
        }
    }

    impl<F: FnOnce()> Drop for Defer<F> {
        fn drop(&mut self) {
            // TODO
        }
    }

    pub fn defer<F: FnOnce()>(f: F) -> Defer<F> {
        todo!()
    }

    pub type Log = RefCell<Vec<&'static str>>;

    pub fn job(log: &Log, fail_at: u32) -> Result<(), u32> {
        todo!()
    }
}

/// Exercise 3: a panic-safe map transaction.
///
/// `MapTx` changes the map eagerly. `commit(self)` keeps the changes. On drop
/// without commit, every key touched is restored to its previous value, or
/// removed if it did not exist before, including when a panic unwinds through
/// the transaction.
pub mod map_tx {
    use std::collections::HashMap;

    pub struct MapTx<'a> {
        map: &'a mut HashMap<String, i32>,
        // TODO: what do you need to remember to undo the changes?
    }

    impl<'a> MapTx<'a> {
        pub fn begin(map: &'a mut HashMap<String, i32>) -> MapTx<'a> {
            todo!()
        }
        pub fn set(&mut self, k: &str, v: i32) {
            todo!()
        }
        pub fn commit(self) {
            todo!()
        }
    }

    impl Drop for MapTx<'_> {
        fn drop(&mut self) {
            // TODO
        }
    }
}

/// Exercise 4: a pool lease with detach.
///
/// `Pool::lease` hands out an object wrapped in a `Lease` that derefs
/// (mutably) to it and puts it back in the pool on drop. `Lease::detach(self)`
/// takes the object out of the pool permanently. `detach` must compile despite
/// `Lease` implementing `Drop`, and the pool's `RefCell` must never stay
/// borrowed while a lease is alive.
pub mod pool {
    use std::cell::RefCell;
    use std::ops::{Deref, DerefMut};

    pub struct Pool<T> {
        free: RefCell<Vec<T>>,
    }

    pub struct Lease<'a, T> {
        pool: &'a Pool<T>,
        // TODO: hold the leased object
    }

    impl<T> Pool<T> {
        pub fn new(items: Vec<T>) -> Pool<T> {
            Pool {
                free: RefCell::new(items),
            }
        }
        /// Takes an object out of the pool, or `None` if all are leased.
        pub fn lease(&self) -> Option<Lease<'_, T>> {
            todo!()
        }
        /// How many objects are in the pool right now.
        pub fn available(&self) -> usize {
            todo!()
        }
    }

    impl<T> Lease<'_, T> {
        /// Takes the object out of the pool for good.
        pub fn detach(self) -> T {
            todo!()
        }
    }

    impl<T> Deref for Lease<'_, T> {
        type Target = T;
        fn deref(&self) -> &T {
            todo!()
        }
    }

    impl<T> DerefMut for Lease<'_, T> {
        fn deref_mut(&mut self) -> &mut T {
            todo!()
        }
    }

    impl<T> Drop for Lease<'_, T> {
        fn drop(&mut self) {
            // TODO
        }
    }
}
