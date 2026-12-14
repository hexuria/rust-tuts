//! Reference solutions for the RAII exercises (lesson section 9).
//!
//! Same public API as `src/exercises.rs`. Run the tests against this file with
//! `cargo test -p patterns-04-raii --features solutions`.

/// Exercise 1: an active-requests counter.
pub mod active {
    use std::cell::Cell;

    /// While an `Active` guard is alive, the counter it points to is one higher.
    pub struct Active<'a> {
        count: &'a Cell<usize>,
    }

    impl<'a> Active<'a> {
        /// Increments the counter and returns the guard that will decrement it.
        pub fn enter(count: &'a Cell<usize>) -> Active<'a> {
            count.set(count.get() + 1);
            Active { count }
        }
    }

    impl Drop for Active<'_> {
        fn drop(&mut self) {
            self.count.set(self.count.get() - 1);
        }
    }

    /// Holds a guard for the whole call. With `bail` it returns early with the
    /// count seen inside; otherwise it returns that count times 10.
    pub fn handle(count: &Cell<usize>, bail: bool) -> usize {
        let _g = Active::enter(count);
        if bail {
            return count.get();
        }
        count.get() * 10
    }
}

/// Exercise 2: LIFO defer with a recorded log.
pub mod defer {
    use std::cell::RefCell;

    /// Runs its closure when dropped, unless cancelled.
    #[must_use = "the closure runs when this guard is dropped; bind it with let _name = ..."]
    pub struct Defer<F: FnOnce()> {
        f: Option<F>,
    }

    impl<F: FnOnce()> Defer<F> {
        /// Disarms the guard: the closure never runs.
        pub fn cancel(mut self) {
            self.f = None;
        } // self dropped here, finds None
    }

    impl<F: FnOnce()> Drop for Defer<F> {
        fn drop(&mut self) {
            if let Some(f) = self.f.take() {
                f();
            }
        }
    }

    pub fn defer<F: FnOnce()>(f: F) -> Defer<F> {
        Defer { f: Some(f) }
    }

    pub type Log = RefCell<Vec<&'static str>>;

    /// Logs "step 1".."step 3", registering a cleanup ("undo N") after each
    /// step, and fails with `Err(step)` right after step `fail_at`. On success
    /// the step 3 cleanup is cancelled; the other cleanups always run, in
    /// reverse order of registration.
    pub fn job(log: &Log, fail_at: u32) -> Result<(), u32> {
        log.borrow_mut().push("step 1");
        let _c1 = defer(|| log.borrow_mut().push("undo 1"));
        if fail_at == 1 {
            return Err(1);
        }
        log.borrow_mut().push("step 2");
        let _c2 = defer(|| log.borrow_mut().push("undo 2"));
        if fail_at == 2 {
            return Err(2);
        }
        log.borrow_mut().push("step 3");
        let c3 = defer(|| log.borrow_mut().push("undo 3"));
        if fail_at == 3 {
            return Err(3);
        }
        c3.cancel(); // step 3 needs no undo once the job succeeded
        Ok(())
    }
}

/// Exercise 3: a panic-safe map transaction.
pub mod map_tx {
    use std::collections::HashMap;

    pub struct MapTx<'a> {
        map: &'a mut HashMap<String, i32>,
        undo: Vec<(String, Option<i32>)>,
        committed: bool,
    }

    impl<'a> MapTx<'a> {
        pub fn begin(map: &'a mut HashMap<String, i32>) -> MapTx<'a> {
            MapTx {
                map,
                undo: Vec::new(),
                committed: false,
            }
        }
        pub fn set(&mut self, k: &str, v: i32) {
            let old = self.map.insert(k.to_string(), v);
            self.undo.push((k.to_string(), old));
        }
        pub fn commit(mut self) {
            self.committed = true;
        }
    }

    impl Drop for MapTx<'_> {
        fn drop(&mut self) {
            if self.committed {
                return;
            }
            // Replay in reverse, so a key set twice ends at its first old value.
            while let Some((k, old)) = self.undo.pop() {
                match old {
                    Some(v) => {
                        self.map.insert(k, v);
                    }
                    None => {
                        self.map.remove(&k);
                    }
                }
            }
        }
    }
}

/// Exercise 4: a pool lease with detach.
pub mod pool {
    use std::cell::RefCell;
    use std::ops::{Deref, DerefMut};

    pub struct Pool<T> {
        free: RefCell<Vec<T>>,
    }

    pub struct Lease<'a, T> {
        pool: &'a Pool<T>,
        // Option, so that both `drop` and `detach(mut self)` can take the item
        // out: destructuring a Drop type is E0509.
        item: Option<T>,
    }

    impl<T> Pool<T> {
        pub fn new(items: Vec<T>) -> Pool<T> {
            Pool {
                free: RefCell::new(items),
            }
        }
        /// Takes an object out of the pool, or `None` if all are leased.
        pub fn lease(&self) -> Option<Lease<'_, T>> {
            let item = self.free.borrow_mut().pop()?; // borrow ends at ';'
            Some(Lease {
                pool: self,
                item: Some(item),
            })
        }
        /// How many objects are in the pool right now.
        pub fn available(&self) -> usize {
            self.free.borrow().len()
        }
    }

    impl<T> Lease<'_, T> {
        /// Takes the object out of the pool for good.
        pub fn detach(mut self) -> T {
            self.item
                .take()
                .expect("lease always holds an item until dropped")
        }
    }

    impl<T> Deref for Lease<'_, T> {
        type Target = T;
        fn deref(&self) -> &T {
            self.item.as_ref().unwrap()
        }
    }

    impl<T> DerefMut for Lease<'_, T> {
        fn deref_mut(&mut self) -> &mut T {
            self.item.as_mut().unwrap()
        }
    }

    impl<T> Drop for Lease<'_, T> {
        fn drop(&mut self) {
            if let Some(item) = self.item.take() {
                self.pool.free.borrow_mut().push(item);
            }
        }
    }
}
