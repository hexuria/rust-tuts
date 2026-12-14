*Rust Design Patterns · Deep dive 12 of 13*

# Arenas and index-based graphs

Trees with parent links, doubly linked lists, graphs with cycles: every one of them has a node that is pointed at from more than one place, and that is exactly what single ownership forbids. The textbook escape is `Rc<RefCell<T>>` for the owning edges and `Weak` for the back edges. It works, but it costs an allocation, two counters and a runtime borrow flag per node, and it turns borrow errors into panics. The other escape, used by rustc, petgraph, game engines and much of the graph code in the Rust ecosystem, is to store the nodes in a `Vec` and link them by index. This page builds that pattern from the ground up: index newtypes, adjacency and edge lists, linked lists and trees by index, BFS, DFS and topological sort, the three ways to delete a node, generational indices that catch stale handles, and a typed arena that hands out real `&T` references without a line of `unsafe`. Every snippet was compiled with rustc 1.97 on the 2024 edition; paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024).

## How to use this lesson

This lesson is the Cargo package `patterns-12-arena` (run the commands from the repository root).

- Every runnable code block is an example in [examples/](examples/). The line under the block names it: `cargo run -p patterns-12-arena --example <name>`. Examples with deterministic output record it in an `// expect-stdout:` header; examples that are meant to panic say `// expect: panic`.
- Every block that must fail to compile is in [snippets/](snippets/), with the error it must produce in its first lines. For quizzes the link sits inside the answer, so it does not give the answer away.
- The exercises of section 11 are in [src/exercises.rs](src/exercises.rs): fill in the `todo!()`s and run `cargo test -p patterns-12-arena`. Reference solutions are in [src/solutions.rs](src/solutions.rs) (`cargo test -p patterns-12-arena --features solutions`).
- `cargo xtask check course/03-patterns/12-arena` runs every example, compiles every snippet and runs the tests against the solutions.

Some printed sizes depend on the pointer width. They are marked "on a 64-bit target"; the checker runs on x86_64 Linux.

**Sections:** [1 · Why graphs fight ownership](#s1) · [2 · Nodes in a Vec](#s2) · [3 · Two nodes at once](#s3) · [4 · Adjacency and edge lists](#s4) · [5 · Lists and trees by index](#s5) · [6 · Graph algorithms](#s6) · [7 · Deleting nodes](#s7) · [8 · Generational indices](#s8) · [9 · Typed arenas](#s9) · [10 · Crates and ECS](#s10) · [11 · Exercises](#s11) · [12 · Cheat sheet](#s12)

<a id="s1"></a>

## Why graphs fight single ownership

Ownership in Rust is a tree: every value has exactly one owner, and dropping the owner drops everything below it. A singly linked list or an expression tree fits that shape, so `Box` is enough. Add one back pointer and the shape is no longer a tree. Here is the most direct attempt at a doubly linked pair:

```rust
struct Node {
    value: i32,
    next: Option<Box<Node>>,
    prev: Option<Box<Node>>,
}

fn main() {
    let mut a = Box::new(Node { value: 1, next: None, prev: None });
    let mut b = Box::new(Node { value: 2, next: None, prev: None });
    a.next = Some(b); // a owns b
    b.prev = Some(a); // b owns a?
}
```

▶ Must fail with E0382: [snippets/s01_box_both_ways.rs](snippets/s01_box_both_ways.rs)

```text
error[E0382]: assign to part of moved value: `*b`
13 |     a.next = Some(b); // a owns b
   |                   - value moved here
14 |     b.prev = Some(a); // b owns a?
   |     ^^^^^^ value partially assigned here after move
```

`a.next = Some(b)` moved `b` into `a`. There is no way for two boxes to own each other, and plain references do not help either: a `&mut` to a neighbour freezes it, and a `&` cannot be used to change links later.

The shared-ownership answer is the one the [Smart pointers](../../02-advanced/05-smart-pointers/README.md#s4) lesson builds: owning edges are `Rc<RefCell<Node>>`, back edges are `Weak<RefCell<Node>>`, so the counts never form a cycle.

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    value: i32,
    next: Option<Rc<RefCell<Node>>>,
    prev: Option<Weak<RefCell<Node>>>,
}

struct List {
    head: Option<Rc<RefCell<Node>>>,
    tail: Option<Rc<RefCell<Node>>>,
}

impl List {
    fn push_back(&mut self, value: i32) {
        let node = Rc::new(RefCell::new(Node { value, next: None, prev: None }));
        match self.tail.take() {
            Some(old) => {
                node.borrow_mut().prev = Some(Rc::downgrade(&old));
                old.borrow_mut().next = Some(Rc::clone(&node));
            }
            None => self.head = Some(Rc::clone(&node)),
        }
        self.tail = Some(node);
    }

    fn values_backward(&self) -> Vec<i32> {
        let mut out = Vec::new();
        let mut cur = self.tail.clone();
        while let Some(node) = cur {
            out.push(node.borrow().value);
            cur = node.borrow().prev.as_ref().and_then(Weak::upgrade);
        }
        out
    }
}

fn main() {
    let mut list = List { head: None, tail: None };
    for v in [1, 2, 3] {
        list.push_back(v);
    }
    println!("{:?}", list.values_backward());
    let head = list.head.as_ref().unwrap();
    println!("head: strong {}, weak {}", Rc::strong_count(head), Rc::weak_count(head));
    println!("RefCell<Node>: {} bytes", std::mem::size_of::<RefCell<Node>>());
}
```

▶ Run: `cargo run -p patterns-12-arena --example s01_rc_weak_list`

```text
[3, 2, 1]
head: strong 1, weak 1
RefCell<Node>: 32 bytes
```

That is a correct list. Count what it costs:

- **One heap allocation per node**, each with a strong and a weak counter in front of the value (16 bytes on a 64-bit target), plus the `RefCell` borrow flag. The `RefCell<Node>` holding a 4-byte `i32` is 32 bytes on a 64-bit target before the counters.
- **Runtime borrow checks.** Every `borrow()` and `borrow_mut()` checks and updates the flag, and a conflict is a panic, not a compile error.
- **No plain references out.** A method cannot return `&i32` into a node, because the reference would outlive the `Ref` guard. You hand out clones, `Ref<T>` guards or closures instead.
- **Ownership bookkeeping by hand.** Which direction is `Rc` and which is `Weak` is a design decision; get it wrong and the cycle leaks silently. `upgrade()` returns an `Option` at every step.
- **Pointer chasing.** Nodes sit wherever the allocator put them, so a traversal jumps around memory.

None of this is wrong, and for a handful of long-lived objects with real shared ownership (an observer list, a shared config) it is the right tool. For a graph with thousands of nodes and edges in every direction, there is a simpler representation.

**Quiz:** A list built from `Rc<RefCell<Node>>` ends up with a node whose `next` is itself. What happens?

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Node {
    value: i32,
    next: Option<Rc<RefCell<Node>>>,
}

fn bump_next(node: &Rc<RefCell<Node>>) {
    let mut me = node.borrow_mut();
    if let Some(next) = &me.next {
        next.borrow_mut().value += 1;
    }
    me.value += 10;
}

fn main() {
    let a = Rc::new(RefCell::new(Node { value: 1, next: None }));
    a.borrow_mut().next = Some(Rc::clone(&a)); // a ring of one node
    bump_next(&a);
    println!("{}", a.borrow().value);
}
```

- **A.** Prints 12: the node is bumped by 1 and then by 10
- **B.** Compile error E0499: `a` is borrowed mutably twice
- **C.** Panics with `RefCell already borrowed`

<details>
<summary>Answer</summary>

**C.** Panics with `RefCell already borrowed`

Right. `me` holds a mutable borrow of the node, and `next` is the same `RefCell`, so the second `borrow_mut` fails at run time. The compiler cannot see it: the two borrows go through two different `Rc` handles. The ring would also leak if the program got further, because the node's strong count never reaches zero. In an index-based list, a self-loop is just `next == Some(i)` and neither problem exists.

▶ Run: `cargo run -p patterns-12-arena --example quiz_s01_refcell_self_loop`

</details>

<a id="s2"></a>

## Nodes in a Vec, links as indices

Put every node in one `Vec`, owned by one struct, and replace each pointer with the position of the target in that `Vec`. Ownership is a tree again (the graph owns the `Vec`, the `Vec` owns the nodes), and links are just numbers, so cycles, back edges and self-loops cost nothing.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct NodeId(u32);

impl NodeId {
    fn index(self) -> usize {
        self.0 as usize
    }
}

struct Node {
    name: String,
    edges: Vec<NodeId>,
}

#[derive(Default)]
struct Graph {
    nodes: Vec<Node>,
}

impl Graph {
    fn add_node(&mut self, name: &str) -> NodeId {
        let id = NodeId(u32::try_from(self.nodes.len()).expect("more than u32::MAX nodes"));
        self.nodes.push(Node { name: name.to_string(), edges: Vec::new() });
        id
    }

    fn add_edge(&mut self, from: NodeId, to: NodeId) {
        self.nodes[from.index()].edges.push(to);
    }

    fn name(&self, id: NodeId) -> &str {
        &self.nodes[id.index()].name
    }
}

fn main() {
    let mut g = Graph::default();
    let a = g.add_node("a");
    let b = g.add_node("b");
    let c = g.add_node("c");
    g.add_edge(a, b);
    g.add_edge(b, c);
    g.add_edge(c, a); // a cycle: no Rc, no Weak, no RefCell

    let mut cur = a;
    for _ in 0..4 {
        print!("{} -> ", g.name(cur));
        cur = g.nodes[cur.index()].edges[0];
    }
    println!("...");
    println!("{:?}", g.nodes[b.index()].edges);
}
```

▶ Run: `cargo run -p patterns-12-arena --example s02_index_graph`

```text
a -> b -> c -> a -> ...
[NodeId(2)]
```

Design choices worth copying:

- **A newtype for the index.** `NodeId(u32)` instead of a bare `usize` stops you passing a row number, a count or an id of something else where a node is expected. The [Newtype](../01-newtype/README.md#s2) lesson covers the pattern in depth; here it is the difference between a graph API and a pile of integers.
- **`u32`, not `usize`.** Four billion nodes is enough for almost anything, and every link is half the size on a 64-bit target. Convert once with `u32::try_from` when the id is created, and use `as usize` when indexing, which is lossless on 32-bit and 64-bit targets.
- **Derive `Copy`, `Eq`, `Hash`, `Ord`.** Ids are passed by value, compared, used as map keys and sorted to make output deterministic.
- **Only the graph creates ids.** `add_node` returns the id; callers never invent one. `main` reads `g.nodes` directly to keep the example short; a real type would live in its own module, keep the field private and expose `node(id)` accessors.

What do you give up? The borrow checker no longer knows about the links. An id that points at the wrong node, or past the end, is a logic bug: indexing panics on out-of-bounds, and a wrong-but-valid id silently names another node. It is never undefined behaviour, because every access is bounds-checked. You also have to pass the graph around (`&Graph` alongside the id), which turns out to be a feature: a function's signature says whether it reads or changes the structure.

The layout difference is easy to measure:

```rust
#![allow(dead_code)]
use std::cell::RefCell;
use std::mem::size_of;
use std::rc::{Rc, Weak};

struct RcNode {
    value: i32,
    next: Option<Rc<RefCell<RcNode>>>,
    prev: Option<Weak<RefCell<RcNode>>>,
}

struct IndexNode {
    value: i32,
    next: Option<u32>,
    prev: Option<u32>,
}

fn main() {
    // Rc allocates a block holding two counts (strong, weak) and the value.
    println!("Rc node, per allocation: {} bytes", 2 * size_of::<usize>() + size_of::<RefCell<RcNode>>());
    println!("index node, in the Vec:  {} bytes", size_of::<IndexNode>());
}
```

▶ Run: `cargo run -p patterns-12-arena --example s02_node_sizes`

```text
Rc node, per allocation: 48 bytes
index node, in the Vec:  20 bytes
```

On a 64-bit target, the `Rc` version allocates 48 bytes per node to store one `i32`; the index version stores 20 bytes inline in one contiguous `Vec`, which is also friendlier to the CPU cache. Cloning the whole structure is cloning a `Vec`, dropping it is dropping a `Vec` (no deep recursion), and because ids are plain numbers the graph is trivially `Send`, `Sync` and serializable when its node data is.

The newtype pays for itself the first time two kinds of id meet:

```rust
#[derive(Clone, Copy)]
struct NodeId(u32);
#[derive(Clone, Copy)]
struct EdgeId(u32);

struct Graph {
    names: Vec<&'static str>,
    edges: Vec<(NodeId, NodeId)>,
}

impl Graph {
    fn name(&self, id: NodeId) -> &str {
        self.names[id.0 as usize]
    }
    fn edge(&self, id: EdgeId) -> (NodeId, NodeId) {
        self.edges[id.0 as usize]
    }
}

fn main() {
    let g = Graph { names: vec!["a", "b"], edges: vec![(NodeId(0), NodeId(1))] };
    let e = EdgeId(0);
    let (from, _to) = g.edge(e);
    println!("{}", g.name(from));
    println!("{}", g.name(e)); // an edge id where a node id belongs
}
```

▶ Must fail with E0308: [snippets/s02_mixed_ids.rs](snippets/s02_mixed_ids.rs)

```text
error[E0308]: mismatched types
28 |     println!("{}", g.name(e)); // an edge id where a node id belongs
   |                      ---- ^ expected `NodeId`, found `EdgeId`
```

A newtype does not stop you using a `NodeId` from graph A in graph B. If that matters, the [Newtype](../01-newtype/README.md#s7) lesson's phantom-typed ids put the owner in the type.

**Quiz:** `NodeId` wraps a `u32`. How big is `Option<NodeId>`? What does this print?

```rust
#![allow(dead_code)]
use std::mem::size_of;
use std::num::NonZeroU32;

struct NodeId(u32);
struct NodeIdNz(NonZeroU32);

fn main() {
    println!("{} {}", size_of::<NodeId>(), size_of::<Option<NodeId>>());
    println!("{} {}", size_of::<NodeIdNz>(), size_of::<Option<NodeIdNz>>());
}
```

- **A.** `4 4` then `4 4`: `Option` of a newtype is free
- **B.** `4 8` then `4 4`
- **C.** `4 5` then `4 5`

<details>
<summary>Answer</summary>

**B.** `4 8` then `4 4`

Right. Every bit pattern of a `u32` is a valid value, so `Option` needs a separate tag, and the tag is padded to the 4-byte alignment: 8 bytes. `NonZeroU32` cannot be zero, so `None` can use the zero pattern (a niche) and `Option<NonZeroU32>` is guaranteed to be 4 bytes; rustc 1.97 carries the niche through the wrapper struct too. That is why index crates often store `index + 1` in a `NonZeroU32`: optional links (`prev`, `next`, `parent`) become as cheap as plain ones. These sizes do not depend on the pointer width.

▶ Run: `cargo run -p patterns-12-arena --example quiz_s02_option_nodeid_size`

</details>

<a id="s3"></a>

## Borrowing two nodes at once

With nodes in a `Vec`, the borrow checker sees the whole `Vec` as one value. Two `&mut` into it at the same time are rejected, even at different indices, because indices are runtime values and the compiler cannot prove they differ:

```rust
struct Account {
    balance: i64,
}

fn main() {
    let mut accounts = vec![Account { balance: 100 }, Account { balance: 5 }];
    let from = &mut accounts[0];
    let to = &mut accounts[1];
    from.balance -= 30;
    to.balance += 30;
}
```

▶ Must fail with E0499: [snippets/s03_two_mut_into_vec.rs](snippets/s03_two_mut_into_vec.rs)

```text
error[E0499]: cannot borrow `accounts` as mutable more than once at a time
10 |     let from = &mut accounts[0];
   |                     -------- first mutable borrow occurs here
11 |     let to = &mut accounts[1];
   |                   ^^^^^^^^ second mutable borrow occurs here
12 |     from.balance -= 30;
   |     ------------------ first borrow later used here
   |
   = help: use `.split_at_mut(position)` to obtain two mutable non-overlapping sub-slices
```

There are four standard ways out, in rough order of preference:

```rust
#[derive(Debug)]
struct Account {
    balance: i64,
}

/// Two distinct elements of one slice, both mutable. Panics if `i == j`.
fn pair_mut<T>(v: &mut [T], i: usize, j: usize) -> (&mut T, &mut T) {
    assert_ne!(i, j, "pair_mut needs two different indices");
    if i < j {
        let (left, right) = v.split_at_mut(j);
        (&mut left[i], &mut right[0])
    } else {
        let (left, right) = v.split_at_mut(i);
        (&mut right[0], &mut left[j])
    }
}

fn main() {
    let mut accounts = vec![Account { balance: 100 }, Account { balance: 5 }, Account { balance: 0 }];

    let (from, to) = pair_mut(&mut accounts, 0, 2);
    from.balance -= 30;
    to.balance += 30;

    // std since Rust 1.86: any number of indices, checked for overlap.
    if let Ok([a, b]) = accounts.get_disjoint_mut([2, 1]) {
        a.balance -= 10;
        b.balance += 10;
    }

    // Values that are Copy: read first, then write. No overlap question at all.
    let total = accounts[0].balance + accounts[1].balance;
    accounts[2].balance = total;

    println!("{accounts:?}");
}
```

▶ Run: `cargo run -p patterns-12-arena --example s03_two_at_once`

```text
[Account { balance: 70 }, Account { balance: 15 }, Account { balance: 85 }]
```

1. **Copy, then write.** If the values you need are `Copy` (balances, ids, flags), read them into locals first and then write. No two borrows ever overlap.
2. **`split_at_mut`.** Splits one slice into two non-overlapping halves, each mutably borrowable. `pair_mut` wraps it into the helper every index-graph codebase ends up writing; it panics on `i == j`, because two `&mut` to one element would be unsound.
3. **`get_disjoint_mut`.** Stable since Rust 1.86 (so available on the pinned 1.97): pass an array of indices, get an array of `&mut`, or an error if an index is out of bounds or two indices are equal. It checks every pair, so it is meant for a handful of indices. `HashMap` has a `get_disjoint_mut` too.
4. **`swap`.** `v.swap(i, j)` exchanges two elements without handing out any references.

A related fight happens when you iterate over a node's edges and update the targets:

```rust
struct Node {
    score: u32,
    edges: Vec<usize>,
}

fn main() {
    let mut nodes = vec![
        Node { score: 0, edges: vec![1, 2] },
        Node { score: 0, edges: vec![] },
        Node { score: 0, edges: vec![] },
    ];
    for &t in &nodes[0].edges {
        nodes[t].score += 1;
    }
}
```

▶ Must fail with E0502: [snippets/s03_mutate_while_iterating_edges.rs](snippets/s03_mutate_while_iterating_edges.rs)

```text
error[E0502]: cannot borrow `nodes` as mutable because it is also borrowed as immutable
15 |     for &t in &nodes[0].edges {
   |               ---------------
   |               ||
   |               |immutable borrow occurs here
   |               immutable borrow later used here
16 |         nodes[t].score += 1;
   |         ^^^^^ mutable borrow occurs here
```

The loop holds a shared borrow of `nodes` for its whole body. Two fixes: store structure and data in separate fields, which the compiler can borrow independently, or copy the (cheap) target ids out first.

```rust
struct Graph {
    edges: Vec<Vec<usize>>, // structure
    score: Vec<u32>,        // data, one entry per node
}

fn main() {
    let mut g = Graph { edges: vec![vec![1, 2], vec![2], vec![]], score: vec![0; 3] };

    // Borrowing two different fields is fine: the compiler sees they are disjoint.
    for &t in &g.edges[0] {
        g.score[t] += 1;
    }

    // With everything in one Vec<Node>, copy the (cheap) ids out first.
    let targets = g.edges[1].clone();
    for t in targets {
        g.score[t] += 10;
    }

    println!("{:?}", g.score);
}
```

▶ Run: `cargo run -p patterns-12-arena --example s03_split_fields`

```text
[0, 1, 11]
```

Splitting fields scales into the "struct of arrays" layout: one `Vec` per attribute, all indexed by the same id. That is the idea behind an ECS (section 10).

**Quiz:** What does `get_disjoint_mut` do when both indices are the same?

```rust
fn main() {
    let mut v = vec![10, 20, 30];
    match v.get_disjoint_mut([1, 1]) {
        Ok([a, b]) => {
            *a += 1;
            *b += 1;
            println!("{v:?}");
        }
        Err(e) => println!("{e:?}"),
    }
}
```

- **A.** Panics, like `split_at_mut`-based helpers do
- **B.** Prints `OverlappingIndices`
- **C.** Prints `[10, 22, 30]`

<details>
<summary>Answer</summary>

**B.** Prints `OverlappingIndices`

Right. It returns `Err(GetDisjointMutError::OverlappingIndices)` instead of panicking; an index past the end gives `IndexOutOfBounds`. Handing out two `&mut` to element 1 would break the aliasing rule, so C can never happen in safe code. When you know the indices are distinct and want a panic otherwise, `get_disjoint_mut(..).unwrap()` or your own `pair_mut` says so explicitly.

▶ Run: `cargo run -p patterns-12-arena --example quiz_s03_overlapping`

</details>

<a id="s4"></a>

## Adjacency lists, edge lists and CSR

"Nodes in a `Vec`" leaves open where the edges live. Three layouts cover nearly everything:

```rust
fn main() {
    let n = 4;
    // 1. Edge list: just the pairs. Cheap to build, append and sort.
    let edges: Vec<(u32, u32)> = vec![(0, 1), (0, 2), (1, 2), (2, 3), (3, 0)];

    // 2. Adjacency list: one Vec of out-neighbours per node.
    let mut adj: Vec<Vec<u32>> = vec![Vec::new(); n];
    for &(from, to) in &edges {
        adj[from as usize].push(to);
    }

    // 3. CSR (compressed sparse row): all targets in one Vec,
    //    node i's neighbours are targets[offsets[i]..offsets[i + 1]].
    let mut offsets = vec![0usize; n + 1];
    for &(from, _) in &edges {
        offsets[from as usize + 1] += 1;
    }
    for i in 0..n {
        offsets[i + 1] += offsets[i];
    }
    let mut fill = offsets.clone();
    let mut targets = vec![0u32; edges.len()];
    for &(from, to) in &edges {
        targets[fill[from as usize]] = to;
        fill[from as usize] += 1;
    }

    // The same question three ways: who does node 0 point to?
    let from_list: Vec<u32> = edges.iter().filter(|e| e.0 == 0).map(|e| e.1).collect();
    println!("edge list: {from_list:?}");
    println!("adjacency: {:?}", adj[0]);
    println!("csr:       {:?}", &targets[offsets[0]..offsets[1]]);
    println!("offsets {offsets:?} targets {targets:?}");
}
```

▶ Run: `cargo run -p patterns-12-arena --example s04_three_representations`

```text
edge list: [1, 2]
adjacency: [1, 2]
csr:       [1, 2]
offsets [0, 2, 3, 4, 5] targets [1, 2, 2, 3, 0]
```

- **Edge list** `Vec<(NodeId, NodeId)>`: the simplest to build, append to, sort and deduplicate, and the natural input format (a file of pairs). Finding a node's neighbours means scanning every edge. Good for algorithms that look at all edges at once (Kruskal's minimum spanning tree, bulk import) and as an intermediate form.
- **Adjacency list** `Vec<Vec<NodeId>>`: one `Vec` of out-neighbours per node. Neighbours in O(degree), cheap edge insertion, and it is what BFS and DFS want. The cost is one small allocation per node with edges. Undirected graphs store each edge twice.
- **CSR** (compressed sparse row): all targets in one `Vec`, plus `offsets`, where node `i`'s neighbours are `targets[offsets[i]..offsets[i + 1]]`. Two allocations total and the best cache behaviour, but adding an edge means rebuilding. Use it for graphs that are built once and queried many times.

When edges carry data (a weight, a label, a capacity), a common hybrid keeps the edge data in an edge list, `Vec<Edge>` with `Edge { from, to, weight }`, and stores `EdgeId`s in the adjacency lists instead of target nodes. Every edge then has its own id, its data can be changed in place, and two parallel edges between the same nodes stay distinct. petgraph's `Graph` goes one step further: node data and edge data live in two `Vec`s, and each node's outgoing and incoming edges are threaded through the edge `Vec` as linked lists of edge indices, so no per-node `Vec` is needed.

| Layout | Neighbours of n | Add edge | Memory | Typical use |
|---|---|---|---|---|
| Edge list | O(E) scan | O(1) push | 1 `Vec` | input, bulk algorithms, sorting edges |
| Adjacency list | O(degree) | O(1) push | 1 `Vec` per node | general purpose, BFS/DFS |
| CSR | O(degree) | rebuild | 2 `Vec`s | static graphs, hot traversal loops |
| Edge data + adjacency of `EdgeId` | O(degree) | O(1) | 2 levels | weighted or labelled edges |

An adjacency matrix (`Vec<bool>` of size n·n) answers "is there an edge from a to b" in O(1) but costs O(n²) memory, so it only fits small dense graphs.

**Quiz:** An undirected graph stores each edge in both endpoints' lists. What does this print?

```rust
fn main() {
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); 3];
    let mut add_undirected = |a: usize, b: usize| {
        adj[a].push(b);
        adj[b].push(a);
    };
    add_undirected(0, 1);
    add_undirected(1, 2);
    add_undirected(2, 2); // a self-loop
    let total: usize = adj.iter().map(Vec::len).sum();
    println!("{} {}", total, adj[2].len());
}
```

- **A.** `5 2`
- **B.** `6 3`
- **C.** `6 2`

<details>
<summary>Answer</summary>

**B.** `6 3`

Right. Every call pushes two entries, including the self-loop, which pushes `2` into node 2's own list twice. So node 2's list is `[1, 2, 2]`. Whether a self-loop should count once or twice towards a node's degree is a convention you have to pick deliberately; this naive helper silently picks "twice".

▶ Run: `cargo run -p patterns-12-arena --example quiz_s04_undirected_entries`

</details>

<a id="s5"></a>

## A doubly linked list and a tree, by index

The structures that were painful with `Rc` become ordinary code. Here is the doubly linked list from section 1, with `prev` and `next` as indices into the node `Vec`:

```rust
struct Node<T> {
    value: T,
    prev: Option<u32>,
    next: Option<u32>,
}

struct List<T> {
    nodes: Vec<Node<T>>,
    head: Option<u32>,
    tail: Option<u32>,
}

impl<T> List<T> {
    fn new() -> Self {
        List { nodes: Vec::new(), head: None, tail: None }
    }

    fn push_back(&mut self, value: T) -> u32 {
        let id = self.nodes.len() as u32;
        self.nodes.push(Node { value, prev: self.tail, next: None });
        match self.tail {
            Some(t) => self.nodes[t as usize].next = Some(id),
            None => self.head = Some(id),
        }
        self.tail = Some(id);
        id
    }

    fn insert_after(&mut self, at: u32, value: T) -> u32 {
        let id = self.nodes.len() as u32;
        let next = self.nodes[at as usize].next;
        self.nodes.push(Node { value, prev: Some(at), next });
        self.nodes[at as usize].next = Some(id);
        match next {
            Some(n) => self.nodes[n as usize].prev = Some(id),
            None => self.tail = Some(id),
        }
        id
    }

    fn iter(&self) -> Iter<'_, T> {
        Iter { list: self, cur: self.head }
    }

    fn values_backward(&self) -> Vec<&T> {
        let mut out = Vec::new();
        let mut cur = self.tail;
        while let Some(i) = cur {
            let node = &self.nodes[i as usize];
            out.push(&node.value);
            cur = node.prev;
        }
        out
    }
}

struct Iter<'a, T> {
    list: &'a List<T>,
    cur: Option<u32>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        let node = &self.list.nodes[self.cur? as usize];
        self.cur = node.next;
        Some(&node.value)
    }
}

fn main() {
    let mut list = List::new();
    let one = list.push_back("one");
    list.push_back("three");
    list.insert_after(one, "two");
    let last = list.tail.unwrap();
    list.insert_after(last, "four");

    let forward: Vec<&str> = list.iter().copied().collect();
    println!("{forward:?}");
    println!("{:?}", list.values_backward());
    println!("storage order: {:?}", list.nodes.iter().map(|n| n.value).collect::<Vec<_>>());
}
```

▶ Run: `cargo run -p patterns-12-arena --example s05_index_list`

```text
["one", "two", "three", "four"]
["four", "three", "two", "one"]
storage order: ["one", "three", "two", "four"]
```

Compare with section 1: no allocation per node, no counters, no `Weak::upgrade`, and the iterator returns plain `&T` tied to the list's lifetime, because the list owns everything and a shared borrow of the list covers every node. The storage order (`one, three, two, four`) differs from the list order; only the links define the sequence. `std::collections::LinkedList` exists, but an index list gives you something it does not: stable handles (`u32` here) to elements in the middle, so `insert_after` is O(1) without walking.

Trees work the same way. A node stores its parent's id and its children's ids; walking up is a loop on `parent`, walking down is a loop on `children`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NodeId(u32);

struct TreeNode {
    name: String,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
}

struct Tree {
    nodes: Vec<TreeNode>,
}

impl Tree {
    fn new(root: &str) -> Self {
        Tree { nodes: vec![TreeNode { name: root.to_string(), parent: None, children: Vec::new() }] }
    }

    fn root(&self) -> NodeId {
        NodeId(0)
    }

    fn node(&self, id: NodeId) -> &TreeNode {
        &self.nodes[id.0 as usize]
    }

    fn add_child(&mut self, parent: NodeId, name: &str) -> NodeId {
        let id = NodeId(self.nodes.len() as u32);
        self.nodes.push(TreeNode { name: name.to_string(), parent: Some(parent), children: Vec::new() });
        self.nodes[parent.0 as usize].children.push(id);
        id
    }

    /// Names from `id` up to the root. No borrow guards, no upgrade().
    fn path_to_root(&self, mut id: NodeId) -> Vec<&str> {
        let mut path = vec![self.node(id).name.as_str()];
        while let Some(p) = self.node(id).parent {
            path.push(&self.node(p).name);
            id = p;
        }
        path
    }

    /// Depth-first outline with an explicit stack: no recursion limit.
    fn outline(&self) -> String {
        let mut out = String::new();
        let mut stack = vec![(self.root(), 0)];
        while let Some((id, depth)) = stack.pop() {
            out += &format!("{}{}\n", "  ".repeat(depth), self.node(id).name);
            for &c in self.node(id).children.iter().rev() {
                stack.push((c, depth + 1));
            }
        }
        out
    }
}

fn main() {
    let mut t = Tree::new("src");
    let bin = t.add_child(t.root(), "bin");
    t.add_child(bin, "main.rs");
    let net = t.add_child(t.root(), "net");
    let tcp = t.add_child(net, "tcp.rs");
    t.add_child(net, "udp.rs");

    println!("{:?}", t.path_to_root(tcp));
    print!("{}", t.outline());
}
```

▶ Run: `cargo run -p patterns-12-arena --example s05_parent_tree`

```text
["tcp.rs", "net", "src"]
src
  bin
    main.rs
  net
    tcp.rs
    udp.rs
```

`path_to_root` returns `Vec<&str>` borrowing straight from the nodes, and `outline` uses an explicit stack, so a deep tree cannot overflow the call stack. Pushing children in reverse makes the first child pop first, which keeps the output in document order (section 6 comes back to this). Removing a subtree is the hard part, and section 7 is about deletion.

Note the trade-off this exposes: every invariant that ownership used to enforce is now yours. `prev` and `next` must agree, `head` and `tail` must match the ends, and a child must appear in its parent's `children`. Keep the fields private and let a small set of methods maintain them.

**Quiz:** This `insert_after` forgets to update `tail` when it inserts after the last node. What does `main` print?

```rust
struct Node {
    value: i32,
    prev: Option<usize>,
    next: Option<usize>,
}

struct List {
    nodes: Vec<Node>,
    head: Option<usize>,
    tail: Option<usize>,
}

impl List {
    fn insert_after(&mut self, at: usize, value: i32) {
        let id = self.nodes.len();
        let next = self.nodes[at].next;
        self.nodes.push(Node { value, prev: Some(at), next });
        self.nodes[at].next = Some(id);
        if let Some(n) = next {
            self.nodes[n].prev = Some(id);
        }
        // (no update of self.tail)
    }

    fn walk(&self, start: Option<usize>, forward: bool) -> Vec<i32> {
        let mut out = Vec::new();
        let mut cur = start;
        while let Some(i) = cur {
            out.push(self.nodes[i].value);
            cur = if forward { self.nodes[i].next } else { self.nodes[i].prev };
        }
        out
    }
}

fn main() {
    let mut list = List {
        nodes: vec![
            Node { value: 1, prev: None, next: Some(1) },
            Node { value: 2, prev: Some(0), next: None },
        ],
        head: Some(0),
        tail: Some(1),
    };
    list.insert_after(1, 3);
    println!("{:?} {:?}", list.walk(list.head, true), list.walk(list.tail, false));
}
```

- **A.** `[1, 2, 3] [3, 2, 1]`
- **B.** `[1, 2, 3] [2, 1]`
- **C.** It panics with an index out of bounds

<details>
<summary>Answer</summary>

**B.** `[1, 2, 3] [2, 1]`

Right. The links are all correct (node 2's `next` is 3, node 3's `prev` is 2), so the forward walk sees three elements. But `tail` still says node index 1, so the backward walk starts at value 2. Nothing panics and nothing is unsafe; the list is just quietly inconsistent. This is the price of index links: the compiler checks the types, your methods check the invariants. The full `insert_after` in this section handles the `None` case by moving `tail`.

▶ Run: `cargo run -p patterns-12-arena --example quiz_s05_forgot_tail`

</details>

<a id="s6"></a>

## Graph algorithms over indices

Index graphs make the classic algorithms short. The "visited" set is a `Vec<bool>` indexed by node id instead of a `HashSet`, the distances are a `Vec<Option<u32>>`, and the queue or stack holds plain `Copy` ids, so there is no borrow to fight. Because adjacency lists keep insertion order, the output is deterministic: run it twice and you get the same order, which is not true if you iterate a `HashMap<NodeId, Vec<NodeId>>`.

```rust
use std::collections::VecDeque;

/// Breadth-first: visit order and hop distance from `start` (None = unreachable).
fn bfs(adj: &[Vec<usize>], start: usize) -> (Vec<usize>, Vec<Option<u32>>) {
    let mut dist = vec![None; adj.len()];
    let mut order = Vec::new();
    let mut queue = VecDeque::from([start]);
    dist[start] = Some(0);
    while let Some(n) = queue.pop_front() {
        order.push(n);
        for &m in &adj[n] {
            if dist[m].is_none() {
                dist[m] = Some(dist[n].unwrap() + 1);
                queue.push_back(m);
            }
        }
    }
    (order, dist)
}

/// Depth-first preorder with an explicit stack, matching the recursive order.
fn dfs(adj: &[Vec<usize>], start: usize) -> Vec<usize> {
    let mut seen = vec![false; adj.len()];
    let mut order = Vec::new();
    let mut stack = vec![start];
    while let Some(n) = stack.pop() {
        if seen[n] {
            continue;
        }
        seen[n] = true;
        order.push(n);
        // Push in reverse so the first neighbour is popped first.
        for &m in adj[n].iter().rev() {
            if !seen[m] {
                stack.push(m);
            }
        }
    }
    order
}

fn main() {
    //   0 -> 1 -> 3 -> 5
    //   |    |
    //   v    v
    //   2 -> 4        6 (isolated)
    let adj = vec![vec![1, 2], vec![3, 4], vec![4], vec![5], vec![], vec![], vec![]];
    let (order, dist) = bfs(&adj, 0);
    println!("bfs   {order:?}");
    println!("dist  {dist:?}");
    println!("dfs   {:?}", dfs(&adj, 0));
}
```

▶ Run: `cargo run -p patterns-12-arena --example s06_bfs_dfs`

```text
bfs   [0, 1, 2, 3, 4, 5]
dist  [Some(0), Some(1), Some(1), Some(2), Some(2), Some(3), None]
dfs   [0, 1, 3, 5, 4, 2]
```

**BFS** visits nodes in order of hop distance and records it the first time each node is discovered. It is the algorithm for "fewest edges" questions; exercise 1 turns it into a shortest-path function. Node 6 is never reached, so its distance stays `None`.

**DFS** follows one path as far as it goes before backing up. The explicit stack avoids recursion depth limits. Pushing neighbours in reverse makes the iterative version visit them in the same order as the recursive one, and the `seen` check happens when a node is popped, because a node can be pushed more than once before it is visited.

**Topological sort** orders the nodes of a directed acyclic graph so that every edge points forward: the order to run build steps, apply migrations or initialise modules. A DFS gives it almost for free: a node is finished (postorder) only after everything reachable from it is finished, so the reversed postorder is a topological order. To detect cycles, give every node three states. A node that is `Active` is on the current DFS path, so meeting it again means a back edge, and the path from its first visit to here is a cycle:

```rust
#[derive(Clone, Copy, PartialEq)]
enum Mark {
    New,
    Active, // on the current DFS path
    Done,
}

/// Topological order (every edge points forward), or the nodes of one cycle.
fn topo_sort(adj: &[Vec<usize>]) -> Result<Vec<usize>, Vec<usize>> {
    fn visit(
        n: usize,
        adj: &[Vec<usize>],
        mark: &mut [Mark],
        path: &mut Vec<usize>,
        out: &mut Vec<usize>,
    ) -> Result<(), Vec<usize>> {
        match mark[n] {
            Mark::Done => return Ok(()),
            Mark::Active => {
                // Back edge: the cycle is the path from n's first visit to here.
                let start = path.iter().position(|&m| m == n).unwrap();
                return Err(path[start..].to_vec());
            }
            Mark::New => {}
        }
        mark[n] = Mark::Active;
        path.push(n);
        for &m in &adj[n] {
            visit(m, adj, mark, path, out)?;
        }
        path.pop();
        mark[n] = Mark::Done;
        out.push(n); // postorder: n after everything it depends on
        Ok(())
    }

    let mut mark = vec![Mark::New; adj.len()];
    let (mut path, mut out) = (Vec::new(), Vec::new());
    for n in 0..adj.len() {
        visit(n, adj, &mut mark, &mut path, &mut out)?;
    }
    out.reverse();
    Ok(out)
}

fn main() {
    let names = ["fetch", "compile", "test", "package", "deploy"];
    // Edge a -> b means "a must run before b".
    let mut adj = vec![vec![1], vec![2, 3], vec![4], vec![4], vec![]];
    let show = |ids: &[usize]| ids.iter().map(|&i| names[i]).collect::<Vec<_>>().join(" -> ");

    match topo_sort(&adj) {
        Ok(order) => println!("order: {}", show(&order)),
        Err(cycle) => println!("cycle: {}", show(&cycle)),
    }
    adj[4].push(1); // deploy -> compile closes a loop
    match topo_sort(&adj) {
        Ok(order) => println!("order: {}", show(&order)),
        Err(cycle) => println!("cycle: {}", show(&cycle)),
    }
}
```

▶ Run: `cargo run -p patterns-12-arena --example s06_topo_dfs`

```text
order: fetch -> compile -> package -> test -> deploy
cycle: compile -> test -> deploy
```

The second run adds `deploy -> compile` and gets back the actual cycle, which is what a user needs to fix their build file. The recursive `visit` is fine for build graphs; for millions of nodes in a chain, convert it to an explicit stack the same way as DFS. Exercise 2 implements the other classic, Kahn's algorithm, which works on in-degrees and reports every node stuck behind a cycle.

**Quiz:** This DFS pushes neighbours in their natural order, without the `.rev()`. Graph: `0 -> [1, 2]`, `1 -> [3]`, `2 -> [3]`. What does it print?

```rust
fn main() {
    let adj: Vec<Vec<usize>> = vec![vec![1, 2], vec![3], vec![3], vec![]];
    let mut seen = vec![false; adj.len()];
    let mut stack = vec![0];
    let mut order = Vec::new();
    while let Some(n) = stack.pop() {
        if seen[n] {
            continue;
        }
        seen[n] = true;
        order.push(n);
        for &m in &adj[n] {
            stack.push(m);
        }
    }
    println!("{order:?}");
}
```

- **A.** `[0, 1, 3, 2]`
- **B.** `[0, 2, 3, 1]`
- **C.** `[0, 1, 2, 3]`

<details>
<summary>Answer</summary>

**B.** `[0, 2, 3, 1]`

Right. Node 0 pushes 1 then 2; the stack pops the last push first, so 2 is visited next, then its neighbour 3, then 1 (whose neighbour 3 is already seen). It is still a valid depth-first order, just mirrored. A is the recursive order, which you get back by pushing in reverse. C is the BFS order.

▶ Run: `cargo run -p patterns-12-arena --example quiz_s06_stack_order`

</details>

<a id="s7"></a>

## Deleting nodes

Adding to a `Vec` is easy. Removing from the middle is where index-based structures need a strategy, because every id that pointed at or past the removed slot is suddenly wrong. `Vec::remove(i)` shifts everything after `i` down by one, which renumbers all later nodes; it is O(n) and almost never what you want. `Vec::swap_remove(i)` is O(1): it moves the last element into slot `i`. That is fast, but it changes the id of the moved element:

```rust
fn main() {
    let mut players = vec!["ann", "bob", "cy", "dee"];
    let bob = 1; // ids handed out earlier
    let dee = 3;

    let removed = players.swap_remove(bob); // O(1): "dee" moves into slot 1
    println!("removed {removed}, now {players:?}");

    // Somebody still holds the old ids:
    println!("id {bob} now names {:?}", players.get(bob));
    println!("id {dee} now names {:?}", players.get(dee));
}
```

▶ Run: `cargo run -p patterns-12-arena --example s07_swap_remove_stale`

```text
removed bob, now ["ann", "dee", "cy"]
id 1 now names Some("dee")
id 3 now names None
```

The id `1` that used to mean "bob" now silently means "dee", and the id `3` that meant "dee" now points past the end. Neither is detected. There are three ways to delete without this bug.

**1. Tombstones.** Store `Option<Node>` and set a removed slot to `None`. Ids never move, a removed id reads as `None` instead of the wrong node, and removal is O(1) for the node itself (plus whatever edge cleanup the graph needs). The cost is that dead slots keep their memory and every iteration skips them.

```rust
struct Graph {
    nodes: Vec<Option<String>>, // None = tombstone
    adj: Vec<Vec<usize>>,
}

impl Graph {
    fn remove(&mut self, id: usize) -> Option<String> {
        let name = self.nodes[id].take()?;
        self.adj[id].clear();
        for list in &mut self.adj {
            list.retain(|&m| m != id); // drop edges into the dead node
        }
        Some(name)
    }

    fn live(&self) -> impl Iterator<Item = (usize, &str)> {
        self.nodes.iter().enumerate().filter_map(|(i, n)| Some((i, n.as_deref()?)))
    }
}

fn main() {
    let mut g = Graph {
        nodes: ["a", "b", "c", "d"].map(|s| Some(s.to_string())).into(),
        adj: vec![vec![1, 2], vec![2], vec![3], vec![]],
    };
    println!("{:?}", g.remove(1));
    println!("{:?}", g.remove(1)); // already gone: no panic, no wrong node
    println!("{:?}", g.live().collect::<Vec<_>>());
    println!("{:?} slots: {}", g.adj, g.nodes.len());
}
```

▶ Run: `cargo run -p patterns-12-arena --example s07_tombstones`

```text
Some("b")
None
[(0, "a"), (2, "c"), (3, "d")]
[[2], [], [3], []] slots: 4
```

**2. `swap_remove` with fix-ups.** Keep storage dense, and after moving the last node into the hole, rewrite every reference to its old index. The graph can fix its own edges; ids held outside the graph are the caller's problem, so the method reports which id moved. petgraph's `Graph::remove_node` works this way and documents that it invalidates the last node's index.

```rust
struct Graph {
    names: Vec<&'static str>,
    adj: Vec<Vec<usize>>,
}

impl Graph {
    /// Removes `id` in O(nodes + edges) and keeps storage dense.
    /// Returns the old index of the node that moved into `id`, if any,
    /// so the caller can fix up ids it keeps elsewhere.
    fn remove(&mut self, id: usize) -> Option<usize> {
        let last = self.names.len() - 1;
        for list in &mut self.adj {
            list.retain(|&m| m != id);
            for m in list.iter_mut() {
                if *m == last {
                    *m = id; // edges into the moved node follow it
                }
            }
        }
        self.names.swap_remove(id);
        self.adj.swap_remove(id);
        (id != last).then_some(last)
    }
}

fn main() {
    let mut g = Graph {
        names: vec!["a", "b", "c", "d"],
        adj: vec![vec![1, 3], vec![2], vec![3], vec![0]],
    };
    let moved = g.remove(1);
    println!("moved: {moved:?}");
    for (i, list) in g.adj.iter().enumerate() {
        let targets: Vec<&str> = list.iter().map(|&m| g.names[m]).collect();
        println!("{} -> {:?}", g.names[i], targets);
    }
}
```

▶ Run: `cargo run -p patterns-12-arena --example s07_swap_remove_fixup`

```text
moved: Some(3)
a -> ["d"]
d -> ["a"]
c -> ["d"]
```

**3. A free list.** Tombstones plus a stack of empty slot indices: `insert` pops a free slot before growing the `Vec`, so memory is reused and ids stay stable while their node lives.

```rust
struct Pool<T> {
    slots: Vec<Option<T>>,
    free: Vec<usize>, // indices of empty slots, reused first
}

impl<T> Pool<T> {
    fn insert(&mut self, value: T) -> usize {
        match self.free.pop() {
            Some(i) => {
                self.slots[i] = Some(value);
                i
            }
            None => {
                self.slots.push(Some(value));
                self.slots.len() - 1
            }
        }
    }

    fn remove(&mut self, i: usize) -> Option<T> {
        let value = self.slots.get_mut(i)?.take()?;
        self.free.push(i);
        Some(value)
    }

    fn get(&self, i: usize) -> Option<&T> {
        self.slots.get(i)?.as_ref()
    }
}

fn main() {
    let mut sessions = Pool { slots: Vec::new(), free: Vec::new() };
    let alice = sessions.insert("alice");
    let _bob = sessions.insert("bob");
    sessions.remove(alice);
    let carol = sessions.insert("carol"); // reuses alice's slot
    println!("carol got slot {carol}, slots used: {}", sessions.slots.len());
    // The old handle still "works", and that is the bug:
    println!("alice's handle reads {:?}", sessions.get(alice));
}
```

▶ Run: `cargo run -p patterns-12-arena --example s07_free_list`

```text
carol got slot 0, slots used: 2
alice's handle reads Some("carol")
```

The last line is the catch. Alice's handle points at slot 0, slot 0 now holds Carol, and the lookup succeeds. Tombstones alone at least returned `None`; a free list brings the wrong-node bug back as soon as a slot is reused. Section 8 fixes it.

| Strategy | Ids stable | Memory reused | Stale id reads | Cost |
|---|---|---|---|---|
| `Vec::remove` | no, all later ids shift | yes | wrong node | O(n) |
| `swap_remove` | no, the last id moves | yes | wrong node or out of bounds | O(1) plus fix-ups |
| Tombstones (`Option`) | yes | no | `None` | O(1), dead slots linger |
| Free list | yes, while alive | yes | wrong node after reuse | O(1) |
| Generational (section 8) | yes | yes | `None` | O(1), 4 more bytes per key |

**Quiz:** What does this print?

```rust
fn main() {
    let mut v = vec!['a', 'b', 'c', 'd'];
    let x = v.swap_remove(1);
    println!("{x} {v:?}");
}
```

- **A.** `b ['a', 'c', 'd']`
- **B.** `b ['a', 'd', 'c']`
- **C.** `d ['a', 'b', 'c']`

<details>
<summary>Answer</summary>

**B.** `b ['a', 'd', 'c']`

Right. `swap_remove(1)` returns the element at index 1 and fills the hole with the last element, so `'d'` jumps from index 3 to index 1 and the order changes. A is what `remove(1)` would leave. Use `swap_remove` when order does not matter and nobody holds ids, or when you fix the ids up afterwards.

▶ Run: `cargo run -p patterns-12-arena --example quiz_s07_swap_remove`

</details>

<a id="s8"></a>

## Stale handles and generational indices

The free-list bug has a name: the **ABA problem**. A handle is checked against slot A, the slot is freed and reused for B, and the old handle passes the check because the slot looks the same as before. Any scheme that reuses slots and identifies them by position alone has it.

The fix is to give every slot a **generation** counter and put the generation into the key. A key is valid only if its generation matches the slot's current one. Removing a value bumps the slot's generation, so every outstanding key for it goes stale at once, and the next value placed in that slot gets a key with the new generation.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Key {
    index: u32,
    generation: u32,
}

struct Slot<T> {
    generation: u32,
    value: Option<T>,
}

pub struct GenArena<T> {
    slots: Vec<Slot<T>>,
    free: Vec<u32>,
}

impl<T> GenArena<T> {
    pub fn new() -> Self {
        GenArena { slots: Vec::new(), free: Vec::new() }
    }

    pub fn insert(&mut self, value: T) -> Key {
        if let Some(index) = self.free.pop() {
            let slot = &mut self.slots[index as usize];
            slot.value = Some(value);
            Key { index, generation: slot.generation }
        } else {
            let index = u32::try_from(self.slots.len()).expect("arena full");
            self.slots.push(Slot { generation: 0, value: Some(value) });
            Key { index, generation: 0 }
        }
    }

    pub fn get(&self, key: Key) -> Option<&T> {
        let slot = self.slots.get(key.index as usize)?;
        if slot.generation != key.generation {
            return None; // the slot has been reused since this key was made
        }
        slot.value.as_ref()
    }

    pub fn get_mut(&mut self, key: Key) -> Option<&mut T> {
        let slot = self.slots.get_mut(key.index as usize)?;
        if slot.generation != key.generation {
            return None;
        }
        slot.value.as_mut()
    }

    pub fn remove(&mut self, key: Key) -> Option<T> {
        let slot = self.slots.get_mut(key.index as usize)?;
        if slot.generation != key.generation {
            return None;
        }
        let value = slot.value.take()?;
        // Bump the generation so every outstanding key for this value goes stale.
        // A slot whose counter would wrap is retired instead of reused.
        if let Some(next) = slot.generation.checked_add(1) {
            slot.generation = next;
            self.free.push(key.index);
        }
        Some(value)
    }
}

fn main() {
    let mut sessions = GenArena::new();
    let alice = sessions.insert("alice");
    let bob = sessions.insert("bob");
    println!("{:?}", sessions.remove(alice));
    let carol = sessions.insert("carol");

    println!("alice {alice:?} -> {:?}", sessions.get(alice));
    println!("carol {carol:?} -> {:?}", sessions.get(carol));
    if let Some(name) = sessions.get_mut(bob) {
        *name = "robert";
    }
    println!("bob -> {:?}", sessions.get(bob));
    println!("remove alice again -> {:?}", sessions.remove(alice));
}
```

▶ Run: `cargo run -p patterns-12-arena --example s08_gen_arena`

```text
Some("alice")
alice Key { index: 0, generation: 0 } -> None
carol Key { index: 0, generation: 1 } -> Some("carol")
bob -> Some("robert")
remove alice again -> None
```

Carol reuses slot 0, but her key has generation 1, so Alice's generation-0 key is rejected by `get` and by a second `remove`. Details that matter:

- **The key is opaque.** In a library, `Key`'s fields stay private to the arena's module, so callers cannot forge a key or bump a generation. The only way to get one is `insert`.
- **Bump on remove, not on insert.** After `remove`, the slot's generation already differs from every key that was ever handed out for it, so a stale `get` fails on the generation check even before a new value arrives.
- **Wrap-around.** A `u32` generation could wrap after four billion reuses of one slot, and then a very old key would match again (the quiz below shows it with a `u8`). This arena retires a slot whose counter would overflow instead of reusing it. Other designs use 64-bit counters or accept the tiny risk; the trade-off is key size against how long a stale key stays detectable.
- **Size.** A key is two `u32`s, 8 bytes. As in section 2, `Option<Key>` needs a separate tag unless one field has a niche; starting generations at 1 and storing them in a `NonZeroU32` provides one.
- **A dropped key leaks nothing.** Keys do not own anything, so they are `Copy`, can be stored anywhere, sent to other threads and serialized. Who removes a value is a decision of the program, not of the type system.

This is the core of the `slotmap` crate and of the entity ids in every entity component system. It is still a logic-level check: a stale key returns `None`, which you have to handle, instead of a compile error. In exchange, handles survive any amount of insertion and removal.

**Quiz:** This arena uses a `u8` generation with `wrapping_add` and keeps reusing one slot. After 256 remove-and-insert rounds, what does it print?

```rust
#[derive(Clone, Copy)]
struct Key {
    index: usize,
    generation: u8, // deliberately tiny
}

struct Arena {
    slots: Vec<(u8, Option<u32>)>, // (generation, value)
}

impl Arena {
    fn insert(&mut self, v: u32) -> Key {
        let slot = &mut self.slots[0]; // one slot, reused every time
        slot.1 = Some(v);
        Key { index: 0, generation: slot.0 }
    }

    fn remove(&mut self, k: Key) {
        let slot = &mut self.slots[k.index];
        if slot.0 == k.generation {
            slot.1 = None;
            slot.0 = slot.0.wrapping_add(1);
        }
    }

    fn get(&self, k: Key) -> Option<u32> {
        let slot = self.slots[k.index];
        if slot.0 == k.generation { slot.1 } else { None }
    }
}

fn main() {
    let mut arena = Arena { slots: vec![(0, None)] };
    let first = arena.insert(0);
    let mut k = first;
    for round in 1..=256 {
        arena.remove(k);
        k = arena.insert(round);
    }
    println!("{:?} {:?}", arena.get(first), arena.get(k));
}
```

- **A.** `None Some(256)`
- **B.** `Some(256) Some(256)`
- **C.** It panics with "attempt to add with overflow"

<details>
<summary>Answer</summary>

**B.** `Some(256) Some(256)`

Right. 256 bumps bring a `u8` counter back to 0, so the very first key matches the slot again and reads the latest value: the ABA problem is back. `wrapping_add` is why there is no panic; plain `+` would panic in a debug build. With a `u32` it takes four billion rounds instead of 256, which is why most code accepts the risk, and why section 8's arena retires a slot instead of wrapping.

▶ Run: `cargo run -p patterns-12-arena --example quiz_s08_wrapping_generation`

</details>

<a id="s9"></a>

## Typed arenas that hand out references

Indices are not the only arena style. A **typed arena** allocates values of one type and hands back real references, `&'a T`, valid for as long as the arena lives. Nodes can then point at each other with plain references, cycles included, and you get ordinary field access and method calls with no ids and no lookups. Compilers use this for their syntax trees and type tables: everything is allocated during one compilation phase and freed together at the end.

The obvious implementation does not work:

```rust
struct Arena<T> {
    items: Vec<T>,
}

impl<T> Arena<T> {
    fn alloc(&mut self, value: T) -> &T {
        self.items.push(value);
        self.items.last().unwrap()
    }
}

fn main() {
    let mut arena = Arena { items: Vec::new() };
    let a = arena.alloc(1);
    let b = arena.alloc(2);
    println!("{a} {b}");
}
```

▶ Must fail with E0499: [snippets/s09_vec_arena_mut.rs](snippets/s09_vec_arena_mut.rs)

```text
error[E0499]: cannot borrow `arena` as mutable more than once at a time
17 |     let a = arena.alloc(1);
   |             ----- first mutable borrow occurs here
18 |     let b = arena.alloc(2);
   |             ^^^^^ second mutable borrow occurs here
19 |     println!("{a} {b}");
   |                - first borrow later used here
```

`alloc` needs `&mut self` to push, and the returned `&T` keeps that mutable borrow alive. The compiler is right to object: `push` may reallocate the `Vec` and move every element, which would leave `a` dangling. Even `Vec<Box<T>>`, where the boxed values never move, does not help in safe code, because the compiler still sees the reference as borrowing the `Vec`. Crates like `typed-arena` solve it with a small amount of carefully reviewed `unsafe`.

A safe version needs two things: `alloc(&self)` instead of `&mut self`, so several allocations can coexist, and storage that never moves once a value is in it. `OnceCell` provides the first: `get_or_init(&self, ..)` writes a value through a shared reference and returns `&T` tied to the cell. A `Box<[OnceCell<T>]>` provides the second: a boxed slice has no spare capacity, so it never reallocates. When a chunk fills up, a new, twice as large chunk is linked through another `OnceCell`:

```rust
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
```

▶ Run: `cargo run -p patterns-12-arena --example s09_chunk_arena`

```text
a -> b -> c -> a -> ...
```

Why this is sound without `unsafe`: every reference comes from `OnceCell::get_or_init` on a slot, and every slot is reached through `&self.first` and then `next.get_or_init`, so each `&T` borrows the arena for the arena's lifetime. A slot is written once and never overwritten, and no chunk is ever moved or freed while the arena lives. The ten fillers force two more chunks (capacities 8 and 16), and `a`, `b`, `c` stay where they are.

The costs: `alloc` walks the chunk chain from the start, which is O(log n) chunks because capacities double; each slot needs room to mark it empty unless `T` has a niche; there is no `&mut T`, so values that need to change after allocation use `Cell` or `RefCell` inside (the `edges` field above); and nothing is freed until the whole arena is dropped. `typed-arena` returns `&mut T` and appends to the current chunk in O(1), which is what its `unsafe` buys.

One rule about dropping. The arena drops all its values when it is dropped, which is fine for the cyclic `Node` above because dropping a `Node` does not look at its edges. Give a reference-holding node type a `Drop` impl and cycles stop compiling. The arena is not needed to show it; two nodes in an array are enough:

```rust
use std::cell::RefCell;

struct Node<'a> {
    name: &'static str,
    edges: RefCell<Vec<&'a Node<'a>>>,
}

impl Drop for Node<'_> {
    fn drop(&mut self) {
        // Could follow self.edges to a node that is already dropped.
        println!("drop {}", self.name);
    }
}

fn main() {
    // Any owner works for the demonstration; here two nodes in an array.
    let nodes = [
        Node { name: "a", edges: RefCell::new(Vec::new()) },
        Node { name: "b", edges: RefCell::new(Vec::new()) },
    ];
    nodes[0].edges.borrow_mut().push(&nodes[1]);
    nodes[1].edges.borrow_mut().push(&nodes[0]);
}
```

▶ Must fail with E0597: [snippets/s09_drop_impl_cycle.rs](snippets/s09_drop_impl_cycle.rs)

```text
error[E0597]: `nodes[_]` does not live long enough
24 |     nodes[0].edges.borrow_mut().push(&nodes[1]);
   |                                      ^^^^^^^^^ borrowed value does not live long enough
25 |     nodes[1].edges.borrow_mut().push(&nodes[0]);
26 | }
   | -
   | |
   | `nodes[_]` dropped here while still borrowed
   | borrow might be used here, when `nodes` is dropped and runs the destructor for type `[Node<'_>; 2]`
```

The drop checker reasons that `Node::drop` might follow an edge to a node that was already dropped, so it refuses. Without the `Drop` impl, dropping a `Node` touches no references and the compiler accepts the cycle, in the array and in the arena alike. If nodes need cleanup, keep it out of the node type: for example, collect what needs closing in a separate list owned next to the arena.

**Quiz:** The arena relies on `OnceCell`. What does this print?

```rust
use std::cell::OnceCell;

fn main() {
    let slot = OnceCell::new();
    let first = slot.get_or_init(|| "alpha");
    let second = slot.get_or_init(|| "beta");
    println!("{first} {second} {:?}", slot.set("gamma"));
}
```

- **A.** `alpha beta Ok(())`
- **B.** `alpha alpha Err("gamma")`
- **C.** It panics on the second initialisation

<details>
<summary>Answer</summary>

**B.** `alpha alpha Err("gamma")`

Right. A `OnceCell` is written at most once. `get_or_init` on a full cell ignores its closure and returns the value already there, and `set` hands the rejected value back in `Err`. That is why the arena counts `used` slots: if `alloc` ever called `get_or_init` on an occupied slot, it would silently drop the new value and return a reference to an old one. Being write-once is also what makes the cell safe to fill through `&self` while references to its contents are alive.

▶ Run: `cargo run -p patterns-12-arena --example quiz_s09_once_cell`

</details>

<a id="s10"></a>

## When to reach for a crate, and the ECS idea

The code on this page is small enough to own, and writing it once is the best way to understand the crates. For production code, these are the well-known options:

| Crate | What it gives you | Reach for it when |
|---|---|---|
| [petgraph](https://docs.rs/petgraph/latest/petgraph/) | `Graph` (adjacency with `NodeIndex`/`EdgeIndex`), `StableGraph` (indices survive removal), `GraphMap` (nodes are your own keys), plus algorithms: BFS/DFS walkers, `toposort`, `dijkstra`, strongly connected components, DOT export | you need a general graph and standard algorithms |
| [slotmap](https://docs.rs/slotmap/latest/slotmap/) | generational arenas: `SlotMap`, `HopSlotMap` (fast iteration with holes), `DenseSlotMap` (dense storage), `SecondaryMap` for extra per-key data, `new_key_type!` for typed keys | many objects come and go, and handles must detect staleness |
| [typed-arena](https://docs.rs/typed-arena/latest/typed_arena/) | `Arena<T>::alloc(&self, T) -> &mut T` | one type, allocated in a phase, freed all at once, linked by references |
| [bumpalo](https://docs.rs/bumpalo/latest/bumpalo/) | a bump allocator for values of any type, plus arena-backed `Vec` and `String` | very fast scratch allocation; destructors of `alloc`ed values are not run |

Remember the trap from section 7: petgraph's plain `Graph` keeps storage dense with `swap_remove`, so removing a node changes the index of the last node. Use `StableGraph` when you remove nodes and keep indices around.

**Entity component systems (ECS)** take the index idea to its conclusion. An entity is nothing but a generational id. Each kind of data (position, velocity, health) lives in its own array-like storage, indexed by entity, which is the struct-of-arrays split from section 3. Systems are functions that run over every entity having a given set of components, borrowing exactly the component storages they need, so two systems that touch different components can run in parallel without locks. Game engines such as Bevy ([bevy_ecs](https://docs.rs/bevy_ecs/latest/bevy_ecs/)) and libraries such as [hecs](https://docs.rs/hecs/latest/hecs/) are built this way. If your "objects with references to each other" problem keeps growing new kinds of data, that is the direction it is heading.

**Quiz:** A simulation creates and destroys thousands of objects per second. Other objects keep handles to them and must find out when the target is gone. Which fits best?

- **A.** `petgraph::Graph`, removing nodes with `remove_node`
- **B.** `slotmap::SlotMap`
- **C.** `typed_arena::Arena`

<details>
<summary>Answer</summary>

**B.** `slotmap::SlotMap`

Right. Generational keys make a stale handle return `None` and let slots be reused, which is exactly this workload. A would move the last node into the removed slot and silently retarget handles to it (`StableGraph` keeps indices stable, but it is a graph, not a handle store). C frees nothing until the whole arena is dropped, so memory would grow without bound.

</details>

<a id="s11"></a>

## Exercises

Work in [src/exercises.rs](src/exercises.rs): the types and signatures the tests need are given, the bodies are `todo!()`. Exercises 1 and 2 share a small `graph` module that is already complete (a `Graph` with `NodeId`, `add_node`, `add_edge`, `neighbors`, `nodes` and `with_edges`). Check your work with `cargo test -p patterns-12-arena`. The reference solution is [src/solutions.rs](src/solutions.rs), tested with `cargo test -p patterns-12-arena --features solutions`.

### 1. Shortest path by BFS [Level 1]

Write `shortest_path(g, from, to) -> Option<Vec<NodeId>>`: the path with the fewest edges, both ends included, or `None` if `to` cannot be reached. A path from a node to itself is `vec![from]`. When there are several shortest paths, return the one BFS finds first when it explores neighbours in insertion order.

<details>
<summary>Hint</summary>

Run BFS from `from` with a `seen: Vec<bool>` and a `prev: Vec<Option<NodeId>>` that records, for each node, which node discovered it. Mark nodes as seen when you push them, not when you pop them, so the first discoverer wins. When you pop `to`, follow `prev` back to the start and reverse.

</details>

<details>
<summary>Show solution</summary>

```rust
pub mod path {
    use super::graph::{Graph, NodeId};
    use std::collections::VecDeque;

    /// The shortest path from `from` to `to` (fewest edges), both ends included,
    /// or `None` if `to` is unreachable. `shortest_path(g, a, a)` is `Some(vec![a])`.
    /// When several shortest paths exist, return the one BFS finds first when it
    /// explores neighbours in insertion order.
    pub fn shortest_path(g: &Graph, from: NodeId, to: NodeId) -> Option<Vec<NodeId>> {
        let mut prev: Vec<Option<NodeId>> = vec![None; g.len()];
        let mut seen = vec![false; g.len()];
        let mut queue = VecDeque::from([from]);
        seen[from.index()] = true;
        while let Some(n) = queue.pop_front() {
            if n == to {
                let mut path = vec![to];
                let mut cur = to;
                while let Some(p) = prev[cur.index()] {
                    path.push(p);
                    cur = p;
                }
                path.reverse();
                return Some(path);
            }
            for &m in g.neighbors(n) {
                if !seen[m.index()] {
                    seen[m.index()] = true;
                    prev[m.index()] = Some(n);
                    queue.push_back(m);
                }
            }
        }
        None
    }
}
```

▶ This is module `path` in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-12-arena --features solutions` runs [tests/exercises.rs](tests/exercises.rs) against it.

`prev` doubles as the BFS tree: following it from any reached node leads back to `from` along a shortest path. Checking `n == to` at pop time also handles `from == to` without a special case.

</details>

### 2. Topological sort with Kahn's algorithm [Level 2]

Write `topo_sort(g) -> Result<Vec<NodeId>, Cycle>` using in-degrees instead of DFS: repeatedly output a node with no remaining incoming edges and remove its outgoing edges. Among the nodes that are ready at the same time, output the smallest id first, so the result is unique. If some nodes can never be output, return `Err(Cycle { stuck })` with those nodes in ascending order.

<details>
<summary>Hint</summary>

Count in-degrees in one pass over all edges. Keep the ready nodes in a `BinaryHeap<Reverse<NodeId>>` (a min-heap, since `NodeId` derives `Ord`). After the loop, if fewer than `g.len()` nodes were output, the nodes whose in-degree is still above zero are the stuck ones.

</details>

<details>
<summary>Show solution</summary>

```rust
pub mod topo {
    use super::graph::{Graph, NodeId};
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;

    /// Returned when the graph has a cycle.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Cycle {
        /// Every node that could not be ordered (on a cycle or downstream of one),
        /// in ascending order.
        pub stuck: Vec<NodeId>,
    }

    /// An order in which every edge `a -> b` has `a` before `b`. Among the nodes
    /// that are ready at any moment, the smallest id goes first, so the result is
    /// unique. Returns `Err(Cycle)` if no such order exists.
    pub fn topo_sort(g: &Graph) -> Result<Vec<NodeId>, Cycle> {
        let mut in_degree = vec![0usize; g.len()];
        for n in g.nodes() {
            for &m in g.neighbors(n) {
                in_degree[m.index()] += 1;
            }
        }
        let mut ready: BinaryHeap<Reverse<NodeId>> = g
            .nodes()
            .filter(|n| in_degree[n.index()] == 0)
            .map(Reverse)
            .collect();
        let mut order = Vec::with_capacity(g.len());
        while let Some(Reverse(n)) = ready.pop() {
            order.push(n);
            for &m in g.neighbors(n) {
                in_degree[m.index()] -= 1;
                if in_degree[m.index()] == 0 {
                    ready.push(Reverse(m));
                }
            }
        }
        if order.len() == g.len() {
            Ok(order)
        } else {
            let stuck = g.nodes().filter(|n| in_degree[n.index()] > 0).collect();
            Err(Cycle { stuck })
        }
    }
}
```

▶ This is module `topo` in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-12-arena --features solutions` runs [tests/exercises.rs](tests/exercises.rs) against it.

Kahn's algorithm reports every node it could not order: the cycle and everything downstream of it. The DFS version in section 6 reports one actual cycle path instead. A plain `Vec` or `VecDeque` as the ready set also gives a valid order, but then the order depends on the push sequence; the heap makes it canonical, which keeps tests and build logs stable.

</details>

### 3. Lowest common ancestor [Level 2]

Module `tree` (complete) stores a rooted tree as parent links only, with `NodeId(0)` as the root and `parent(n)` to step up. In module `lca`, write `depth(t, n)`, the number of edges up to the root, and `lca(t, a, b)`, the deepest node that is an ancestor of both (a node counts as its own ancestor).

<details>
<summary>Hint</summary>

Compute both depths. Walk the deeper node up until both are at the same depth, then walk both up in lockstep until they meet. With a tree of parent links, every step is one index lookup.

</details>

<details>
<summary>Show solution</summary>

```rust
pub mod lca {
    use super::tree::{NodeId, Tree};

    /// Number of edges from `n` up to the root (the root has depth 0).
    pub fn depth(t: &Tree, mut n: NodeId) -> usize {
        let mut d = 0;
        while let Some(p) = t.parent(n) {
            d += 1;
            n = p;
        }
        d
    }

    /// The deepest node that is an ancestor of both `a` and `b`
    /// (a node counts as its own ancestor).
    pub fn lca(t: &Tree, mut a: NodeId, mut b: NodeId) -> NodeId {
        let (mut da, mut db) = (depth(t, a), depth(t, b));
        while da > db {
            a = t.parent(a).unwrap();
            da -= 1;
        }
        while db > da {
            b = t.parent(b).unwrap();
            db -= 1;
        }
        while a != b {
            a = t.parent(a).unwrap();
            b = t.parent(b).unwrap();
        }
        a
    }
}
```

▶ This is module `lca` in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-12-arena --features solutions` runs [tests/exercises.rs](tests/exercises.rs) against it.

Each query is O(depth). For many queries on a large static tree, precompute "binary lifting" tables (the 2^k-th ancestor of every node) to answer in O(log depth); those tables are just more `Vec`s indexed by `NodeId`.

</details>

### 4. A doubly linked list with a free list [Level 3]

Module `list` (complete) gives the layout and the read-only methods: each node has `value: Option<T>` (`None` marks a free slot), `prev` and `next`, and the list keeps `head`, `tail`, `len` and a `free` stack of slot indices; `get`, `to_vec`, `to_vec_rev`, `len` and `slots` read it. In module `list_ops`, write the methods that change it: `push_front` and `push_back` return a `Handle`, and `remove(handle)` unlinks the element in O(1) and returns it (`None` if it was already removed). A removed slot must be reused by the next push, so `slots()` does not grow under churn.

<details>
<summary>Hint</summary>

Write a private `alloc` that pops the free list or pushes a new node, and use it in both pushes. In `remove`, `take()` the value first (that is the "already removed" check), then patch the neighbours: if there is no `prev`, the node was the head, and if there is no `next`, it was the tail.

</details>

<details>
<summary>Show solution</summary>

```rust
pub mod list_ops {
    use super::list::{Handle, List, Node};

    impl<T> List<T> {
        /// Stores a node, reusing a free slot if there is one.
        fn alloc(&mut self, value: T, prev: Option<u32>, next: Option<u32>) -> u32 {
            let node = Node {
                value: Some(value),
                prev,
                next,
            };
            self.len += 1;
            match self.free.pop() {
                Some(i) => {
                    self.nodes[i as usize] = node;
                    i
                }
                None => {
                    self.nodes.push(node);
                    self.nodes.len() as u32 - 1
                }
            }
        }

        pub fn push_front(&mut self, value: T) -> Handle {
            let i = self.alloc(value, None, self.head);
            match self.head {
                Some(h) => self.nodes[h as usize].prev = Some(i),
                None => self.tail = Some(i),
            }
            self.head = Some(i);
            Handle(i)
        }

        pub fn push_back(&mut self, value: T) -> Handle {
            let i = self.alloc(value, self.tail, None);
            match self.tail {
                Some(t) => self.nodes[t as usize].next = Some(i),
                None => self.head = Some(i),
            }
            self.tail = Some(i);
            Handle(i)
        }

        /// Unlinks the element and returns it; `None` if it was already removed.
        /// The slot goes on the free list for the next push.
        pub fn remove(&mut self, h: Handle) -> Option<T> {
            let node = self.nodes.get_mut(h.0 as usize)?;
            let value = node.value.take()?;
            let (prev, next) = (node.prev.take(), node.next.take());
            match prev {
                Some(p) => self.nodes[p as usize].next = next,
                None => self.head = next,
            }
            match next {
                Some(n) => self.nodes[n as usize].prev = prev,
                None => self.tail = prev,
            }
            self.free.push(h.0);
            self.len -= 1;
            Some(value)
        }
    }
}
```

▶ This is module `list_ops` in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-12-arena --features solutions` runs [tests/exercises.rs](tests/exercises.rs) against it.

The test `ex4_free_slots_are_reused` shows the weakness on purpose: after a slot is reused, the old handle compares equal to the new one and reads the new value. That is the ABA problem from section 8; adding a generation to `Handle` and to each node fixes it. The methods live in a second `impl` block in another module, which works because inherent impls may be split across the modules of one crate, and the fields are `pub(crate)` so that module can reach them.

</details>

### 5. More operations on a generational arena [Level 4]

Module `gen_arena` holds section 8's arena, complete. In module `gen_ops`, add three methods in a second `impl<T> GenArena<T>` block (an inherent impl may live in any module of the same crate; the arena's fields are `pub(crate)` so it can reach them):

- `get2_mut(a, b)`: mutable references to two different live values at once, or `None` if either key is stale or both name the same value.
- `iter()`: `(Key, &T)` for every live value, in slot order, with keys that `get` accepts.
- `retain(keep)`: keep only the values for which `keep(key, &mut value)` returns true, and remove the others exactly like `remove` does, so their keys go stale and their slots are reused.

<details>
<summary>Hint</summary>

For `get2_mut`, check both keys with `get` first, then call `get_disjoint_mut` on the slot `Vec` (section 3): it already rejects equal indices, and two live keys with the same index cannot exist because one of them would be stale. For `iter`, rebuild each key from the slot's index and current generation, and skip empty slots with `filter_map`. For `retain`, loop over slot indices, build the key, and call `self.remove(key)` once the borrow of the slot has ended.

</details>

<details>
<summary>Show solution</summary>

```rust
pub mod gen_ops {
    use super::gen_arena::{GenArena, Key};

    impl<T> GenArena<T> {
        /// Mutable access to two different live values at once. `None` if either
        /// key is stale or both keys name the same value.
        pub fn get2_mut(&mut self, a: Key, b: Key) -> Option<(&mut T, &mut T)> {
            if self.get(a).is_none() || self.get(b).is_none() {
                return None;
            }
            let [sa, sb] = self
                .slots
                .get_disjoint_mut([a.index as usize, b.index as usize])
                .ok()?;
            Some((sa.value.as_mut()?, sb.value.as_mut()?))
        }

        /// Every live value with its key, in slot order.
        pub fn iter(&self) -> impl Iterator<Item = (Key, &T)> {
            self.slots.iter().enumerate().filter_map(|(i, slot)| {
                let key = Key {
                    index: i as u32,
                    generation: slot.generation,
                };
                Some((key, slot.value.as_ref()?))
            })
        }

        /// Keeps only the values for which `keep` returns true. The others are
        /// removed exactly like `remove` does: their keys go stale and their
        /// slots are reused.
        pub fn retain(&mut self, mut keep: impl FnMut(Key, &mut T) -> bool) {
            for i in 0..self.slots.len() {
                let slot = &mut self.slots[i];
                let key = Key {
                    index: i as u32,
                    generation: slot.generation,
                };
                if let Some(value) = slot.value.as_mut()
                    && !keep(key, value)
                {
                    self.remove(key);
                }
            }
        }
    }
}
```

▶ This is module `gen_ops` in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-12-arena --features solutions` runs [tests/exercises.rs](tests/exercises.rs) against it.

`get2_mut` is the generational version of `pair_mut` from section 3, and it is what makes "update two entities that interact" possible without `RefCell`. In `retain`, the borrows of `slot` and `value` end with the call to `keep`, so `self.remove(key)` may borrow the whole arena mutably inside the same `if`; the `if let ... && ...` chain is available in the 2024 edition since Rust 1.88. Reusing `remove` keeps the generation and free-list logic in one place.

</details>

<a id="s12"></a>

## Recap cheat sheet

- **The problem:** back edges and cycles give a node more than one owner. `Box` cannot express it; `Rc<RefCell<T>>` plus `Weak` can, at the price of an allocation, counters and a runtime borrow flag per node, and panics instead of compile errors.
- **The pattern:** one struct owns a `Vec` of nodes; links are indices. Ownership is a tree again, cycles are free, and traversal returns plain `&T`.
- **Ids:** `struct NodeId(u32)` with `Copy, Eq, Hash, Ord`, created only by the container. Use `NonZeroU32` inside when `Option<NodeId>` should stay 4 bytes.
- **Two `&mut` at once:** copy `Copy` values out first, split structure and data into separate fields, or use `split_at_mut`, `get_disjoint_mut` (stable since 1.86) or `swap`.
- **Edges:** edge list for input and bulk work, adjacency list for general traversal, CSR for static graphs, edge data plus adjacency of `EdgeId` for weighted graphs.
- **Algorithms:** `Vec<bool>` visited sets, `VecDeque` for BFS, an explicit stack for DFS (push neighbours reversed to match recursion), three-colour DFS or Kahn's algorithm for topological sort with cycle detection. Iterate `Vec`s, not `HashMap`s, for deterministic output.
- **Deletion:** `swap_remove` moves the last id (fix it up or do not hold ids); tombstones keep ids and read `None`; free lists reuse memory but bring back stale reads.
- **Generational indices:** key = (index, generation); bump the generation on remove; stale keys return `None`. This is slotmap and every ECS entity id.
- **Typed arenas:** `alloc(&self) -> &T` with storage that never moves (`Box<[OnceCell<T>]>` chunks) gives reference-linked graphs in safe code; mutate through `Cell`/`RefCell`; everything is freed together; a `Drop` impl on reference-holding nodes is rejected by the drop checker.

| Situation | Reach for | Why |
|---|---|---|
| A tree with parent links, a doubly linked list | `Vec<Node>` + index links | no counters, no `RefCell`, plain `&T` out |
| A general graph with standard algorithms | petgraph `Graph`, `StableGraph` if you remove nodes | tested algorithms, typed indices |
| Objects come and go, handles must notice | generational arena, slotmap | stale keys return `None`, slots reused |
| A syntax tree or IR built in one phase | typed arena (`&'a T` links), typed-arena crate | references instead of ids, freed at once |
| A few long-lived shared objects | `Rc`/`Arc` + `Weak` | real shared ownership, no container needed |
| Many kinds of per-object data, parallel updates | ECS (bevy_ecs, hecs) | struct of arrays, systems borrow only what they need |
| Need two nodes mutably | `get_disjoint_mut` or `split_at_mut` | checked at run time, no `unsafe` |

---

Further reading: [The Book: Rc and RefCell](https://doc.rust-lang.org/book/ch15-04-rc.html) · [The Book: reference cycles and Weak](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html) · [std: slice::get_disjoint_mut](https://doc.rust-lang.org/std/primitive.slice.html#method.get_disjoint_mut) · [std: slice::split_at_mut](https://doc.rust-lang.org/std/primitive.slice.html#method.split_at_mut) · [std: Vec::swap_remove](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.swap_remove) · [std: OnceCell](https://doc.rust-lang.org/std/cell/struct.OnceCell.html) · [std: NonZero](https://doc.rust-lang.org/std/num/struct.NonZero.html) · [The Reference: destructors](https://doc.rust-lang.org/reference/destructors.html) · [Nomicon: drop check](https://doc.rust-lang.org/nomicon/dropck.html) · [petgraph](https://docs.rs/petgraph/latest/petgraph/) · [slotmap](https://docs.rs/slotmap/latest/slotmap/) · [typed-arena](https://docs.rs/typed-arena/latest/typed_arena/) · [bumpalo](https://docs.rs/bumpalo/latest/bumpalo/)

[Back to the Rust Design Patterns overview](../README.md) · [Next: Actors and message passing](../13-actors/README.md)
