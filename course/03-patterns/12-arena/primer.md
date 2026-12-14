# Primer: Arenas and index-based graphs

*This primer explains why "store nodes in a `Vec` and link them by index" is the normal way to build graphs in Rust, the algorithms the exercises ask for, and the std tools they use. The lesson follows.*

## The big picture

Ownership in Rust forms a tree: each value has one owner, and dropping an owner drops everything it owns. Many useful data structures are not trees. A doubly linked list has every node pointed at from two sides, a tree with parent links points upward as well as downward, and a general graph can have cycles. With references alone, the borrow checker cannot see that such a structure is safe, so the direct translation from C or Java does not compile.

There are two families of answers. One keeps pointers and moves the bookkeeping to run time: `Rc` and `Weak` count owners, and `RefCell` checks borrows dynamically. The other, which this lesson is about, changes what a link is. Every node lives in one container (an **arena**, usually a `Vec`), and a link is the node's position in that container, a plain number. Ownership is a tree again: the graph owns the `Vec`, the `Vec` owns the nodes. Cycles cost nothing, because a number does not own anything.

This is how rustc stores its intermediate representations, how petgraph and slotmap work, and how entity component systems in game engines identify entities. It is not a workaround; it is the idiomatic shape.

## Mental model

Think of the arena as a table and of ids as row numbers:

```text
 id   value   links                 Graph { adj: Vec<Vec<NodeId>> }
 0    "a"     -> [1, 2]
 1    "b"     -> [3]                a link is a row number, not a pointer:
 2    "c"     -> [3]                copying it is free, it borrows nothing,
 3    "d"     -> [0]   (a cycle)    and following it needs the table (&Graph)
```

Two consequences follow, and the whole lesson elaborates them.

First, the borrow checker now protects the table, not the links. You can hold any number of ids while mutating the graph, because ids are `Copy` integers. The price is that the compiler no longer checks that an id is meaningful: an id past the end panics when you index, and an id to a reused row silently names the wrong value. Generational indices (section 8 of the lesson) add a run-time check for the second case.

Second, because nodes are rows of one `Vec`, the compiler sees "the graph" as one value. Two `&mut` to different rows at once look like two `&mut` to the same `Vec`, which is why the lesson's section "Borrowing two nodes at once" exists.

For the exercises, three classic algorithms matter. Picture them as different ways of keeping a to-do list of nodes:

```text
BFS (exercise 1)        queue: first in, first out   -> visits by distance in hops
DFS                     stack: last in, first out    -> follows one path to the end
Kahn (exercise 2)       "ready" set of nodes with no remaining incoming edges

Kahn on  0 -> 1, 0 -> 2, 1 -> 3, 2 -> 3
 in-degree:  0:0  1:1  2:1  3:2      ready = {0}
 take 0:     1:0  2:0                ready = {1, 2}
 take 1:     3:1                     ready = {2}
 take 2:     3:0                     ready = {3}
 take 3:                             order = 0 1 2 3
 if nodes remain with in-degree > 0 when ready is empty, they sit on or behind a cycle
```

Exercise 3 works on a tree stored as a parent array (`parent[i]` is the parent of node `i`). To find the **lowest common ancestor** of two nodes, first walk the deeper one up until both are at the same depth, then walk both up one step at a time until they meet:

```text
        0             lca(6, 4):
       / \             depth(6) = 3, depth(4) = 2
      1   2            lift 6 one step: 6 -> 3, now both are at depth 2
     / \               step both: 3 -> 1 and 4 -> 1, and they meet
    3   4              answer: 1
    |
    6
```

## Why Rust does it this way

In C, a doubly linked list is two raw pointers per node, and nothing stops you from freeing a node that another node still points to. In Java or Python, a garbage collector keeps every reachable node alive, so cycles are free, but you pay with a runtime and unpredictable pauses, and a stale reference keeps an object alive instead of failing. Rust has neither a garbage collector nor unchecked pointers in safe code, so it pushes you to choose: counted ownership (`Rc`), or an arena that owns everything with indices for links.

The arena choice has real benefits beyond satisfying the compiler. Nodes sit next to each other in memory, which suits the CPU cache. Dropping or cloning the whole graph is dropping or cloning a `Vec`. Ids are plain data, so the graph is easy to send between threads and to serialize. And functions take `&Graph` or `&mut Graph` explicitly, so their signatures say whether they change the structure.

## Before the exercises

**Queues, stacks and heaps from std.** BFS needs a first-in, first-out queue: `std::collections::VecDeque`, with `push_back` and `pop_front`. A plain `Vec` is a last-in, first-out stack. Exercise 2 wants Kahn's algorithm to always take the smallest ready node, which makes the output deterministic. `std::collections::BinaryHeap` pops the **largest** item first, according to `Ord`; wrapping items in `std::cmp::Reverse` flips the ordering so the smallest comes out first. `NodeId` derives `Ord`, and for a tuple struct the derived order compares the fields in order, so `NodeId(2) < NodeId(5)`:

```rust
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct NodeId(u32);

fn main() {
    // VecDeque as a FIFO queue: push at the back, pop at the front (BFS).
    let mut queue = VecDeque::from([NodeId(1), NodeId(2)]);
    queue.push_back(NodeId(3));
    println!("{:?}", queue.pop_front()); // Some(NodeId(1))

    // Vec as a LIFO stack: push and pop at the same end (DFS).
    let mut stack = vec![NodeId(1), NodeId(2)];
    stack.push(NodeId(3));
    println!("{:?}", stack.pop()); // Some(NodeId(3))

    // BinaryHeap pops the largest item first; the derived Ord compares the u32.
    let mut max: BinaryHeap<NodeId> = [5, 1, 4].map(NodeId).into_iter().collect();
    println!("{:?}", max.pop()); // Some(NodeId(5))

    // Reverse flips the order, so the heap pops the smallest first.
    // `Reverse` and `NodeId` are functions too, so `.map(Reverse)` works.
    let mut min: BinaryHeap<Reverse<NodeId>> = [5, 1, 4].map(NodeId).into_iter().map(Reverse).collect();
    let mut order = Vec::new();
    while let Some(Reverse(n)) = min.pop() {
        order.push(n.0);
    }
    println!("{order:?}"); // [1, 4, 5]
}
```

▶ Run: `cargo run -p patterns-12-arena --example p01_queue_stack_heap`

Note `.map(NodeId)` and `.map(Reverse)`: a tuple struct's name is also a function from its fields to the struct, so it can be passed wherever a closure is expected. The tests do the same with `.map(NodeId)` and `.map(String::as_str)`. `vec![None; n]` and `vec![false; n]` build the per-node tables the algorithms need; the `vec![x; n]` form requires `x: Clone`.

A detail of BFS that the lesson leaves to you: mark a node as seen when you **push** it, not when you pop it. Otherwise a node can enter the queue several times, and a later push can overwrite its `prev` link with a longer path.

**`Option` as an iterator, and iterators that borrow.** Exercise 5's `iter` returns `impl Iterator<Item = (Key, &T)>` over the occupied slots. Three tools make this short. `filter_map` keeps the `Some` results of a closure, and inside a closure that returns `Option` you may use `?`, so `Some((i, slot.as_ref()?))` skips empty slots in one line. An `Option` is itself an iterator of zero or one items, which is how the given `to_vec` can write `out.extend(node.value.as_ref())`. And `std::iter::from_fn` (used in the stub as a placeholder) builds an iterator from any closure that returns `Option`:

```rust
struct Slots<T> {
    slots: Vec<Option<T>>,
}

impl<T> Slots<T> {
    // Borrows `self`, yet the return type names no lifetime: in edition 2024
    // an `impl Trait` return type captures the lifetimes in scope by itself.
    fn live(&self) -> impl Iterator<Item = usize> {
        self.slots
            .iter()
            .enumerate()
            .filter(|(_, s)| s.is_some())
            .map(|(i, _)| i)
    }

    // `?` inside a closure that returns Option skips the empty slots.
    fn pairs(&self) -> impl Iterator<Item = (usize, &T)> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(i, s)| Some((i, s.as_ref()?)))
    }
}

fn main() {
    let s = Slots { slots: vec![Some('a'), None, Some('c')] };
    println!("{:?}", s.live().collect::<Vec<_>>()); // [0, 2]
    println!("{:?}", s.pairs().collect::<Vec<_>>()); // [(0, 'a'), (2, 'c')]

    // An Option is an iterator of zero or one items, so `extend` takes it.
    let mut out: Vec<&char> = Vec::new();
    out.extend(s.slots[0].as_ref());
    out.extend(s.slots[1].as_ref());
    println!("{out:?}"); // ['a']

    // iter::from_fn builds an iterator from a closure that returns Option.
    let mut n = 0;
    let evens: Vec<u32> = std::iter::from_fn(|| {
        n += 2;
        (n <= 6).then_some(n)
    })
    .collect();
    println!("{evens:?}"); // [2, 4, 6]
}
```

▶ Run: `cargo run -p patterns-12-arena --example p02_option_iterators`

The method `live` borrows `self` but names no lifetime in its return type. On edition 2024, a return-position `impl Trait` captures every lifetime in scope automatically. On edition 2021 the same method fails with ``error[E0700]: hidden type for `impl Iterator<Item = usize>` captures lifetime that does not appear in bounds``, and older code adds `+ '_` to fix it. You will still see `+ '_` in existing crates.

**Let chains and when a borrow ends.** Exercise 5's `retain` walks the slots, asks the caller's closure whether to keep each value, and removes the rejected ones with the arena's own `remove`. The solution uses a **let chain**, `if let PATTERN = EXPR && CONDITION { ... }`, stable since Rust 1.88 and only on edition 2024. It also relies on how long borrows last: the `&mut T` borrowed from `self.slots` is last used in the call to `keep`, so by the time the body calls `self.remove(i)`, which needs all of `self` mutably, the borrow is over:

```rust
struct Arena<T> {
    slots: Vec<Option<T>>,
    free: Vec<usize>,
}

impl<T> Arena<T> {
    fn remove(&mut self, i: usize) -> Option<T> {
        let value = self.slots[i].take()?; // leaves None behind
        self.free.push(i);
        Some(value)
    }

    fn retain(&mut self, mut keep: impl FnMut(&mut T) -> bool) {
        for i in 0..self.slots.len() {
            // A let chain (edition 2024): the pattern must match AND the
            // condition must hold. `value` borrows `self.slots`, but that
            // borrow ends after `keep`, so `self.remove` is allowed.
            if let Some(value) = self.slots[i].as_mut()
                && !keep(value)
            {
                self.remove(i);
            }
        }
    }
}

fn main() {
    let mut a = Arena { slots: (1..=5).map(Some).collect(), free: Vec::new() };
    a.retain(|v| *v % 2 == 1);
    println!("{:?} free {:?}", a.slots, a.free); // [Some(1), None, Some(3), None, Some(5)] free [1, 3]
}
```

▶ Run: `cargo run -p patterns-12-arena --example p03_let_chain_retain`

The parameter `mut keep: impl FnMut(&mut T) -> bool` accepts any closure that may change its own captured state. The `mut` is on the binding, because calling an `FnMut` needs `&mut keep`. `Option::take` replaces the value with `None` and hands you the old one, which is the one-line way to empty a slot.

**`get_disjoint_mut` returns a `Result`.** For `get2_mut`, the lesson's section "Borrowing two nodes at once" covers `slice::get_disjoint_mut` (stable since Rust 1.86). It returns `Result<[&mut T; N], GetDisjointMutError>`; inside a function returning `Option`, `.ok()?` turns the error into an early `None`. Check both keys against their generations first: a stale key must give `None` even if its index happens to be valid.

**Why the fields are `pub(crate)`.** The `list` and `gen_arena` modules define the types, but you write the methods in the sibling modules `list_ops` and `gen_ops`, in additional `impl<T> List<T>` blocks. Several inherent impl blocks for one type are allowed anywhere in the defining crate, but privacy still applies: a private field is visible only in its own module and that module's children. A sibling is neither:

```rust
mod list {
    pub struct List {
        len: usize, // private: visible in `list` and its child modules only
    }

    impl List {
        pub fn new() -> Self {
            List { len: 0 }
        }
    }
}

mod list_ops {
    use super::list::List;

    // A second impl block for the same type is fine in the same crate,
    // but this module is a sibling of `list`, not a child.
    impl List {
        pub fn push(&mut self) {
            self.len += 1;
        }
    }
}

fn main() {
    let mut l = list::List::new();
    l.push();
}
```

▶ Must fail with E0616: [snippets/p04_sibling_module_privacy.rs](snippets/p04_sibling_module_privacy.rs)

That is why the exercise types mark their fields `pub(crate)`: visible to the whole crate, invisible to users of the crate.

**Keeping invariants by hand.** In exercise 4, every `push_front`, `push_back` and `remove` must keep five things consistent: each neighbour's `prev` and `next`, `head`, `tail`, `len`, and the free list. Draw the three cases on paper before you code: removing the head, the tail, and a middle node, plus the case where the list holds one element and the node is both. A freed slot keeps its index on the `free` stack and its `value` set to `None`, which is what makes `get` and a second `remove` on a stale handle return `None`. Pop from `free` before growing `nodes`; one test checks that a slot is reused.

## Words to know

- **Arena**: a container that owns many values of one type and frees them together, here a `Vec`.
- **Index (handle, id, key)**: a value that identifies a node by its position in the arena. Usually a newtype over `u32`.
- **Adjacency list**: per node, a list of the nodes its edges point to (`Vec<Vec<NodeId>>`).
- **In-degree**: the number of edges pointing into a node. Kahn's algorithm repeatedly removes nodes whose in-degree is zero.
- **Topological order**: an ordering of a directed graph's nodes in which every edge points forward. It exists only if the graph has no cycle.
- **Lowest common ancestor (LCA)**: the deepest node that is an ancestor of both given nodes (a node counts as its own ancestor).
- **Tombstone**: an emptied slot (`None`) left in place so that other ids keep their meaning.
- **Free list**: a stack of emptied slot indices to reuse before growing the arena.
- **Generation**: a counter stored in each slot and in each key, bumped on removal, so that keys to a reused slot are rejected.
- **ABA problem**: a check that passes because a slot looks the same as before, although it was freed and reused in between.
- **Min-heap / max-heap**: a priority queue that pops the smallest or largest item first. `BinaryHeap` is a max-heap.

## Common misconceptions

- **"Index-based code is unsafe code in disguise."** Every access is bounds-checked. A bad index is a logic bug that panics or returns the wrong node, never undefined behaviour.
- **"`Rc<RefCell<T>>` is the Rust way to build graphs."** It is one way, suited to a few long-lived shared objects. For graphs with many nodes, an arena is simpler, smaller and faster, and is what the major crates use.
- **"A free list makes stale handles safe."** It makes them stable while the node lives. After the slot is reused, an old handle finds the new value. Only a generation check detects that.
- **"`swap_remove` is a cheap way to delete from a graph."** It moves the last node into the hole and changes its index, which silently retargets every id that referred to it.
- **"`BinaryHeap` pops the smallest item, like a priority queue in my textbook."** It pops the largest. Use `Reverse` for smallest-first.
- **"Two different indices mean two `&mut` are fine."** The compiler cannot see that run-time indices differ. Use `split_at_mut`, `get_disjoint_mut` or `swap`.

## Where to go next

- [`std::collections`](https://doc.rust-lang.org/std/collections/index.html): `VecDeque`, `BinaryHeap` and when to use each collection.
- [`slice::get_disjoint_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.get_disjoint_mut) and `split_at_mut`.
- The Book, [Reference Cycles Can Leak Memory](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html), for the `Rc`/`Weak` alternative.
- The Reference on [visibility and privacy](https://doc.rust-lang.org/reference/visibility-and-privacy.html), including `pub(crate)`.
- [petgraph](https://docs.rs/petgraph) and [slotmap](https://docs.rs/slotmap) for production-grade versions of these structures.
