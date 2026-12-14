//! Reference solutions for the smart pointers exercises (lesson section 9).
//!
//! Same public API as `src/exercises.rs`; the tests in `tests/exercises.rs` run against both.

/// Exercise 1: a guard that records its name in a shared log when it is dropped.
pub mod ex1_drop_log {
    use std::cell::RefCell;

    pub struct Guard<'a> {
        name: &'static str,
        log: &'a RefCell<Vec<&'static str>>,
    }

    impl<'a> Guard<'a> {
        pub fn new(name: &'static str, log: &'a RefCell<Vec<&'static str>>) -> Self {
            Guard { name, log }
        }
    }

    impl Drop for Guard<'_> {
        fn drop(&mut self) {
            self.log.borrow_mut().push(self.name);
        }
    }

    /// The prediction for the block in the README:
    /// `b` is bound to `_`, so it drops at its own statement; the marker goes in next;
    /// then the named locals drop in reverse declaration order, `c` before `a`.
    pub fn predicted_log() -> Vec<&'static str> {
        vec!["b", "end of block", "c", "a"]
    }
}

/// Exercise 2: a singly linked stack of `Option<Box<Node<T>>>`.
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
            Stack { head: None, len: 0 }
        }

        pub fn push(&mut self, value: T) {
            let old = self.head.take();
            self.head = Some(Box::new(Node { value, next: old }));
            self.len += 1;
        }

        pub fn pop(&mut self) -> Option<T> {
            self.head.take().map(|boxed| {
                let node = *boxed; // move the Node out of its Box
                self.head = node.next;
                self.len -= 1;
                node.value
            })
        }

        pub fn peek(&self) -> Option<&T> {
            self.head.as_deref().map(|n| &n.value)
        }

        pub fn len(&self) -> usize {
            self.len
        }

        pub fn is_empty(&self) -> bool {
            self.head.is_none()
        }

        /// Iterates from the top of the stack to the bottom.
        pub fn iter(&self) -> Iter<'_, T> {
            Iter {
                next: self.head.as_deref(),
            }
        }
    }

    pub struct Iter<'a, T> {
        next: Option<&'a Node<T>>,
    }

    impl<'a, T> Iterator for Iter<'a, T> {
        type Item = &'a T;

        fn next(&mut self) -> Option<&'a T> {
            self.next.map(|node| {
                self.next = node.next.as_deref();
                &node.value
            })
        }
    }

    impl<T> Drop for Stack<T> {
        // Iterative drop: the default recursive drop of a long chain of
        // Boxes would recurse once per node and can overflow the stack.
        fn drop(&mut self) {
            let mut cur = self.head.take();
            while let Some(mut node) = cur {
                cur = node.next.take();
            }
        }
    }
}

/// Exercise 3: a tree whose nodes point to their parent with `Weak`.
pub mod ex3_tree {
    use std::cell::RefCell;
    use std::rc::{Rc, Weak};

    pub struct Node {
        pub name: String,
        pub parent: Weak<RefCell<Node>>,
        pub children: Vec<Rc<RefCell<Node>>>,
    }

    pub fn new_node(name: &str) -> Rc<RefCell<Node>> {
        Rc::new(RefCell::new(Node {
            name: name.to_string(),
            parent: Weak::new(),
            children: vec![],
        }))
    }

    pub fn add_child(parent: &Rc<RefCell<Node>>, child: Rc<RefCell<Node>>) {
        child.borrow_mut().parent = Rc::downgrade(parent);
        parent.borrow_mut().children.push(child);
    }

    /// The names from `node` up to the root, `node` first.
    pub fn path_to_root(node: &Rc<RefCell<Node>>) -> Vec<String> {
        let mut path = vec![node.borrow().name.clone()];
        let mut cur = node.borrow().parent.upgrade();
        while let Some(n) = cur {
            path.push(n.borrow().name.clone());
            cur = n.borrow().parent.upgrade();
        }
        path
    }
}

/// Exercise 4: memoized Fibonacci behind `&self`.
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
            Fib {
                cache: RefCell::new(HashMap::new()),
                computed: Cell::new(0),
            }
        }

        /// How many values have actually been computed (cache misses for `n >= 2`).
        pub fn computed(&self) -> u32 {
            self.computed.get()
        }

        pub fn get(&self, n: u64) -> u64 {
            if n < 2 {
                return n;
            }
            // Short shared borrow: the Ref is dropped at the end of the `if let`.
            if let Some(&v) = self.cache.borrow().get(&n) {
                return v;
            }
            // No borrow is held across the recursive calls.
            let v = self.get(n - 1) + self.get(n - 2);
            self.computed.set(self.computed.get() + 1);
            self.cache.borrow_mut().insert(n, v);
            v
        }
    }
}
