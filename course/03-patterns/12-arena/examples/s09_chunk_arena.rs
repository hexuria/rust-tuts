// Lesson section 9: Typed arenas that hand out references

use std::cell::{Cell, OnceCell, RefCell};

/// A fixed-size block of slots. `Box<[_]>` has no spare capacity, so it never
/// reallocates: a reference into a slot stays valid as long as the chunk lives.
struct Chunk<T> {
    slots: Box<[OnceCell<T>]>,
    used: Cell<usize>,
    next: OnceCell<Box<Chunk<T>>>,
}

impl<T> Chunk<T> {
    fn with_capacity(cap: usize) -> Self {
        Chunk {
            slots: (0..cap).map(|_| OnceCell::new()).collect(),
            used: Cell::new(0),
            next: OnceCell::new(),
        }
    }
}

pub struct Arena<T> {
    first: Chunk<T>,
}

impl<T> Arena<T> {
    pub fn new() -> Self {
        Arena { first: Chunk::with_capacity(4) }
    }

    /// Takes `&self`, not `&mut self`: earlier references stay usable.
    pub fn alloc(&self, value: T) -> &T {
        let mut chunk = &self.first;
        loop {
            let i = chunk.used.get();
            if i < chunk.slots.len() {
                chunk.used.set(i + 1);
                return chunk.slots[i].get_or_init(|| value);
            }
            // Full: move on to the next chunk, creating one twice as big if needed.
            let cap = chunk.slots.len() * 2;
            chunk = chunk.next.get_or_init(|| Box::new(Chunk::with_capacity(cap)));
        }
    }
}

/// Nodes that point at each other with plain references, cycles included.
struct Node<'a> {
    name: String,
    edges: RefCell<Vec<&'a Node<'a>>>,
}

fn main() {
    let arena = Arena::new();
    let node = |name: &str| arena.alloc(Node { name: name.to_string(), edges: RefCell::new(Vec::new()) });
    let a = node("a");
    let b = node("b");
    let c = node("c");
    a.edges.borrow_mut().push(b);
    b.edges.borrow_mut().push(c);
    c.edges.borrow_mut().push(a); // a cycle of &Node

    for i in 0..10 {
        node(&format!("filler{i}")); // forces two more chunks; a, b, c do not move
    }

    let mut cur = a;
    for _ in 0..4 {
        print!("{} -> ", cur.name);
        cur = cur.edges.borrow()[0];
    }
    println!("...");
}

// expect-stdout:
// a -> b -> c -> a -> ...
