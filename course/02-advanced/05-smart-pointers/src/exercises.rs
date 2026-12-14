//! Exercises for the smart pointers lesson (README section 9).
//!
//! Replace every `todo!()`, then run `cargo test -p advanced-05-smart-pointers`.
//! The reference solutions are in `src/solutions.rs`.

// The stubs leave parameters and fields unused until you fill them in.
#![allow(unused_variables, unused_imports, dead_code)]

/// Exercise 1 (Level 1): predict the drop log.
///
/// `Guard::new(name, &log)` makes a guard whose `Drop` pushes `name` into `log`.
/// Then predict the log after this block (the tests run it):
///
/// ```text
/// let _a = Guard::new("a", &log);
/// let _ = Guard::new("b", &log);
/// let _c = Guard::new("c", &log);
/// log.borrow_mut().push("end of block");
/// ```
pub mod ex1_drop_log {
    use std::cell::RefCell;

    pub struct Guard<'a> {
        name: &'static str,
        log: &'a RefCell<Vec<&'static str>>,
    }

    impl<'a> Guard<'a> {
        pub fn new(name: &'static str, log: &'a RefCell<Vec<&'static str>>) -> Self {
            todo!()
        }
    }

    impl Drop for Guard<'_> {
        fn drop(&mut self) {
            // Push self.name into the log.
        }
    }

    /// Your prediction of the log after the block above, in order.
    pub fn predicted_log() -> Vec<&'static str> {
        todo!()
    }
}

/// Exercise 2 (Level 2): a Box-based stack with an iterator.
///
/// A singly linked list of `Option<Box<Node<T>>>` with `push`, `pop`, `peek`, `len`,
/// `is_empty` and `iter` (yielding `&T` from the top down). Dropping a stack of a million
/// elements must not overflow the stack: write an iterative `Drop`.
pub mod ex2_stack {
    struct Node<T> {
        value: T,
        next: Option<Box<Node<T>>>,
    }

    pub struct Stack<T> {
        head: Option<Box<Node<T>>>,
        len: usize,
    }

    impl<T> Default for Stack<T> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl<T> Stack<T> {
        pub fn new() -> Self {
            todo!()
        }

        pub fn push(&mut self, value: T) {
            todo!()
        }

        pub fn pop(&mut self) -> Option<T> {
            todo!()
        }

        pub fn peek(&self) -> Option<&T> {
            todo!()
        }

        pub fn len(&self) -> usize {
            todo!()
        }

        pub fn is_empty(&self) -> bool {
            todo!()
        }

        pub fn iter(&self) -> Iter<'_, T> {
            todo!()
        }
    }

    pub struct Iter<'a, T> {
        next: Option<&'a Node<T>>,
    }

    impl<'a, T> Iterator for Iter<'a, T> {
        type Item = &'a T;

        fn next(&mut self) -> Option<&'a T> {
            todo!()
        }
    }

    // TODO: add `impl<T> Drop for Stack<T>` that unlinks the nodes in a loop.
}

/// Exercise 3 (Level 3): a tree that can walk to its root.
///
/// Nodes are `Rc<RefCell<Node>>`; children are owned with `Rc`, the parent is a `Weak`.
/// `path_to_root` returns the names from a node up to the root. Dropping the root's last
/// strong handle must really free it (no cycle).
pub mod ex3_tree {
    use std::cell::RefCell;
    use std::rc::{Rc, Weak};

    pub struct Node {
        pub name: String,
        pub parent: Weak<RefCell<Node>>,
        pub children: Vec<Rc<RefCell<Node>>>,
    }

    pub fn new_node(name: &str) -> Rc<RefCell<Node>> {
        todo!()
    }

    pub fn add_child(parent: &Rc<RefCell<Node>>, child: Rc<RefCell<Node>>) {
        todo!()
    }

    pub fn path_to_root(node: &Rc<RefCell<Node>>) -> Vec<String> {
        todo!()
    }
}

/// Exercise 4 (Level 4): memoization behind `&self`.
///
/// `get(&self, n)` caches results in a `RefCell<HashMap<u64, u64>>` and counts actual
/// computations in a `Cell<u32>`. Each `n` must be computed at most once. The one-liner
/// `*self.cache.borrow_mut().entry(n).or_insert_with(|| self.get(n - 1) + self.get(n - 2))`
/// compiles, then panics with `RefCell already borrowed`.
pub mod ex4_memo {
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;

    pub struct Fib {
        cache: RefCell<HashMap<u64, u64>>,
        computed: Cell<u32>,
    }

    impl Default for Fib {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Fib {
        pub fn new() -> Self {
            todo!()
        }

        /// How many values have actually been computed (cache misses for `n >= 2`).
        pub fn computed(&self) -> u32 {
            todo!()
        }

        pub fn get(&self, n: u64) -> u64 {
            todo!()
        }
    }
}
